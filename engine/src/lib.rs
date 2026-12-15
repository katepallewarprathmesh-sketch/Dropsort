mod ai;
mod gemini;
mod extract;
mod search;
mod keyword;
mod rules;
pub mod watch;
use axum::{extract::State, http::StatusCode, routing::{get,post}, Json, Router};
use chrono::Utc;
use regex::Regex;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs::{self, File}, io::{Read, Write}, path::{Path,PathBuf}, sync::{Arc,Mutex}, time::UNIX_EPOCH};
use uuid::Uuid;

#[derive(Clone)] pub struct App { root: PathBuf, db: Arc<Mutex<Connection>>, allow_root: bool, db_path: PathBuf }
#[derive(Serialize)] struct ErrMsg { error: String }
type Api<T> = Result<Json<T>, (StatusCode, Json<ErrMsg>)>;
fn err(e: impl std::fmt::Display) -> (StatusCode, Json<ErrMsg>) { (StatusCode::BAD_REQUEST, Json(ErrMsg{error:e.to_string()})) }
#[derive(Serialize)] struct Proposal { id:String, src:String, dst:String, name:String, category:String, why:String, size:i64 }
#[derive(Serialize)] struct Operation { id:String, batch:String, src:String, dst:String, status:String, created:String }
#[derive(Serialize)] struct Dashboard { root:String, folder:String, proposals:Vec<Proposal>, operations:Vec<Operation>, rules:Vec<rules::Rule> }
#[derive(Deserialize)] struct Selection { ids:Vec<String> }
#[derive(Deserialize)] struct Batch { batch:String }
#[derive(Deserialize)] struct Folder { folder:String }
#[derive(Deserialize)] struct EditProposal { id:String, name:String, category:String }
#[derive(Serialize)] struct DuplicateFile { name:String, path:String }
#[derive(Serialize)] struct DuplicateGroup { size:i64, files:Vec<DuplicateFile> }
#[derive(Serialize)] struct Duplicates { groups:Vec<DuplicateGroup>, scanned:usize, skipped:usize }
const CATEGORIES: &[&str] = &["Finance", "Travel", "Documents", "Screenshots", "Images", "Archives", "Installers", "Video", "Audio", "Other"];
fn validate_edit(name:&str, category:&str, original:&Path)->Result<(),String> {
    if !CATEGORIES.contains(&category) { return Err("Choose an available destination category.".into()); }
    if name.is_empty() || name == "." || name == ".." || name.starts_with('.') || component(name) != name || name.as_bytes().len()>200 {
        return Err("Choose a valid file name without slashes or reserved characters.".into());
    }
    let original_ext=original.extension().and_then(|v|v.to_str()).unwrap_or("");
    let new_ext=Path::new(name).extension().and_then(|v|v.to_str()).unwrap_or("");
    if !original_ext.eq_ignore_ascii_case(new_ext) { return Err("Keep the original file extension.".into()); }
    Ok(())
}
#[derive(Serialize)] struct ResultCount { count:usize, errors:Vec<String> }

