//! A desktop shell can call the Rust router in-process without exposing a local TCP port.
use axum::{body::{Body, to_bytes}, http::{Request, StatusCode}};
use tower::ServiceExt;

#[tokio::test]
async fn engine_can_run_without_a_network_listener() {
    let base = std::env::temp_dir().join(format!("dropsort-embedded-{}", uuid::Uuid::new_v4()));
    let root = base.join("workspace");
    let db = base.join("journal.sqlite3");
    std::fs::create_dir_all(&base).unwrap();
    let app = dropsort_engine::open_workspace(&root, &db).unwrap();
    let router = dropsort_engine::router(app);
    let response = router.clone().oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap()).unwrap();
    assert_eq!(json["engine"], "rust");
    let response = router.oneshot(Request::builder().uri("/api/state").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(db.exists());
    assert!(!root.join("dropsort.sqlite3").exists());
    std::fs::remove_dir_all(base).unwrap();
}

#[tokio::test]
async fn selected_folder_is_read_only_until_approved_and_journal_is_not_previewed() {
    let base = std::env::temp_dir().join(format!("dropsort-selected-{}", uuid::Uuid::new_v4()));
    let root = base.join("my files");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("example.txt"),"A simple document").unwrap();
    let db = root.join("journal.sqlite3");
    let app = dropsort_engine::open_selected_workspace(&root,&db).unwrap();
    assert!(!root.join("Downloads").exists());
    assert!(!root.join("Sorted").exists());
    let router = dropsort_engine::router(app);
    let response=router.clone().oneshot(Request::builder().method("POST").uri("/api/preview").header("Content-Type","application/json").body(Body::from(r#"{"folder":"."}"#)).unwrap()).await.unwrap();
    assert_eq!(response.status(),StatusCode::OK);
    let data:serde_json::Value=serde_json::from_slice(&to_bytes(response.into_body(),4096).await.unwrap()).unwrap();
    assert_eq!(data["count"],1);
    assert!(root.join("example.txt").exists());
    assert!(!root.join("Sorted").exists());
    let state=router.clone().oneshot(Request::builder().uri("/api/state").body(Body::empty()).unwrap()).await.unwrap();
    let state:serde_json::Value=serde_json::from_slice(&to_bytes(state.into_body(),16_384).await.unwrap()).unwrap();
    let id=state["proposals"][0]["id"].as_str().unwrap();
    let req=Request::builder().method("POST").uri("/api/apply").header("Content-Type","application/json").body(Body::from(serde_json::json!({"ids":[id]}).to_string())).unwrap();
    let moved=router.clone().oneshot(req).await.unwrap();
    let moved:serde_json::Value=serde_json::from_slice(&to_bytes(moved.into_body(),4096).await.unwrap()).unwrap();
    assert_eq!(moved["count"],1);assert!(!root.join("example.txt").exists());assert!(root.join("Sorted/Documents/example.txt").exists());
    let state=router.clone().oneshot(Request::builder().uri("/api/state").body(Body::empty()).unwrap()).await.unwrap();
    let state:serde_json::Value=serde_json::from_slice(&to_bytes(state.into_body(),16_384).await.unwrap()).unwrap();
    let batch=state["operations"][0]["batch"].as_str().unwrap();
    let req=Request::builder().method("POST").uri("/api/undo").header("Content-Type","application/json").body(Body::from(serde_json::json!({"batch":batch}).to_string())).unwrap();
    let undone=router.clone().oneshot(req).await.unwrap();
    let undone:serde_json::Value=serde_json::from_slice(&to_bytes(undone.into_body(),4096).await.unwrap()).unwrap();
    assert_eq!(undone["count"],1);assert_eq!(std::fs::read_to_string(root.join("example.txt")).unwrap(),"A simple document");
    drop(router);
    std::fs::remove_dir_all(base).unwrap();
}
