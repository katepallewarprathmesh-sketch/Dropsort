//! Opt-in, review-only monitoring of one user-selected folder.
//! Native notifications are coalesced; periodic reconciliation catches missed events.
use crate::{private_journal, signature, rules, App};
use chrono::Utc;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use rusqlite::params;
use serde::Serialize;
use std::{collections::HashMap, fs::{self, File}, path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}, mpsc::{self, SyncSender, TrySendError}}, thread::{self, JoinHandle}, time::{Duration, Instant}};
use uuid::Uuid;

const MAX_TRACKED: usize = 50_000;
const MAX_PENDING: usize = 5_000;
const MAX_PROPOSALS: i64 = 200;
const QUEUE_FULL: &str = "Review queue is full; organize or dismiss items to continue watching.";
const SETTLE: Duration = Duration::from_secs(3);
const RECONCILE: Duration = Duration::from_secs(60);
type Stamp = (i64, i64);

#[derive(Clone, Debug, Serialize)]
pub struct WatchStatus {
    pub running: bool,
    pub queued: u64,
    pub error: Option<String>,
}

pub struct WatchHandle {
    stop: Arc<AtomicBool>,
    status: Arc<Mutex<WatchStatus>>,
    thread: Option<JoinHandle<()>>,
}
impl WatchHandle {
    pub fn status(&self) -> WatchStatus {
        self.status.lock().map(|s|s.clone()).unwrap_or(WatchStatus{running:false,queued:0,error:Some("Could not read watcher status.".into())})
    }
    pub fn stop(&mut self) {
        self.stop.store(true,Ordering::Release);
        if let Some(t)=self.thread.take(){let _=t.join();}
    }
}
impl Drop for WatchHandle {fn drop(&mut self){self.stop()}}

fn eligible(app:&App,path:&Path)->Option<Stamp> {
    if path.parent()!=Some(app.root.as_path()) || private_journal(app,path) {return None}
    let name=path.file_name()?.to_str()?.to_ascii_lowercase();
    if name.starts_with('.') || name.starts_with("~$") || [".crdownload",".part",".tmp",".partial",".download"].iter().any(|e|name.ends_with(e)){return None}
    signature(path).ok()
}
fn root_is_safe(app:&App)->bool {
    fs::symlink_metadata(&app.root).map(|m|m.is_dir() && !m.file_type().is_symlink()).unwrap_or(false)
        && app.root.canonicalize().map(|p|p==app.root).unwrap_or(false)
}
fn scan(app:&App)->Result<HashMap<PathBuf,Stamp>,String>{
    if !root_is_safe(app){return Err("The watched folder is no longer available or has changed.".into())}
    let mut result=HashMap::new();
    for entry in fs::read_dir(&app.root).map_err(|e|format!("Cannot read watched folder: {e}"))? {
        let path=entry.map_err(|e|format!("Cannot read watched folder: {e}"))?.path();
        if let Some(sig)=eligible(app,&path){
            if result.len()>=MAX_TRACKED{return Err(format!("Watching supports up to {MAX_TRACKED} files in one folder."))}
            result.insert(path,sig);
        }
    }
    Ok(result)
}

