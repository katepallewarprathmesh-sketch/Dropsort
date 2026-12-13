use axum::{body::{Body,to_bytes},http::{Request,StatusCode}};
use tower::ServiceExt;
use std::{path::Path,time::{Duration,Instant}};

async fn request(router:&axum::Router, path:&str, body:Option<serde_json::Value>)->serde_json::Value{
    let mut builder=Request::builder().uri(path);
    let payload=if let Some(b)=body {builder=builder.method("POST").header("content-type","application/json");Body::from(b.to_string())} else {Body::empty()};
    let result=router.clone().oneshot(builder.body(payload).unwrap()).await.unwrap();
    assert_eq!(result.status(),StatusCode::OK);
    serde_json::from_slice(&to_bytes(result.into_body(),100_000).await.unwrap()).unwrap()
}
async fn wait_for_count(w:&dropsort_engine::watch::WatchHandle,n:u64){
    let deadline=Instant::now()+Duration::from_secs(15);
    while w.status().queued<n && Instant::now()<deadline {tokio::time::sleep(Duration::from_millis(100)).await;}
    assert!(w.status().queued>=n,"watcher failed: {:?}",w.status());
}
#[tokio::test]
async fn watcher_queues_settled_changes_without_moving_files_and_stops_cleanly(){
    let base=std::env::temp_dir().join(format!("dropsort-watcher-{}",uuid::Uuid::new_v4()));
    let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("existing.txt"),"already here").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();
    let router=dropsort_engine::router(app.clone());let mut watch=dropsort_engine::watch::start(app).unwrap();
    assert!(watch.status().running);
    // Browser-style temp file must not be suggested; rename to final once downloaded.
    std::fs::write(root.join("invoice.txt.part"),"partial").unwrap();
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(watch.status().queued,0);
    std::fs::write(root.join("invoice.txt.part"),"Invoice from studio").unwrap();
    std::fs::rename(root.join("invoice.txt.part"),root.join("invoice.txt")).unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(watch.status().queued,0,"file must settle before review");
    wait_for_count(&watch,1).await;
    let state=request(&router,"/api/state",None).await;
    assert_eq!(state["proposals"].as_array().unwrap().len(),1,"existing files are baseline only");
    assert!(root.join("invoice.txt").exists());assert!(!root.join("Sorted").exists());
    let id=state["proposals"][0]["id"].as_str().unwrap();
    assert_eq!(request(&router,"/api/apply",Some(serde_json::json!({"ids":[id]}))).await["count"],1);
    let state=request(&router,"/api/state",None).await;
    let batch=state["operations"][0]["batch"].as_str().unwrap();
    assert_eq!(request(&router,"/api/undo",Some(serde_json::json!({"batch":batch}))).await["count"],1);
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(watch.status().queued,1,"undo must not queue the same file again");
    assert_eq!(std::fs::read_to_string(root.join("invoice.txt")).unwrap(),"Invoice from studio");
    // A changed file should get a new proposal, while no move occurs.
    std::fs::write(root.join("invoice.txt"),"Updated invoice with different length").unwrap();
    wait_for_count(&watch,2).await;
    assert!(Path::new(&root.join("invoice.txt")).exists());
    watch.stop();assert!(!watch.status().running);
    std::fs::write(root.join("after-stop.txt"),"new").unwrap();
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert_eq!(watch.status().queued,2);
    drop(watch);drop(router);std::fs::remove_dir_all(base).unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn watcher_stops_if_selected_folder_is_replaced_by_symlink(){
    use std::os::unix::fs::symlink;
    let base=std::env::temp_dir().join(format!("dropsort-watch-symlink-{}",uuid::Uuid::new_v4()));
    let root=base.join("selected");let outside=base.join("outside");
    std::fs::create_dir_all(&root).unwrap();std::fs::create_dir_all(&outside).unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();
    let mut watch=dropsort_engine::watch::start(app).unwrap();
    std::fs::rename(&root,base.join("old-folder")).unwrap();symlink(&outside,&root).unwrap();
    std::fs::write(outside.join("not-yours.txt"),"outside").unwrap();
    let deadline=Instant::now()+Duration::from_secs(5);
    while watch.status().running && Instant::now()<deadline {tokio::time::sleep(Duration::from_millis(100)).await;}
    assert!(!watch.status().running,"watcher should stop when root becomes a symlink");
    assert_eq!(watch.status().queued,0);assert!(watch.status().error.is_some());
    watch.stop();drop(watch);std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn watcher_applies_saved_rules_to_new_files_without_moving_them(){
    let base=std::env::temp_dir().join(format!("dropsort-watch-rules-{}",uuid::Uuid::new_v4()));
    let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();
    let router=dropsort_engine::router(app.clone());
    request(&router,"/api/rule-add",Some(serde_json::json!({"name":"Receipts","contains":"receipt","extension":"txt","category":"Finance"}))).await;
    let mut watch=dropsort_engine::watch::start(app).unwrap();
    std::fs::write(root.join("Receipt.txt"),"dinner out").unwrap();wait_for_count(&watch,1).await;
    let state=request(&router,"/api/state",None).await;assert_eq!(state["proposals"][0]["category"],"Finance");assert_eq!(state["proposals"][0]["why"],"Rule: Receipts");
    assert!(root.join("Receipt.txt").exists());assert!(!root.join("Sorted").exists());watch.stop();drop(watch);drop(router);std::fs::remove_dir_all(base).unwrap();
}
