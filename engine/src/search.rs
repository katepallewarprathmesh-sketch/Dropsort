//! On-demand semantic retrieval for the current review queue. No persistent index.
use bytes::Bytes;
use http_body_util::{BodyExt,Full};
use hyper::{client::conn::http1,Request};
use hyper_util::rt::TokioIo;
use serde::{Deserialize,Serialize};
use std::{path::Path,time::Duration};
use tokio::net::TcpStream;
use crate::{ai,extract,gemini,signature,App};
use rusqlite::params;

#[derive(Deserialize)] pub struct SearchRequest {pub query:String,pub model:String,#[serde(default)]pub provider:Option<String>,#[serde(default)]pub api_key:Option<String>,#[serde(default)]pub cloud_consent:bool}
#[derive(Serialize)] pub struct SearchHit {pub source:String,pub excerpt:String,pub method:String,pub similarity:f64}
#[derive(Serialize)] pub struct SearchResults {pub hits:Vec<SearchHit>,pub scanned:usize,pub skipped:usize}
struct Candidate {path:String,text:String,method:String}
async fn embed(model:&str,texts:Vec<String>)->Result<Vec<Vec<f64>>,String>{
    let port=std::env::var("DROPSORT_OLLAMA_PORT").ok().and_then(|p|p.parse::<u16>().ok()).unwrap_or(11434);
    let n=texts.len();let payload=serde_json::json!({"model":model,"input":texts}).to_string();
    tokio::time::timeout(Duration::from_secs(90),async {
        let stream=TcpStream::connect((std::net::Ipv4Addr::LOCALHOST,port)).await.map_err(|_|"Start Ollama and install the embedding model.".to_string())?;
        let (mut sender,conn)=http1::handshake(TokioIo::new(stream)).await.map_err(|_|"Could not connect to the local model service.".to_string())?;
        tokio::spawn(async move{let _=conn.await;});
        let req=Request::post("/api/embed").header("host",format!("127.0.0.1:{port}")).header("content-type","application/json").body(Full::new(Bytes::from(payload))).map_err(|_|"Could not prepare the search request.".to_string())?;
        let res=sender.send_request(req).await.map_err(|_|"The embedding model did not respond.".to_string())?;
        if !res.status().is_success(){return Err("The local model service rejected the embedding request. Check that the embedding model is installed.".into())}
        let mut body=res.into_body();let mut bytes=Vec::new();
        while let Some(frame)=body.frame().await{let frame=frame.map_err(|_|"Could not read embeddings.".to_string())?;if let Ok(chunk)=frame.into_data(){if bytes.len()+chunk.len()>1_500_000{return Err("Embedding response too large.".into())}bytes.extend_from_slice(&chunk);}}
        let value:serde_json::Value=serde_json::from_slice(&bytes).map_err(|_|"Invalid embedding response.".to_string())?;
        let vectors:Vec<Vec<f64>>=serde_json::from_value(value.get("embeddings").cloned().ok_or("The model returned no embeddings.")?).map_err(|_|"Invalid embeddings.".to_string())?;
        let dimensions=vectors.first().map(|v|v.len()).unwrap_or(0);
        if vectors.len()!=n||dimensions==0||dimensions>8192||vectors.iter().any(|v|v.len()!=dimensions||v.iter().any(|x|!x.is_finite() || x.abs()>1e10)||v.iter().all(|x|*x==0.0)){return Err("The model returned invalid embeddings.".into())}
        Ok(vectors)
    }).await.map_err(|_|"The embedding model took too long.".to_string())?
}
fn cosine(a:&[f64],b:&[f64])->f64{let dot:f64=a.iter().zip(b).map(|(x,y)|x*y).sum();let aa:f64=a.iter().map(|x|x*x).sum();let bb:f64=b.iter().map(|x|x*x).sum();dot/(aa.sqrt()*bb.sqrt())}
pub async fn search(app:&App,input:SearchRequest)->Result<SearchResults,String>{
    let query=input.query.trim();if query.is_empty()||query.chars().count()>300{return Err("Enter a search of up to 300 characters.".into())}ai::validate_model(&input.model)?;
    let provider=input.provider.as_deref().unwrap_or("ollama");match provider {"ollama"=>{},"gemini"=>gemini::validate_credentials(input.api_key.as_deref().unwrap_or(""),input.cloud_consent)?,_=>return Err("Unknown AI provider.".into())}
    let rows={let db=app.db.lock().map_err(|e|e.to_string())?;let mut q=db.prepare("SELECT src,size,mtime FROM proposals WHERE status='pending' ORDER BY created DESC LIMIT 12").map_err(|e|e.to_string())?;let rows=q.query_map(params![],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?))).map_err(|e|e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;rows};
    let mut candidates=Vec::new();let mut skipped=0;
    for (src,size,mtime) in rows {let path=Path::new(&src);let valid=path.canonicalize().ok().map(|p|p.starts_with(&app.root)).unwrap_or(false)&&signature(path).ok()==Some((size,mtime));if !valid{skipped+=1;continue}
        let result=match extract::read(path).await{Ok(t)=>t,Err(_)=>{skipped+=1;continue}};
        if signature(path).ok()!=Some((size,mtime)){skipped+=1;continue}
        candidates.push(Candidate{path:src,text:result.text.chars().take(4000).collect(),method:result.method});
    }
    if candidates.is_empty(){return Err("No readable files in the review queue. Preview a folder first.".into())}
    let mut texts=vec![query.to_string()];texts.extend(candidates.iter().map(|c|c.text.clone()));let vectors=if provider=="gemini" {gemini::embed(&input.model,texts,input.api_key.as_deref().unwrap_or(""),input.cloud_consent).await?} else {embed(&input.model,texts).await?};
    let mut hits:Vec<SearchHit>=candidates.into_iter().zip(vectors.iter().skip(1)).map(|(c,v)|SearchHit{source:c.path,excerpt:c.text.chars().take(400).collect(),method:c.method,similarity:cosine(&vectors[0],v)}).collect();
    hits.sort_by(|a,b|b.similarity.total_cmp(&a.similarity));let scanned=hits.len();Ok(SearchResults{hits,scanned,skipped})
}
