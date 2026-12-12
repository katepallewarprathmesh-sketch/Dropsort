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
