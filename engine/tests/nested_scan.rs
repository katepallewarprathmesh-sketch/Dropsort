//! Regression tests for choosing a folder containing subfolders.
use axum::{body::{Body, to_bytes}, http::{Request, StatusCode}};
use serde_json::{json, Value};
use tower::ServiceExt;
async fn call(router:&axum::Router, path:&str, data:Option<Value>)->Value {
    let mut req=Request::builder().uri(path);
    let body=if let Some(data)=data { req=req.method("POST").header("content-type","application/json");Body::from(data.to_string()) } else {Body::empty()};
    let response=router.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    assert_eq!(response.status(),StatusCode::OK);
    serde_json::from_slice(&to_bytes(response.into_body(),1_000_000).await.unwrap()).unwrap()
}
#[tokio::test]
async fn nested_files_are_reviewed_not_moved_and_skipped_directories_are_excluded() {
    let base=std::env::temp_dir().join(format!("dropsort-nested-{}",uuid::Uuid::new_v4()));
    let root=base.join("selected folder");
    for dir in ["Invoices/2026","Photos","Sorted/Documents",".private","webapp/src","node_modules/pkg"] {std::fs::create_dir_all(root.join(dir)).unwrap();}
    std::fs::write(root.join("Invoices/2026/receipt.txt"),b"invoice sample").unwrap();
    std::fs::write(root.join("Photos/trip.jpg"),b"example image").unwrap();
    std::fs::write(root.join("Sorted/Documents/old.txt"),b"already sorted").unwrap();
    std::fs::write(root.join(".private/secret.txt"),b"secret").unwrap();
    std::fs::write(root.join("webapp/package.json"),b"{}").unwrap();
    std::fs::write(root.join("webapp/src/main.js"),b"project file").unwrap();
    std::fs::write(root.join("node_modules/pkg/lib.js"),b"dependency").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();
    let router=dropsort_engine::router(app);
    let scan=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;
    assert_eq!(scan["count"],2);assert!(scan["skipped"].as_u64().unwrap()>=4);assert_eq!(scan["limited"],false);
    let state=call(&router,"/api/state",None).await;
    let proposals=state["proposals"].as_array().unwrap();assert_eq!(proposals.len(),2);
    let receipt=proposals.iter().find(|p|p["src"].as_str().unwrap().ends_with("receipt.txt")).unwrap();
    let id=receipt["id"].as_str().unwrap();
    assert!(root.join("Invoices/2026/receipt.txt").is_file());assert!(!root.join("Sorted/Finance/receipt.txt").exists());
    let result=call(&router,"/api/apply",Some(json!({"ids":[id]}))).await;assert_eq!(result["count"],1);assert!(result["errors"].as_array().unwrap().is_empty());
    assert!(!root.join("Invoices/2026/receipt.txt").exists());assert!(root.join("Sorted/Finance/receipt.txt").is_file());
    let state=call(&router,"/api/state",None).await;let batch=state["operations"][0]["batch"].as_str().unwrap();
    let undo=call(&router,"/api/undo",Some(json!({"batch":batch}))).await;assert_eq!(undo["count"],1);
    assert_eq!(std::fs::read(root.join("Invoices/2026/receipt.txt")).unwrap(),b"invoice sample");
    assert!(root.join(".private/secret.txt").is_file());assert!(root.join("webapp/src/main.js").is_file());
    drop(router);std::fs::remove_dir_all(base).unwrap();
}
#[cfg(unix)]
#[tokio::test]
async fn symlinked_directories_are_not_followed() {
    use std::os::unix::fs::symlink;
    let base=std::env::temp_dir().join(format!("dropsort-link-{}",uuid::Uuid::new_v4()));let root=base.join("files");let outside=base.join("outside");
    std::fs::create_dir_all(&root).unwrap();std::fs::create_dir_all(&outside).unwrap();std::fs::write(outside.join("private.txt"),b"do not touch").unwrap();
    symlink(&outside,root.join("linked")).unwrap();let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
    let scan=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;assert_eq!(scan["count"],0);assert!(scan["skipped"].as_u64().unwrap()>=1);assert!(outside.join("private.txt").is_file());
    drop(router);std::fs::remove_dir_all(base).unwrap();
}
#[tokio::test]
async fn file_limit_is_reported_instead_of_silently_omitting_the_rest() {
    let base=std::env::temp_dir().join(format!("dropsort-limit-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
    for i in 0..205{std::fs::write(root.join(format!("file-{i}.txt")),b"sample").unwrap();}
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
    let scan=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;assert_eq!(scan["count"],200);assert_eq!(scan["limited"],true);assert!(!root.join("Sorted").exists());
    let second=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;assert_eq!(second["count"],0);assert_eq!(second["limited"],true);
    let state=call(&router,"/api/state",None).await;assert_eq!(state["proposals"].as_array().unwrap().len(),200);
    drop(router);std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn one_click_renames_and_moves_then_undo_restores_original_without_overwriting() {
    let base=std::env::temp_dir().join(format!("dropsort-sort-rename-{}",uuid::Uuid::new_v4()));
    let root=base.join("files");std::fs::create_dir_all(root.join("Sorted/Finance")).unwrap();
    let original=root.join("document.txt");
    let contents=b"TAX INVOICE\nVendor: Acme Studio\nInvoice date: 2026-11-03\nInvoice No: INV-1042\n";
    let collision=root.join("Sorted/Finance/2026-11-03 - Acme Studio - INV-1042.txt");
    std::fs::write(&original,contents).unwrap();std::fs::write(&collision,b"existing file").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
    let scan=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;assert_eq!(scan["count"],1);
    assert_eq!(std::fs::read(&original).unwrap(),contents);assert_eq!(std::fs::read(&collision).unwrap(),b"existing file");
    let state=call(&router,"/api/state",None).await;let proposal=&state["proposals"][0];
    assert_eq!(proposal["name"],"2026-11-03 - Acme Studio - INV-1042.txt");
    let result=call(&router,"/api/apply",Some(json!({"ids":[proposal["id"]]}))).await;
    assert_eq!(result["count"],1);assert!(result["errors"].as_array().unwrap().is_empty());
    let renamed=root.join("Sorted/Finance/2026-11-03 - Acme Studio - INV-1042 (2).txt");
    assert!(!original.exists());assert_eq!(std::fs::read(&renamed).unwrap(),contents);assert_eq!(std::fs::read(&collision).unwrap(),b"existing file");
    let state=call(&router,"/api/state",None).await;let batch=state["operations"][0]["batch"].as_str().unwrap();
    let undo=call(&router,"/api/undo",Some(json!({"batch":batch}))).await;assert_eq!(undo["count"],1);
    assert_eq!(std::fs::read(&original).unwrap(),contents);assert!(!renamed.exists());assert_eq!(std::fs::read(&collision).unwrap(),b"existing file");
    drop(router);std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn unrecognized_files_are_left_in_place_unless_a_user_rule_applies() {
    let base=std::env::temp_dir().join(format!("dropsort-unknown-{}",uuid::Uuid::new_v4()));
    let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
    let unknown=root.join("data.xyz");std::fs::write(&unknown,b"unknown type").unwrap();
    let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
    let scan=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;
    assert_eq!(scan["count"],0);assert_eq!(scan["skipped"],1);assert!(unknown.is_file());
    let state=call(&router,"/api/state",None).await;assert_eq!(state["proposals"].as_array().unwrap().len(),0);
    let add=call(&router,"/api/rule-add",Some(json!({"name":"Known xyz", "contains":"", "extension":"xyz", "category":"Other"}))).await;assert_eq!(add["count"],1);
    let scan=call(&router,"/api/preview",Some(json!({"folder":"."}))).await;assert_eq!(scan["count"],1);
    let state=call(&router,"/api/state",None).await;assert_eq!(state["proposals"][0]["category"],"Other");assert!(unknown.is_file());
    drop(router);std::fs::remove_dir_all(base).unwrap();
}
