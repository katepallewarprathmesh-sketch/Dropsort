//! Bounded, on-demand, local keyword search. This does not build an index.
use crate::{signature,App};
use rusqlite::params;
use serde::{Deserialize,Serialize};
use std::{fs::File,io::Read,path::Path};

#[derive(Deserialize)] pub struct KeywordRequest {pub query:String}
#[derive(Serialize)] pub struct KeywordHit {pub source:String,pub excerpt:String,pub method:String}
#[derive(Serialize)] pub struct KeywordResults {pub hits:Vec<KeywordHit>,pub scanned:usize,pub skipped:usize,pub limited:bool}

fn excerpt(line:&str,needle:&str)->Option<String>{
    let mut lower=String::new();let mut positions=Vec::new();
    for (index,c) in line.chars().enumerate(){for low in c.to_lowercase(){for _ in 0..low.len_utf8(){positions.push(index)}lower.push(low)}}
    let found=lower.find(needle)?;let start=positions[found].saturating_sub(60);
    let content:String=line.chars().skip(start).take(240).collect();
    Some(if start>0{format!("…{content}")}else{content})
}

pub fn search(app:&App,input:KeywordRequest)->Result<KeywordResults,String>{
    let query=input.query.trim();
    if query.is_empty()||query.chars().count()>300||query.chars().any(char::is_control){return Err("Enter a search of up to 300 characters without control characters.".into())}
    let needle=query.to_lowercase();
    let rows={let db=app.db.lock().map_err(|e|e.to_string())?;let mut q=db.prepare("SELECT src,size,mtime FROM proposals WHERE status='pending' ORDER BY created DESC LIMIT 201").map_err(|e|e.to_string())?;let rows=q.query_map(params![],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?))).map_err(|e|e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;rows};
    let mut hits=Vec::new();let mut skipped=0;let mut scanned=0;let mut limited=rows.len()>200;
    for (src,size,mtime) in rows.into_iter().take(200) {
        let path=Path::new(&src);let valid=path.canonicalize().ok().map(|p|p.starts_with(&app.root)).unwrap_or(false)&&signature(path).ok()==Some((size,mtime));
        if !valid {skipped+=1;continue}
        let filename=path.file_name().and_then(|s|s.to_str()).unwrap_or("");
        let ext=path.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();
        let mut hit=if filename.to_lowercase().contains(&needle){Some((filename.to_string(),"Filename"))}else{None};
        if hit.is_none()&&["txt","md","csv","log"].contains(&ext.as_str())&&size<=20_000_000 {
            let mut data=Vec::new();
            if let Ok(file)=File::open(path){if file.take(32_768).read_to_end(&mut data).is_ok()&&!data.contains(&0){
                {let text=String::from_utf8_lossy(&data);
                    if let Some(snippet)=text.lines().find_map(|line|excerpt(line,&needle)) {hit=Some((snippet,"Plain text, first 32 KB"));}
                }
            }}
        }
        let valid=path.canonicalize().ok().map(|p|p.starts_with(&app.root)).unwrap_or(false)&&signature(path).ok()==Some((size,mtime));
        if !valid{skipped+=1;continue}scanned+=1;
        if let Some((excerpt,method))=hit {if hits.len()<50 {hits.push(KeywordHit{source:src,excerpt,method:method.into()});}else{limited=true}}
    }
    Ok(KeywordResults{hits,scanned,skipped,limited})
}

#[cfg(test)] mod tests {use super::*;#[test]fn snippet_contains_late_and_unicode_matches(){let line=format!("{} Café studio", "x".repeat(400));let s=excerpt(&line,"café").unwrap();assert!(s.contains("Café"));assert!(s.starts_with('…'));let s=excerpt("İSTANBUL report","i\u{307}stanbul").unwrap();assert!(s.contains("İSTANBUL"));}}