fn signature(p:&Path)->Result<(i64,i64),String> { let m=fs::symlink_metadata(p).map_err(|e|e.to_string())?; if !m.is_file()||m.file_type().is_symlink(){return Err("Choose an ordinary file.".into())} let t=m.modified().map_err(|e|e.to_string())?.duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos().min(i64::MAX as u128) as i64; Ok((m.len().min(i64::MAX as u64) as i64,t)) }
fn digest(p:&Path)->Result<String,String>{let mut f=File::open(p).map_err(|e|e.to_string())?;let mut h=blake3::Hasher::new();let mut buf=[0u8;65536];loop{let n=f.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}h.update(&buf[..n]);}Ok(h.finalize().to_hex().to_string())}
fn component(s:&str)->String {let mut out=String::new(); for c in s.chars(){if c.is_control()||"\\/:*?\"<>|".contains(c){out.push('-')}else{out.push(c)}} let mut v=out.trim().trim_end_matches('.').trim().chars().take(140).collect::<String>();if v.is_empty(){v="Document".into()}let first=v.split('.').next().unwrap_or("").to_uppercase();if ["CON","PRN","AUX","NUL","COM1","COM2","COM3","COM4","COM5","COM6","COM7","COM8","COM9","LPT1","LPT2","LPT3","LPT4","LPT5","LPT6","LPT7","LPT8","LPT9"].contains(&first.as_str()){v.insert(0,'_')}v}
fn child_dir(root:&Path, name:&str)->Result<PathBuf,String>{let p=Path::new(name);if name.is_empty()||p.is_absolute()||p.components().any(|c|!matches!(c,std::path::Component::Normal(_))){return Err("Choose a folder inside the DropSort workspace.".into())}let mut current=root.to_path_buf();for c in p.components(){current.push(c.as_os_str());let m=fs::symlink_metadata(&current).map_err(|_|"Folder not found inside the workspace.".to_string())?;if m.file_type().is_symlink(){return Err("Choose a folder without symbolic links.".into())}}let p=current.canonicalize().map_err(|e|e.to_string())?;if !p.starts_with(root)||!p.is_dir(){return Err("Choose a folder inside the DropSort workspace.".into())}Ok(p)}
fn source_dir(app:&App, name:&str)->Result<PathBuf,String>{if name=="." && app.allow_root {Ok(app.root.clone())}else{child_dir(&app.root,name)}}
fn private_journal(app:&App, path:&Path)->bool {if path==app.db_path{return true}let name=app.db_path.as_os_str();["-wal","-shm","-journal"].iter().any(|s|{let mut n=name.to_os_string();n.push(s);path==Path::new(&n)})}
fn suggest(p:&Path)->(String,String,String){let original=p.file_name().and_then(|s|s.to_str()).unwrap_or("Document").to_string();let low=original.to_lowercase();let ext=p.extension().and_then(|s|s.to_str()).unwrap_or("").to_lowercase();let mut text=String::new();if ["txt","md","csv","log"].contains(&ext.as_str()){if let Ok(m)=fs::metadata(p){if m.len()<=1_000_000 {if let Ok(f)=File::open(p){let _=f.take(50_000).read_to_string(&mut text);}}}}let all=format!("{} {}",low,text.to_lowercase());let (category,why)=if low.contains("screenshot")||low.contains("screen shot"){("Screenshots","Screenshot in the file name")}else if ["png","jpg","jpeg","gif","webp","bmp","tif","tiff"].contains(&ext.as_str()){("Images","Image file")}else if ["pdf","txt","md","csv","log","doc","docx","rtf","odt","xls","xlsx"].contains(&ext.as_str()){if ["invoice","receipt","bill to","amount due","statement"].iter().any(|w|all.contains(w)){("Finance","Invoice or receipt terms")}else if ["itinerary","boarding pass","flight ticket","hotel booking"].iter().any(|w|all.contains(w)){("Travel","Travel terms")}else{("Documents","Document file")}}else if ["zip","rar","7z","tar","gz"].contains(&ext.as_str()){("Archives","Archive file")}else if ["exe","msi","dmg","deb","rpm"].contains(&ext.as_str()){("Installers","Installer file")}else if ["mp4","mov","mkv","avi","webm"].contains(&ext.as_str()){("Video","Video file")}else if ["mp3","wav","m4a","ogg","flac"].contains(&ext.as_str()){("Audio","Audio file")}else{("Other","File type")};let mut result=original.clone();let mut reason=why.to_string();if category=="Finance"&&!text.is_empty(){let get=|pat:&str| -> Option<String>{Regex::new(pat).ok()?.captures(&text)?.get(1).map(|x|x.as_str().trim().to_string())};let vendor=get(r"(?im)^\s*(?:vendor|from|supplier)\s*:\s*(.{2,70}?)\s*$");let date=get(r"(?i)(?:invoice date|dated|date|issued)\s*[:#-]?\s*(20\d{2}[-/]\d{1,2}[-/]\d{1,2})");let inv=get(r"(?i)\b(?:invoice\s*(?:no\.?|number|#)|inv\s*(?:no\.?|#))\s*[:#-]?\s*([a-z0-9][a-z0-9/\-]{2,24})");if let Some(v)=vendor{if date.is_some()||inv.is_some(){let mut parts=vec![];if let Some(d)=date{parts.push(d.replace('/',"-"));}parts.push(v);if let Some(n)=inv{parts.push(n)}reason=format!("Text invoice: {}",parts.join(" · "));result=format!("{}.{}",component(&parts.join(" - ")),ext)}}} (category.into(),component(&result),reason)}
fn state_data(app:&App)->Result<Dashboard,String>{let db=app.db.lock().map_err(|e|e.to_string())?;let mut q=db.prepare("SELECT id,src,dst,name,category,why,size FROM proposals WHERE status='pending' ORDER BY created DESC").map_err(|e|e.to_string())?;let proposals=q.query_map([],|r|Ok(Proposal{id:r.get(0)?,src:r.get(1)?,dst:r.get(2)?,name:r.get(3)?,category:r.get(4)?,why:r.get(5)?,size:r.get(6)?})).map_err(|e|e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;let mut q=db.prepare("SELECT id,batch,src,dst,status,created FROM operations ORDER BY created DESC LIMIT 100").map_err(|e|e.to_string())?;let operations=q.query_map([],|r|Ok(Operation{id:r.get(0)?,batch:r.get(1)?,src:r.get(2)?,dst:r.get(3)?,status:r.get(4)?,created:r.get(5)?})).map_err(|e|e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;let rules=rules::list(&db)?;Ok(Dashboard{root:app.root.display().to_string(),folder:if app.allow_root {".".into()} else {"Downloads".into()},proposals,operations,rules})}
async fn state(State(app):State<App>)->Api<Dashboard>{Ok(Json(state_data(&app).map_err(err)?))}
async fn sample(State(app):State<App>)->Api<ResultCount>{let p=child_dir(&app.root,"Downloads").map_err(err)?;let samples=[("Invoice.txt","TAX INVOICE\nVendor: Acme Studio\nInvoice date: 2026-11-03\nInvoice No: INV-1042\nAmount due: INR 12,500.00\n"),("Project notes.txt","Notes for the next project.\n"),("Travel plans.txt","Flight ticket and hotel booking.\n")];let mut n=0;for (name,contents) in samples{if let Ok(mut f)=File::options().write(true).create_new(true).open(p.join(name)){f.write_all(contents.as_bytes()).map_err(err)?;n+=1}}Ok(Json(ResultCount{count:n,errors:vec![]}))}
// Keep scans bounded and avoid moving package managers' files, code projects or
// the application's own output. Directory symlinks/reparse points are never followed.
const SCAN_MAX_FILES:usize = 200;
const SCAN_MAX_ENTRIES:usize = 5_000;
const SCAN_MAX_DEPTH:usize = 8;
#[derive(Serialize)] struct PreviewCount {count:usize, errors:Vec<String>, scanned:usize, skipped:usize, limited:bool, content_candidates:usize, content_read:usize, content_improved:usize, content_unread:usize, content_truncated:usize}
fn protected_dir(path:&Path)->bool {
    [".git", ".hg", ".svn", "package.json", "Cargo.toml", "pyproject.toml", "go.mod", "Podfile", "CMakeLists.txt"].iter().any(|marker| path.join(marker).exists())
}
fn excluded_dir(name:&str)->bool {
    let n=name.to_ascii_lowercase();
    name.starts_with('.') || ["sorted","node_modules","target","dist","build","vendor","__pycache__","system volume information","$recycle.bin","windows","program files","program files (x86)","programdata"].contains(&n.as_str()) || [".app",".bundle",".framework",".photoslibrary"].iter().any(|suffix| n.ends_with(suffix))
}
fn is_reparse(metadata:&fs::Metadata)->bool {
    #[cfg(windows)] { use std::os::windows::fs::MetadataExt; return metadata.file_attributes() & 0x400 != 0; }
    #[cfg(not(windows))] { metadata.file_type().is_symlink() }
}
fn hidden_or_system(metadata:&fs::Metadata)->bool {
    #[cfg(windows)] { use std::os::windows::fs::MetadataExt; return metadata.file_attributes() & (0x6 | 0x1000 | 0x400000) != 0; }
    #[cfg(not(windows))] { let _=metadata; false }
}
// A deliberately narrow, local rule: only generate a name when an invoice
// explicitly states a vendor and a date or number. This is not an AI model.
fn extracted_invoice_suggestion(path:&Path,text:&str)->Option<String>{
    if !Regex::new(r"(?i)\b(?:tax\s+)?invoice\b").ok()?.is_match(text){return None}
    let get=|pat:&str| -> Option<String>{Regex::new(pat).ok()?.captures(text)?.get(1).map(|v|v.as_str().trim().to_string())};
    let vendor=get(r"(?im)^\s*(?:vendor|from|supplier)\s*:\s*([^\r\n]{2,70}?)\s*$")?;
    let date=get(r"(?i)(?:invoice date|dated|date|issued)\s*[:#-]?\s*(20\d{2}[-/]\d{1,2}[-/]\d{1,2})");
    let number=get(r"(?i)\b(?:invoice\s*(?:no\.?|number|#)|inv\s*(?:no\.?|#))\s*[:#-]?\s*([a-z0-9][a-z0-9/\-]{2,24})");
    if date.is_none() && number.is_none(){return None}
    let mut parts=Vec::new();if let Some(d)=date{parts.push(d.replace('/',"-"))}parts.push(vendor);if let Some(n)=number{parts.push(n)}
    let extension=path.extension()?.to_str()?;
    let name=format!("{}.{}",component(&parts.join(" - ")),extension);
    validate_edit(&name,"Finance",path).ok()?;Some(name)
}
fn should_read_for_invoice(path:&Path,why:&str)->bool {
    let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    ["pdf","png","jpg","jpeg","tif","tiff","bmp"].contains(&ext.as_str()) &&
        ["Document file","Image file","Invoice or receipt terms"].contains(&why)
}
async fn preview(State(app):State<App>,Json(input):Json<Folder>)->Api<PreviewCount>{
    let dir=source_dir(&app,&input.folder).map_err(err)?;
    if dir.parent().is_none(){return Err(err("Choose a folder within the drive rather than the entire drive."))}
    if dir.starts_with(app.root.join("Sorted")){return Err(err("Choose a source folder outside Sorted."))}
    let (mut result, candidates)={
    let db=app.db.lock().map_err(err)?;
    let mut candidates=Vec::new();
    let mut count=0usize;let mut scanned=0usize;let mut skipped=0usize;let mut seen=0usize;let mut limited=false;
    let mut pending:i64=db.query_row("SELECT COUNT(*) FROM proposals WHERE status='pending'",[],|r|r.get(0)).map_err(err)?;
    let mut dirs=std::collections::VecDeque::from([(dir.clone(),0usize)]);
    while let Some((current,depth))=dirs.pop_front(){
        let meta=match fs::symlink_metadata(&current){Ok(m)=>m,Err(_)=>{skipped+=1;continue}};
        if !meta.is_dir()||is_reparse(&meta)||!current.canonicalize().map(|p|p.starts_with(&app.root)).unwrap_or(false){skipped+=1;continue}
        if protected_dir(&current){skipped+=1;continue}
        let entries=match fs::read_dir(&current){Ok(v)=>v,Err(e) if current==dir=>return Err(err(format!("Cannot read the chosen folder: {e}"))),Err(_)=>{skipped+=1;continue}};
        for entry in entries {
            if seen>=SCAN_MAX_ENTRIES || pending>=SCAN_MAX_FILES as i64 {limited=true;break}
            seen+=1;let entry=match entry{Ok(v)=>v,Err(_)=>{skipped+=1;continue}};
            let path=entry.path();let name=entry.file_name().to_string_lossy().to_string();
            let metadata=match fs::symlink_metadata(&path){Ok(m)=>m,Err(_)=>{skipped+=1;continue}};
            if is_reparse(&metadata)||hidden_or_system(&metadata){skipped+=1;continue}
            if metadata.is_dir(){
                if excluded_dir(&name){skipped+=1;continue}
                if depth>=SCAN_MAX_DEPTH{skipped+=1;limited=true;continue}
                dirs.push_back((path,depth+1));continue
            }
            if !metadata.is_file()||name.starts_with('.')||private_journal(&app,&path){skipped+=1;continue}
            let low=name.to_lowercase();if low.starts_with("~$")||[".crdownload",".part",".tmp",".partial",".download"].iter().any(|x|low.ends_with(x)){skipped+=1;continue}
            let (size,mtime)=match signature(&path){Ok(v)=>v,Err(_)=>{skipped+=1;continue}};scanned+=1;
            let previous:Option<(String,i64,i64,String)>=db.query_row("SELECT id,size,mtime,why FROM proposals WHERE src=?1 AND status='pending'",params![path.to_string_lossy().to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).ok();
            if let Some((id,old_size,old_mtime,why))=previous{
                if (old_size,old_mtime)==(size,mtime){
                    // A rescan can retry text extraction after tools are installed.
                    if should_read_for_invoice(&path,&why){candidates.push((id,path,size,mtime,why));}
                    continue
                }
                db.execute("UPDATE proposals SET status='stale' WHERE id=?1",params![id]).map_err(err)?;pending-=1;
            }
            let(category,newname,why)=rules::suggest_for(&db,&path).map_err(err)?;
            // Do not automatically queue an unrecognized file just because the
            // default classifier calls it Other. Explicit user rules still apply.
            if category=="Other" && why=="File type" {skipped+=1;continue}
            let dst=app.root.join("Sorted").join(&category).join(&newname);let now=Utc::now().to_rfc3339();
            let id=Uuid::new_v4().to_string();
            db.execute("INSERT INTO proposals(id,src,dst,name,category,why,size,mtime,status,created) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'pending',?9)",params![id,path.to_string_lossy().to_string(),dst.to_string_lossy().to_string(),newname,category,why,size,mtime,now]).map_err(err)?;
            // Respect saved rules and screenshots; only enrich default proposals.
            if should_read_for_invoice(&path,&why){candidates.push((id,path,size,mtime,why));}
            count+=1;pending+=1;
        }
        if seen>=SCAN_MAX_ENTRIES || pending>=SCAN_MAX_FILES as i64 {limited=true;break}
    }
    (PreviewCount{count,errors:vec![],scanned,skipped,limited,content_candidates:0,content_read:0,content_improved:0,content_unread:0,content_truncated:0},candidates)
    }; // Release the journal lock before invoking external processes.
    result.content_candidates=candidates.len();
    let permits=Arc::new(tokio::sync::Semaphore::new(4));
    let mut tasks=tokio::task::JoinSet::new();
    for (id,path,size,mtime,why) in candidates {
        let permits=permits.clone();let root=app.root.clone();
        tasks.spawn(async move {
            let _permit=permits.acquire_owned().await.ok()?;
            if !path.canonicalize().map(|p|p.starts_with(&root)).unwrap_or(false)||signature(&path).ok()!=Some((size,mtime)){return None}
            let extracted=extract::read(&path).await.ok()?;
            if signature(&path).ok()!=Some((size,mtime)){return None}
            let name=extracted_invoice_suggestion(&path,&extracted.text);
            Some((id,path,size,mtime,why,name,extracted.truncated))
        });
    }
    // A large image collection must not block folder selection indefinitely.
    let deadline=tokio::time::Instant::now()+std::time::Duration::from_secs(45);
    while !tasks.is_empty() {
        let finished=match tokio::time::timeout_at(deadline,tasks.join_next()).await {Ok(Some(v))=>v,_=>break};
        if let Ok(Some((id,path,size,mtime,why,name,truncated)))=finished {
            result.content_read+=1;
            if truncated {result.content_truncated+=1;}
            if let Some(name)=name {
                let db=app.db.lock().map_err(err)?;
                // Never replace a manual edit, rule, dismissed item or a changed file.
                if signature(&path).ok()==Some((size,mtime)) {
                    let dst=app.root.join("Sorted").join("Finance").join(&name);
                    result.content_improved+=db.execute("UPDATE proposals SET name=?1,category='Finance',dst=?2,why='Invoice details from extracted text' WHERE id=?3 AND status='pending' AND why=?4 AND size=?5 AND mtime=?6",params![name,dst.to_string_lossy().to_string(),id,why,size,mtime]).map_err(err)?;
                }
            }
        }
    }
    tasks.abort_all();
    result.content_unread=result.content_candidates-result.content_read;
    Ok(Json(result))
}
async fn selected_source(app:&App,id:&str)->Result<(PathBuf,i64,i64),String>{
    let db=app.db.lock().map_err(|e|e.to_string())?;
    let (src,size,mtime)=db.query_row("SELECT src,size,mtime FROM proposals WHERE id=?1 AND status='pending'",params![id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?))).map_err(|_|"Suggestion is no longer available.".to_string())?;
    let path=PathBuf::from(src);let canonical=path.canonicalize().map_err(|_|"File no longer available.".to_string())?;
    if !canonical.starts_with(&app.root)||signature(&path)?!=(size,mtime){return Err("File changed since the preview. Please preview again.".into())}
    Ok((path,size,mtime))
}
#[derive(Deserialize)] struct ExtractInput { id:String }
async fn semantic_search(State(app):State<App>,Json(input):Json<search::SearchRequest>)->Api<search::SearchResults>{
    Ok(Json(search::search(&app,input).await.map_err(err)?))
}
async fn extract_preview(State(app):State<App>,Json(input):Json<ExtractInput>)->Api<extract::Extracted>{
    let (path,size,mtime)=selected_source(&app,&input.id).await.map_err(err)?;
    let result=extract::read(&path).await.map_err(err)?;
    if signature(&path).map_err(err)?!=(size,mtime){return Err(err("File changed during extraction. Please preview again."))}
    Ok(Json(result))
}
async fn ai_suggest(State(app):State<App>,Json(input):Json<ai::AiRequest>)->Api<ai::AiSuggestion>{
    ai::validate_model(&input.model).map_err(err)?;
    let provider=input.provider.as_deref().unwrap_or("ollama");
    match provider {"ollama"=>{},"gemini"=>gemini::validate_credentials(input.api_key.as_deref().unwrap_or(""),input.cloud_consent).map_err(err)?,_=>return Err(err("Unknown AI provider."))}
    let (path,size,mtime)=selected_source(&app,&input.id).await.map_err(err)?;
    let extracted=extract::read(&path).await.map_err(err)?;
    if signature(&path).map_err(err)?!=(size,mtime){return Err(err("File changed during extraction. Please preview again."))}
    let text=extracted.text.chars().take(12_000).collect::<String>();
    let result=if provider=="gemini" {gemini::suggest(&text,&path,&input.model,input.api_key.as_deref().unwrap_or(""),input.cloud_consent).await} else {ai::suggest(&text,&path,&input.model).await}.map_err(err)?;
    if signature(&path).map_err(err)?!=(size,mtime){return Err(err("File changed during analysis. Please preview again."))}
    Ok(Json(result))
}
async fn edit_proposal(State(app):State<App>,Json(input):Json<EditProposal>)->Api<ResultCount>{
    let db=app.db.lock().map_err(err)?;
    let src:String=db.query_row("SELECT src FROM proposals WHERE id=?1 AND status='pending'",params![input.id],|r|r.get(0)).map_err(|_|err("Suggestion is no longer available."))?;
    validate_edit(&input.name,&input.category,Path::new(&src)).map_err(err)?;
    let dst=app.root.join("Sorted").join(&input.category).join(&input.name);
    let count=db.execute("UPDATE proposals SET name=?1,category=?2,dst=?3,why='Manually edited' WHERE id=?4 AND status='pending'",params![input.name,input.category,dst.to_string_lossy().to_string(),input.id]).map_err(err)?;
    Ok(Json(ResultCount{count,errors:vec![]}))
}
async fn dismiss(State(app):State<App>,Json(input):Json<Selection>)->Api<ResultCount>{
    if input.ids.len()>200{return Err(err("Choose up to 200 files."))}
    let db=app.db.lock().map_err(err)?;let mut count=0;
    for id in input.ids {count+=db.execute("UPDATE proposals SET status='dismissed' WHERE id=?1 AND status='pending'",params![id]).map_err(err)?;}
    Ok(Json(ResultCount{count,errors:vec![]}))
}
async fn duplicates(State(app):State<App>,Json(input):Json<Folder>)->Api<Duplicates>{
    let dir=source_dir(&app,&input.folder).map_err(err)?;
    if dir.starts_with(app.root.join("Sorted")){return Err(err("Choose a source folder outside Sorted."))}
    let mut by_size:BTreeMap<i64,Vec<(PathBuf,i64)>>=BTreeMap::new();let mut scanned=0usize;let mut skipped=0usize;
    for entry in fs::read_dir(dir).map_err(err)? {
        let entry=match entry {Ok(v)=>v,Err(_)=>{skipped+=1;continue}};let path=entry.path();
        if private_journal(&app,&path){continue}
        let name=entry.file_name().to_string_lossy().to_lowercase();
        if name.starts_with("~$")||[".crdownload",".part",".tmp",".partial",".download"].iter().any(|x|name.ends_with(x)){continue}
        if let Ok((size,mtime))=signature(&path) {if scanned>=200 {skipped+=1;continue}scanned+=1;by_size.entry(size).or_default().push((path,mtime));}
    }
    let mut groups=vec![];
    for (size,files) in by_size {if files.len()<2{continue}let mut by_hash:BTreeMap<String,Vec<DuplicateFile>>=BTreeMap::new();
        for (path,mtime) in files {let hash=match digest(&path){Ok(v)=>v,Err(_)=>{skipped+=1;continue}};
            if signature(&path).ok()!=Some((size,mtime)){skipped+=1;continue}
            let name=path.file_name().unwrap_or_default().to_string_lossy().to_string();
            by_hash.entry(hash).or_default().push(DuplicateFile{name,path:path.to_string_lossy().to_string()});
        }
        for (_,files) in by_hash {if files.len()>1{groups.push(DuplicateGroup{size,files});}}
    }
    Ok(Json(Duplicates{groups,scanned,skipped}))
}
fn move_noreplace(src:&Path,dst:&Path,expected:&str)->Result<(),String>{fs::hard_link(src,dst).map_err(|e|format!("Couldn't move this file safely: {e}"))?;if digest(src)?!=expected||digest(dst)?!=expected{return Err("File changed during the move; both copies were kept.".into())}fs::remove_file(src).map_err(|e|format!("Both copies were kept: {e}"))?;Ok(())}
fn available(p:PathBuf)->Result<PathBuf,String>{if !p.exists(){return Ok(p)}let stem=p.file_stem().and_then(|v|v.to_str()).unwrap_or("file");let ext=p.extension().and_then(|v|v.to_str());for i in 2..=999{let name=if let Some(e)=ext{format!("{stem} ({i}).{e}")}else{format!("{stem} ({i})")};let candidate=p.with_file_name(name);if !candidate.exists(){return Ok(candidate)}}Err("Choose a different file name.".into())}
async fn apply(State(app):State<App>,Json(input):Json<Selection>)->Api<ResultCount>{if input.ids.len()>200{return Err(err("Choose up to 200 files."))}let batch=Uuid::new_v4().to_string();let db=app.db.lock().map_err(err)?;let mut count=0;let mut errors=vec![];for id in input.ids{let outcome=(||->Result<(),String>{let row=db.query_row("SELECT src,dst,size,mtime,category,why FROM proposals WHERE id=?1 AND status='pending'",params![id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,i64>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?))).map_err(|_|"Suggestion is no longer available.".to_string())?;if row.4=="Other" && row.5=="File type" {return Err("Unrecognized file was left in place.".into())}let src=PathBuf::from(row.0);let dest=PathBuf::from(row.1);let canonical=src.canonicalize().map_err(|e|e.to_string())?;if !canonical.starts_with(&app.root)||signature(&src)?!=(row.2,row.3){return Err("File changed since the preview. Please preview again.".into())}let parent=dest.parent().ok_or("Choose a destination.")?;let sorted=app.root.join("Sorted");if !sorted.exists(){fs::create_dir(&sorted).map_err(|e|e.to_string())?}if fs::symlink_metadata(&sorted).map_err(|e|e.to_string())?.file_type().is_symlink(){return Err("Choose a destination without symbolic links.".into())}if parent.exists()&&fs::symlink_metadata(parent).map_err(|e|e.to_string())?.file_type().is_symlink(){return Err("Choose a destination without symbolic links.".into())}fs::create_dir_all(parent).map_err(|e|e.to_string())?;let canonical_parent=parent.canonicalize().map_err(|e|e.to_string())?;if !canonical_parent.starts_with(&app.root)||!canonical_parent.starts_with(app.root.join("Sorted")){return Err("Choose a destination inside the workspace.".into())}let target=available(canonical_parent.join(dest.file_name().ok_or("Invalid name")?))?;let target_name=target.file_name().and_then(|v|v.to_str()).ok_or("Invalid destination name.")?;let category=canonical_parent.file_name().and_then(|v|v.to_str()).ok_or("Invalid destination category.")?;validate_edit(target_name,category,&src)?;let hash=digest(&src)?;if signature(&src)?!=(row.2,row.3){return Err("File changed since preview.".into())}let op=Uuid::new_v4().to_string();db.execute("INSERT INTO operations(id,batch,src,dst,hash,status,created) VALUES(?1,?2,?3,?4,?5,'pending',?6)",params![op,batch,src.to_string_lossy().to_string(),target.to_string_lossy().to_string(),hash,Utc::now().to_rfc3339()]).map_err(|e|e.to_string())?;if let Err(e)=move_noreplace(&src,&target,&hash){db.execute("UPDATE operations SET status='failed' WHERE id=?1",params![op]).map_err(|e|e.to_string())?;return Err(e)}db.execute("UPDATE operations SET status='done' WHERE id=?1",params![op]).map_err(|e|e.to_string())?;db.execute("UPDATE proposals SET status='applied' WHERE id=?1",params![id]).map_err(|e|e.to_string())?;Ok(())})();match outcome{Ok(())=>count+=1,Err(e)=>errors.push(e)}}Ok(Json(ResultCount{count,errors}))}
async fn undo(State(app):State<App>,Json(input):Json<Batch>)->Api<ResultCount>{let db=app.db.lock().map_err(err)?;let ops={let mut q=db.prepare("SELECT id,src,dst,hash FROM operations WHERE batch=?1 AND status='done' ORDER BY rowid DESC").map_err(err)?;let out=q.query_map(params![input.batch],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;out};let mut count=0;let mut errors=vec![];for (id,src,dst,hash) in ops{let result=(||->Result<(),String>{let source=PathBuf::from(src);let destination=PathBuf::from(dst);let target_parent=source.parent().ok_or("Invalid source")?.canonicalize().map_err(|e|e.to_string())?;let current=destination.canonicalize().map_err(|e|e.to_string())?;if !target_parent.starts_with(&app.root)||!current.starts_with(app.root.join("Sorted"))||signature(&destination).is_err()||source.exists()||digest(&destination)?!=hash{return Err("The file or its original location has changed.".into())}db.execute("UPDATE operations SET status='undoing' WHERE id=?1",params![id]).map_err(|e|e.to_string())?;if let Err(e)=move_noreplace(&destination,&source,&hash){db.execute("UPDATE operations SET status='undo_failed' WHERE id=?1",params![id]).map_err(|e|e.to_string())?;return Err(e)}db.execute("UPDATE operations SET status='undone' WHERE id=?1",params![id]).map_err(|e|e.to_string())?;Ok(())})();match result{Ok(())=>count+=1,Err(e)=>errors.push(e)}}Ok(Json(ResultCount{count,errors}))}
async fn rule_add(State(app):State<App>,Json(input):Json<rules::RuleInput>)->Api<ResultCount>{
    let db=app.db.lock().map_err(err)?;let count=rules::add(&db,input).map_err(err)?;Ok(Json(ResultCount{count,errors:vec![]}))
}
async fn rule_move(State(app):State<App>,Json(input):Json<rules::RuleMove>)->Api<ResultCount>{let db=app.db.lock().map_err(err)?;let count=rules::reorder(&db,input).map_err(err)?;Ok(Json(ResultCount{count,errors:vec![]}))}
async fn rule_delete(State(app):State<App>,Json(input):Json<rules::RuleDelete>)->Api<ResultCount>{
    let db=app.db.lock().map_err(err)?;let count=rules::remove(&db,&input.id).map_err(err)?;Ok(Json(ResultCount{count,errors:vec![]}))
}
async fn keyword_search(State(app):State<App>,Json(input):Json<keyword::KeywordRequest>)->Api<keyword::KeywordResults>{Ok(Json(keyword::search(&app,input).map_err(err)?))}
async fn health()->Json<serde_json::Value>{Json(serde_json::json!({"ok":true,"engine":"rust"}))}

/// Create the local engine over the provided workspace and journal.
pub fn open_workspace(base:&Path, database:&Path) -> Result<App, Box<dyn std::error::Error + Send + Sync>> {
    open_workspace_impl(base,database,false)
}
/// Open a user-selected folder without changing its contents until a move is approved.
pub fn open_selected_workspace(base:&Path, database:&Path) -> Result<App, Box<dyn std::error::Error + Send + Sync>> {
    if !base.is_dir(){return Err("Choose an existing folder.".into())}
    open_workspace_impl(base,database,true)
}
fn open_workspace_impl(base:&Path, database:&Path, allow_root:bool) -> Result<App, Box<dyn std::error::Error + Send + Sync>> {
if !allow_root {fs::create_dir_all(&base)?;}let root=PathBuf::from(base).canonicalize()?;if !allow_root {fs::create_dir_all(root.join("Downloads"))?;fs::create_dir_all(root.join("Sorted"))?;}let db_parent=database.parent().ok_or("Invalid journal path")?.canonicalize()?;let db_path=db_parent.join(database.file_name().ok_or("Invalid journal name")?);let db=Connection::open(&db_path)?;db.execute_batch("PRAGMA journal_mode=WAL;CREATE TABLE IF NOT EXISTS rules(id TEXT PRIMARY KEY,name TEXT NOT NULL,contains TEXT NOT NULL,extension TEXT NOT NULL,category TEXT NOT NULL);CREATE TABLE IF NOT EXISTS rule_order(rule_id TEXT PRIMARY KEY,priority INTEGER NOT NULL);INSERT OR IGNORE INTO rule_order(rule_id,priority) SELECT id,rowid FROM rules;CREATE TABLE IF NOT EXISTS proposals(id TEXT PRIMARY KEY,src TEXT NOT NULL,dst TEXT NOT NULL,name TEXT NOT NULL,category TEXT NOT NULL,why TEXT NOT NULL,size INTEGER NOT NULL,mtime INTEGER NOT NULL,status TEXT NOT NULL,created TEXT NOT NULL);CREATE TABLE IF NOT EXISTS operations(id TEXT PRIMARY KEY,batch TEXT NOT NULL,src TEXT NOT NULL,dst TEXT NOT NULL,hash TEXT NOT NULL,status TEXT NOT NULL,created TEXT NOT NULL);")?;{let mut q=db.prepare("SELECT id,src,dst,hash FROM operations WHERE status='pending'")?;let pending=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?)))?.collect::<Result<Vec<_>,_>>()?;for(id,src,dst,hash)in pending{let status=if !Path::new(&src).exists()&&Path::new(&dst).is_file()&&digest(Path::new(&dst)).ok().as_deref()==Some(&hash){"done"}else{"failed"};db.execute("UPDATE operations SET status=?1 WHERE id=?2",params![status,id])?;if status=="done"{db.execute("UPDATE proposals SET status='applied' WHERE src=?1 AND status='pending'",params![src])?;}}}
{let mut q=db.prepare("SELECT id,src,dst,hash FROM operations WHERE status='undoing'")?;let pending=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?)))?.collect::<Result<Vec<_>,_>>()?;for(id,src,dst,hash)in pending{let status=if Path::new(&src).is_file()&&!Path::new(&dst).exists()&&digest(Path::new(&src)).ok().as_deref()==Some(&hash){"undone"}else if !Path::new(&src).exists()&&Path::new(&dst).is_file()&&digest(Path::new(&dst)).ok().as_deref()==Some(&hash){"done"}else{"undo_failed"};db.execute("UPDATE operations SET status=?1 WHERE id=?2",params![status,id])?;}}