// Queues only; no filesystem changes are performed here.
fn queue_file(app:&App,path:&Path,expected:Stamp)->Result<bool,String>{
    if !root_is_safe(app) || eligible(app,path)!=Some(expected) || !path.canonicalize().map(|p|p.starts_with(&app.root)).unwrap_or(false){return Ok(false)}
    File::open(path).map_err(|_|"Waiting until the file can be read.".to_string())?;
    let db=app.db.lock().map_err(|_|"Could not access the review journal.")?;
    let (category,name,why)=rules::suggest_for(&db,path)?;
    if eligible(app,path)!=Some(expected){return Ok(false)}
    let path_str=path.to_str().ok_or("Unsupported file name.")?;
    // Previously dismissed, applied, or undone versions should not reappear unchanged.
    let existing:Option<(String,i64,i64,String)>=db.query_row(
        "SELECT id,size,mtime,status FROM proposals WHERE src=?1 ORDER BY rowid DESC LIMIT 1",
        params![path_str],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).ok();
    if let Some((_,size,mtime,_))=&existing{if (*size,*mtime)==expected{return Ok(false)}}
    let pending:i64=db.query_row("SELECT COUNT(*) FROM proposals WHERE status='pending'",[],|r|r.get(0)).map_err(|e|e.to_string())?;
    if pending>=MAX_PROPOSALS && !existing.as_ref().map(|v|v.3=="pending").unwrap_or(false){return Err(QUEUE_FULL.into())}
    if let Some((id,_,_,status))=existing {if status=="pending" {db.execute("UPDATE proposals SET status='stale' WHERE id=?1",params![id]).map_err(|e|e.to_string())?;}}
    let dst=app.root.join("Sorted").join(&category).join(&name);
    db.execute("INSERT INTO proposals(id,src,dst,name,category,why,size,mtime,status,created) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'pending',?9)",params![Uuid::new_v4().to_string(),path_str,dst.to_string_lossy().to_string(),name,category,why,expected.0,expected.1,Utc::now().to_rfc3339()]).map_err(|e|e.to_string())?;
    Ok(true)
}

fn send_event(tx:&SyncSender<notify::Result<Event>>,overflow:&AtomicBool,event:notify::Result<Event>){
    match tx.try_send(event){Ok(())=>{},Err(TrySendError::Full(_))=>{overflow.store(true,Ordering::Release);},Err(TrySendError::Disconnected(_))=>{}}
}

