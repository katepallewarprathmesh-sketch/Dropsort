use axum::{body::{Body,to_bytes},http::{Request,StatusCode}};
use serde_json::{json,Value};
use tower::ServiceExt;

async fn request(router:&axum::Router,path:&str,body:Option<Value>,expected:StatusCode)->Value {
    let mut req=Request::builder().uri(path);
    let payload=if let Some(data)=body {req=req.method("POST").header("content-type","application/json");Body::from(data.to_string())} else {Body::empty()};
    let res=router.clone().oneshot(req.body(payload).unwrap()).await.unwrap();
    assert_eq!(res.status(),expected);
    serde_json::from_slice(&to_bytes(res.into_body(),100_000).await.unwrap()).unwrap()
}
#[tokio::test]
async fn rules_are_ordered_persistent_and_review_only() {
    let base=std::env::temp_dir().join(format!("dropsort-rules-{}",uuid::Uuid::new_v4()));
    let root=base.join("files");std::fs::create_dir_all(&root).unwrap();let db=base.join("journal.sqlite3");
    std::fs::write(root.join("WORK Invoice.PDF"),b"sample").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);
    let bad=json!({"name":"empty","contains":"","extension":"","category":"Finance"});
    request(&router,"/api/rule-add",Some(bad),StatusCode::BAD_REQUEST).await;
    let bad=json!({"name":"bad","contains":"work","extension":"../pdf","category":"Finance"});
    request(&router,"/api/rule-add",Some(bad),StatusCode::BAD_REQUEST).await;
    let first=json!({"name":"Work invoices","contains":"work","extension":"pdf","category":"Finance"});
    let second=json!({"name":"All PDFs","contains":"","extension":"pdf","category":"Travel"});
    assert_eq!(request(&router,"/api/rule-add",Some(first),StatusCode::OK).await["count"],1);
    assert_eq!(request(&router,"/api/rule-add",Some(second),StatusCode::OK).await["count"],1);
    let state=request(&router,"/api/state",None,StatusCode::OK).await;assert_eq!(state["rules"].as_array().unwrap().len(),2);
    request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;
    let state=request(&router,"/api/state",None,StatusCode::OK).await;
    assert_eq!(state["proposals"][0]["category"],"Finance");assert_eq!(state["proposals"][0]["why"],"Rule: Work invoices");
    assert!(root.join("WORK Invoice.PDF").exists());assert!(!root.join("Sorted").exists());
    let rule_id=state["rules"][0]["id"].as_str().unwrap().to_owned();let id=state["proposals"][0]["id"].as_str().unwrap();
    request(&router,"/api/dismiss",Some(json!({"ids":[id]})),StatusCode::OK).await;
    request(&router,"/api/rule-delete",Some(json!({"id":rule_id})),StatusCode::OK).await;
    request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;
    let state=request(&router,"/api/state",None,StatusCode::OK).await;assert_eq!(state["proposals"][0]["category"],"Travel");
    drop(router);
    let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);
    assert_eq!(request(&router,"/api/state",None,StatusCode::OK).await["rules"].as_array().unwrap().len(),1);
    drop(router);std::fs::remove_dir_all(base).unwrap();
}
#[tokio::test]
async fn changed_files_are_not_moved_and_collisions_never_overwrite() {
    let base=std::env::temp_dir().join(format!("dropsort-safety-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(root.join("Sorted/Documents")).unwrap();
    std::fs::write(root.join("report.txt"),b"original").unwrap();std::fs::write(root.join("Sorted/Documents/report.txt"),b"existing").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
    request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;
    let state=request(&router,"/api/state",None,StatusCode::OK).await;let id=state["proposals"][0]["id"].as_str().unwrap();
    std::fs::write(root.join("report.txt"),b"changed and longer").unwrap();
    let result=request(&router,"/api/apply",Some(json!({"ids":[id]})),StatusCode::OK).await;assert_eq!(result["count"],0);assert!(!result["errors"].as_array().unwrap().is_empty());
    assert_eq!(std::fs::read(root.join("Sorted/Documents/report.txt")).unwrap(),b"existing");assert_eq!(std::fs::read(root.join("report.txt")).unwrap(),b"changed and longer");
    request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;
    let state=request(&router,"/api/state",None,StatusCode::OK).await;let id=state["proposals"][0]["id"].as_str().unwrap();
    let result=request(&router,"/api/apply",Some(json!({"ids":[id]})),StatusCode::OK).await;assert_eq!(result["count"],1);
    assert_eq!(std::fs::read(root.join("Sorted/Documents/report.txt")).unwrap(),b"existing");assert_eq!(std::fs::read(root.join("Sorted/Documents/report (2).txt")).unwrap(),b"changed and longer");
    let state=request(&router,"/api/state",None,StatusCode::OK).await;let batch=state["operations"][0]["batch"].as_str().unwrap();
    std::fs::write(root.join("report.txt"),b"new file at original path").unwrap();
    let result=request(&router,"/api/undo",Some(json!({"batch":batch})),StatusCode::OK).await;assert_eq!(result["count"],0);assert_eq!(std::fs::read(root.join("report.txt")).unwrap(),b"new file at original path");
    assert_eq!(std::fs::read(root.join("Sorted/Documents/report (2).txt")).unwrap(),b"changed and longer");
    drop(router);std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn restart_reconciles_interrupted_operations_without_deleting_files(){
    let base=std::env::temp_dir().join(format!("dropsort-recover-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(root.join("Sorted/Documents")).unwrap();let db=base.join("journal.sqlite3");
    drop(dropsort_engine::open_selected_workspace(&root,&db).unwrap());
    let completed=root.join("Sorted/Documents/completed.txt");std::fs::write(&completed,b"complete").unwrap();
    let ambiguous_src=root.join("ambiguous.txt");let ambiguous_dst=root.join("Sorted/Documents/ambiguous.txt");std::fs::write(&ambiguous_src,b"both").unwrap();std::fs::write(&ambiguous_dst,b"both").unwrap();
    let restored=root.join("restored.txt");std::fs::write(&restored,b"restored").unwrap();let old_target=root.join("Sorted/Documents/restored.txt");
    let hash=|bytes:&[u8]|blake3::hash(bytes).to_hex().to_string();
    let conn=rusqlite::Connection::open(&db).unwrap();
    for (id,src,dst,h,status) in [("completed",root.join("completed.txt"),completed.clone(),hash(b"complete"),"pending"),("both",ambiguous_src.clone(),ambiguous_dst.clone(),hash(b"both"),"pending"),("restored",restored.clone(),old_target.clone(),hash(b"restored"),"undoing")] {
        conn.execute("INSERT INTO operations(id,batch,src,dst,hash,status,created) VALUES(?1,'batch',?2,?3,?4,?5,'2026-01-01T00:00:00Z')",rusqlite::params![id,src.to_string_lossy(),dst.to_string_lossy(),h,status]).unwrap();
    }drop(conn);
    let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);
    let state=request(&router,"/api/state",None,StatusCode::OK).await;
    let status=|id:&str|state["operations"].as_array().unwrap().iter().find(|v|v["id"]==id).unwrap()["status"].as_str().unwrap();
    assert_eq!(status("completed"),"done");assert_eq!(status("both"),"failed");assert_eq!(status("restored"),"undone");
    assert!(completed.exists()&&ambiguous_src.exists()&&ambiguous_dst.exists()&&restored.exists());
    drop(router);std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn long_filename_is_never_moved_with_a_changed_extension(){
    let base=std::env::temp_dir().join(format!("dropsort-long-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
    let filename=format!("{}.txt","a".repeat(145));let src=root.join(&filename);std::fs::write(&src,b"important").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
    request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;
    let state=request(&router,"/api/state",None,StatusCode::OK).await;let proposal=&state["proposals"][0];let id=proposal["id"].as_str().unwrap();
    let result=request(&router,"/api/apply",Some(json!({"ids":[id]})),StatusCode::OK).await;
    if result["count"]==0 {assert!(src.exists());assert_eq!(std::fs::read(&src).unwrap(),b"important");}
    else {let state=request(&router,"/api/state",None,StatusCode::OK).await;let dest=state["operations"][0]["dst"].as_str().unwrap();assert!(dest.to_ascii_lowercase().ends_with(".txt"));assert_eq!(std::fs::read(dest).unwrap(),b"important");}
    drop(router);std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn reordering_rules_changes_only_future_proposals_and_survives_restart(){
 let base=std::env::temp_dir().join(format!("dropsort-rule-order-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();let db=base.join("journal.sqlite3");std::fs::write(root.join("invoice.txt"),b"test").unwrap();
 let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);
 for (name,category) in [("first","Documents"),("second","Finance")] {request(&router,"/api/rule-add",Some(json!({"name":name,"contains":"invoice","extension":"","category":category})),StatusCode::OK).await;}
 request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;let state=request(&router,"/api/state",None,StatusCode::OK).await;
 let first=state["rules"][0]["id"].as_str().unwrap().to_string();let second=state["rules"][1]["id"].as_str().unwrap().to_string();let proposal=state["proposals"][0]["id"].as_str().unwrap().to_string();assert_eq!(state["proposals"][0]["category"],"Documents");
 request(&router,"/api/rule-move",Some(json!({"id":second,"direction":"up"})),StatusCode::OK).await;let state=request(&router,"/api/state",None,StatusCode::OK).await;assert_eq!(state["rules"][0]["id"],second);assert_eq!(state["rules"][1]["id"],first);assert_eq!(state["proposals"][0]["category"],"Documents");
 request(&router,"/api/rule-move",Some(json!({"id":first,"direction":"invalid"})),StatusCode::BAD_REQUEST).await;
 request(&router,"/api/dismiss",Some(json!({"ids":[proposal]})),StatusCode::OK).await;request(&router,"/api/preview",Some(json!({"folder":"."})),StatusCode::OK).await;assert_eq!(request(&router,"/api/state",None,StatusCode::OK).await["proposals"][0]["category"],"Finance");
 drop(router);let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);assert_eq!(request(&router,"/api/state",None,StatusCode::OK).await["rules"][0]["id"],second);
 drop(router);std::fs::remove_dir_all(base).unwrap();
}
#[tokio::test] async fn existing_rules_are_migrated_in_their_original_order(){
 let base=std::env::temp_dir().join(format!("dropsort-old-rules-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();let db=base.join("journal.sqlite3");
 let conn=rusqlite::Connection::open(&db).unwrap();conn.execute_batch("CREATE TABLE rules(id TEXT PRIMARY KEY,name TEXT NOT NULL,contains TEXT NOT NULL,extension TEXT NOT NULL,category TEXT NOT NULL); INSERT INTO rules VALUES('a','Old first','','txt','Finance'); INSERT INTO rules VALUES('b','Old second','','txt','Travel');").unwrap();drop(conn);
 let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);let state=request(&router,"/api/state",None,StatusCode::OK).await;assert_eq!(state["rules"][0]["id"],"a");assert_eq!(state["rules"][1]["id"],"b");
 request(&router,"/api/rule-move",Some(json!({"id":"b","direction":"up"})),StatusCode::OK).await;drop(router);
 let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);let state=request(&router,"/api/state",None,StatusCode::OK).await;assert_eq!(state["rules"][0]["id"],"b");assert_eq!(state["rules"][1]["id"],"a");drop(router);std::fs::remove_dir_all(base).unwrap();
}
