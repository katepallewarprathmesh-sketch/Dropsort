#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::sync::Mutex;
use axum::{body::{Body, to_bytes}, http::Request};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;
use tower::ServiceExt;

struct Workspace { inner: Mutex<WorkspaceInner> }
struct WorkspaceInner { app: dropsort_engine::App, watcher: Option<dropsort_engine::watch::WatchHandle> }


#[tauri::command]
async fn desktop_api(state:State<'_,Workspace>, path:String, body:Option<serde_json::Value>) -> Result<serde_json::Value,String> {
    let get = matches!(path.as_str(), "health" | "state");
    let post = matches!(path.as_str(), "sample" | "preview" | "keyword-search" | "rule-add" | "rule-delete" | "rule-move" | "apply" | "undo" | "edit" | "dismiss" | "duplicates" | "ai-suggest" | "extract" | "search");
    if (!get && !post) || (get && body.is_some()) || (post && body.is_none()) {return Err("Unknown action.".into())}
    let payload = match body {Some(data)=>serde_json::to_vec(&data).map_err(|e|e.to_string())?,None=>Vec::new()};
    if payload.len()>64_000 {return Err("Request is too large.".into())}
    let app=state.inner.lock().map_err(|_|"Could not open the workspace.")?.app.clone();
    let request=Request::builder().uri(format!("/api/{path}")).method(if get {"GET"}else{"POST"}).header("content-type","application/json").body(Body::from(payload)).map_err(|e|e.to_string())?;
    let response=dropsort_engine::router(app).oneshot(request).await.map_err(|e|e.to_string())?;
    let status=response.status();
    let bytes=to_bytes(response.into_body(),2_000_000).await.map_err(|e|e.to_string())?;
    let value:serde_json::Value=serde_json::from_slice(&bytes).map_err(|_|"Could not read the engine response.")?;
    if !status.is_success(){return Err(value.get("error").and_then(|v|v.as_str()).unwrap_or("The action could not be completed.").to_string())}
    Ok(value)
}

#[tauri::command]
async fn choose_folder(handle:tauri::AppHandle, state:State<'_,Workspace>) -> Result<Option<String>,String> {
    let picker=handle.clone();
    let selected=tauri::async_runtime::spawn_blocking(move || picker.dialog().file().set_title("Choose a folder for DropSort").blocking_pick_folder()).await.map_err(|e|e.to_string())?;
    let Some(folder)=selected else {return Ok(None)};
    let path=folder.into_path().map_err(|e|e.to_string())?.canonicalize().map_err(|e|e.to_string())?;
    let data=handle.path().app_data_dir().map_err(|e|e.to_string())?;
    let journals=data.join("journals");std::fs::create_dir_all(&journals).map_err(|e|e.to_string())?;
    let key=blake3::hash(path.to_string_lossy().as_bytes()).to_hex().to_string();
    let app=dropsort_engine::open_selected_workspace(&path,&journals.join(format!("{key}.sqlite3"))).map_err(|e|e.to_string())?;
    let mut workspace=state.inner.lock().map_err(|_|"Could not open the workspace.")?;
    if let Some(mut watcher)=workspace.watcher.take(){watcher.stop();}
    workspace.app=app;
    Ok(Some(path.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn watch_start(state:State<'_,Workspace>) -> Result<dropsort_engine::watch::WatchStatus,String> {
    let mut workspace=state.inner.lock().map_err(|_|"Could not open the workspace.")?;
    if let Some(w)=workspace.watcher.as_ref(){if w.status().running{return Ok(w.status())}}
    if let Some(mut old)=workspace.watcher.take(){old.stop();}
    let watcher=dropsort_engine::watch::start(workspace.app.clone())?;
    let status=watcher.status();workspace.watcher=Some(watcher);Ok(status)
}
#[tauri::command]
async fn watch_stop(state:State<'_,Workspace>) -> Result<(),String> {
    let mut workspace=state.inner.lock().map_err(|_|"Could not open the workspace.")?;
    if let Some(mut w)=workspace.watcher.take(){w.stop();}Ok(())
}
#[tauri::command]
async fn watch_status(state:State<'_,Workspace>) -> Result<Option<dropsort_engine::watch::WatchStatus>,String> {
    let workspace=state.inner.lock().map_err(|_|"Could not open the workspace.")?;
    Ok(workspace.watcher.as_ref().map(|w|w.status()))
}

fn main(){
    tauri::Builder::default().plugin(tauri_plugin_dialog::init()).setup(|app|{
        let data=app.path().app_data_dir()?;std::fs::create_dir_all(&data)?;
        let engine=dropsort_engine::open_workspace(&data.join("workspace"),&data.join("workspace.sqlite3")).map_err(|e|std::io::Error::other(e.to_string()))?;
        app.manage(Workspace{inner:Mutex::new(WorkspaceInner{app:engine,watcher:None})});Ok(())
    }).invoke_handler(tauri::generate_handler![desktop_api,choose_folder,watch_start,watch_stop,watch_status]).run(tauri::generate_context!()).expect("DropSort could not start");
}