// Earlier builds may have left unclassified files pending. Fail closed for
// the default one-click flow; this changes the queue only, never user files.
db.execute("UPDATE proposals SET status='skipped' WHERE status='pending' AND category='Other' AND why='File type'",[])?;
Ok(App {root, db:Arc::new(Mutex::new(db)), allow_root, db_path})
}
/// Construct the in-process API router without opening a network port.
pub fn router(app:App)->Router {
Router::new().route("/api/keyword-search",post(keyword_search)).route("/api/rule-add",post(rule_add)).route("/api/rule-delete",post(rule_delete)).route("/api/rule-move",post(rule_move)).route("/api/health",get(health)).route("/api/state",get(state)).route("/api/sample",post(sample)).route("/api/preview",post(preview)).route("/api/search",post(semantic_search)).route("/api/extract",post(extract_preview)).route("/api/ai-suggest",post(ai_suggest)).route("/api/edit",post(edit_proposal)).route("/api/dismiss",post(dismiss)).route("/api/duplicates",post(duplicates)).route("/api/apply",post(apply)).route("/api/undo",post(undo)).with_state(app)
}
#[cfg(test)]mod tests{use super::*;#[test]fn sanitize(){assert_eq!(component("AC/DC: Live?"),"AC-DC- Live-");assert_eq!(component("CON.txt"),"_CON.txt");}#[test]fn edit_validation(){let src=Path::new("invoice.txt");assert!(validate_edit("Invoice 2026.txt","Finance",src).is_ok());for name in ["../oops.txt","CON.txt","invoice.pdf",".hidden.txt","Invoice?.txt"]{assert!(validate_edit(name,"Finance",src).is_err(),"{name}");}assert!(validate_edit("Invoice.txt","../escape",src).is_err());}#[test]fn suggested_invoice(){let p=std::env::temp_dir().join(format!("dropsort-{}.txt",Uuid::new_v4()));fs::write(&p,"TAX INVOICE\nVendor: Acme Studio\nInvoice date: 2026-11-03\nInvoice No: INV-1042\n").unwrap();let(c,n,_)=suggest(&p);assert_eq!(c,"Finance");assert_eq!(n,"2026-11-03 - Acme Studio - INV-1042.txt");fs::remove_file(p).unwrap();}}