/// Start monitoring a chosen folder for new or changed top-level files.
/// Existing files form a baseline; users may preview them manually.
pub fn start(app:App)->Result<WatchHandle,String>{
    if !app.allow_root {return Err("Choose a folder before starting the watcher.".into())}
    let mut known=scan(&app)?;
    let (tx,rx)=mpsc::sync_channel::<notify::Result<Event>>(1024);
    let overflow=Arc::new(AtomicBool::new(false));let flag=overflow.clone();
    let mut watcher=RecommendedWatcher::new(move |event|send_event(&tx,&flag,event),Config::default()).map_err(|e|format!("Could not start folder watching: {e}"))?;
    watcher.watch(&app.root,RecursiveMode::NonRecursive).map_err(|e|format!("Could not watch this folder: {e}"))?;
    let stop=Arc::new(AtomicBool::new(false));let stop_thread=stop.clone();
    let status=Arc::new(Mutex::new(WatchStatus{running:true,queued:0,error:None}));let status_thread=status.clone();
    let worker=thread::Builder::new().name("dropsort-watch".into()).spawn(move || {
        let _watcher=watcher;
        let mut pending:HashMap<PathBuf,(Stamp,Instant)>=HashMap::new();
        // Reconcile immediately to cover files arriving between baseline and watcher setup.
        let mut last_reconcile=Instant::now()-RECONCILE;
        let mut last_root_check=Instant::now();
        let mut next_attempt=Instant::now();
        let mut failure=None;
        while !stop_thread.load(Ordering::Acquire){
            match rx.recv_timeout(Duration::from_millis(250)){
                Ok(Ok(event))=>{
                    if matches!(event.kind,EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) | EventKind::Any){
                        for path in event.paths{
                            if path.parent()!=Some(app.root.as_path()){continue}
                            match eligible(&app,&path){
                                Some(sig)=>{if known.get(&path)!=Some(&sig) && pending.len()<MAX_PENDING{pending.insert(path,(sig,Instant::now()));}else if known.get(&path)!=Some(&sig){overflow.store(true,Ordering::Release);}},
                                None=>{known.remove(&path);pending.remove(&path);}
                            }
                        }
                    }
                },
                Ok(Err(e))=>{failure=Some(format!("Folder watcher stopped: {e}"));break},
                Err(mpsc::RecvTimeoutError::Disconnected)=>{failure=Some("Folder watcher disconnected.".into());break},
                Err(mpsc::RecvTimeoutError::Timeout)=>{}
            }
            if last_root_check.elapsed()>=Duration::from_secs(2){
                if !root_is_safe(&app){failure=Some("The watched folder is no longer available or has changed.".into());break}
                last_root_check=Instant::now();
            }
            if last_reconcile.elapsed()>=RECONCILE || (last_reconcile.elapsed()>=Duration::from_secs(2) && overflow.swap(false,Ordering::AcqRel)){
                match scan(&app){
                    Ok(snapshot)=>{
                        known.retain(|p,_|snapshot.contains_key(p));
                        pending.retain(|p,_|snapshot.contains_key(p));
                        for (path,sig) in snapshot{
                            if known.get(&path)!=Some(&sig) && !pending.contains_key(&path){
                                if pending.len()<MAX_PENDING{pending.insert(path,(sig,Instant::now()));}else{break}
                            }
                        }
                    },
                    Err(e)=>{failure=Some(e);break}
                }
                last_reconcile=Instant::now();
            }
            let ready:Vec<_>=if Instant::now()>=next_attempt {pending.iter().filter(|(_,(_,since))|since.elapsed()>=SETTLE).take(50).map(|(p,(sig,_))|(p.clone(),*sig)).collect()} else {Vec::new()};
            for (path,old_sig) in ready{
                match eligible(&app,&path){
                    Some(sig) if sig==old_sig=>match queue_file(&app,&path,sig){
                        Ok(was_queued)=>{known.insert(path.clone(),sig);pending.remove(&path);if let Ok(mut s)=status_thread.lock(){s.error=None;if was_queued{s.queued+=1}}},
                        Err(e)=>{let full=e==QUEUE_FULL;if let Ok(mut s)=status_thread.lock(){s.error=Some(e)}if let Some(value)=pending.get_mut(&path){value.1=Instant::now();}if full{next_attempt=Instant::now()+Duration::from_secs(5);break}}
                    },
                    Some(sig)=>{pending.insert(path,(sig,Instant::now()));},
                    None=>{pending.remove(&path);known.remove(&path);}
                }
            }
        }
        if let Ok(mut s)=status_thread.lock(){s.running=false;if failure.is_some(){s.error=failure}}
    }).map_err(|e|format!("Could not start folder watcher: {e}"))?;
    Ok(WatchHandle{stop,status,thread:Some(worker)})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_queue_defers_new_files_but_can_replace_changed_pending_file(){
        let base=std::env::temp_dir().join(format!("dropsort-watch-full-{}",Uuid::new_v4()));
        let root=base.join("files");fs::create_dir_all(&root).unwrap();
        let path=root.join("new.txt");fs::write(&path,"contents").unwrap();
        let app=crate::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();
        let path=path.canonicalize().unwrap();
        {
            let db=app.db.lock().unwrap();
            for i in 0..MAX_PROPOSALS {
                db.execute("INSERT INTO proposals(id,src,dst,name,category,why,size,mtime,status,created) VALUES(?1,?2,'x','x','Other','test',1,1,'pending','now')",params![i.to_string(),format!("different-{i}")]).unwrap();
            }
        }
        let stamp=signature(&path).unwrap();
        assert_eq!(queue_file(&app,&path,stamp).unwrap_err(),QUEUE_FULL);
        {
            let db=app.db.lock().unwrap();
            db.execute("UPDATE proposals SET src=?1 WHERE id='0'",params![path.to_str().unwrap()]).unwrap();
        }
        assert!(queue_file(&app,&path,stamp).unwrap());
        let db=app.db.lock().unwrap();
        assert_eq!(db.query_row("SELECT COUNT(*) FROM proposals WHERE status='pending'",[],|r|r.get::<_,i64>(0)).unwrap(),MAX_PROPOSALS);
        drop(db);drop(app);fs::remove_dir_all(base).unwrap();
    }
}
