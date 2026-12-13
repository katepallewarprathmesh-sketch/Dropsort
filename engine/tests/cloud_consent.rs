use axum::{body::{Body,to_bytes},http::{Request,StatusCode}};use serde_json::{json,Value};use tower::ServiceExt;
async fn post(router:&axum::Router,path:&str,data:Value)->(StatusCode,Value){let response=router.clone().oneshot(Request::post(path).header("content-type","application/json").body(Body::from(data.to_string())).unwrap()).await.unwrap();let status=response.status();let bytes=to_bytes(response.into_body(),200_000).await.unwrap();(status,serde_json::from_slice(&bytes).unwrap())}
#[tokio::test]async fn cloud_requests_require_explicit_consent_and_never_persist_the_key(){
 let base=std::env::temp_dir().join(format!("dropsort-cloud-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();let db=base.join("journal.sqlite3");std::fs::write(root.join("sample.txt"),"synthetic sample").unwrap();
 let app=dropsort_engine::open_selected_workspace(&root,&db).unwrap();let router=dropsort_engine::router(app);assert_eq!(post(&router,"/api/preview",json!({"folder":"."})).await.0,StatusCode::OK);
 let res=router.clone().oneshot(Request::get("/api/state").body(Body::empty()).unwrap()).await.unwrap();let state:Value=serde_json::from_slice(&to_bytes(res.into_body(),200_000).await.unwrap()).unwrap();let id=state["proposals"][0]["id"].as_str().unwrap();
 let secret="fake-test-key-keep-private";
 for payload in [json!({"id":id,"model":"gemini-3.5-flash-lite","provider":"gemini","api_key":secret}),json!({"id":id,"model":"gemini-3.5-flash-lite","provider":"gemini","api_key":secret,"cloud_consent":false})] {let (status,body)=post(&router,"/api/ai-suggest",payload).await;assert_eq!(status,StatusCode::BAD_REQUEST);assert!(!body.to_string().contains(secret));}
 let (status,body)=post(&router,"/api/search",json!({"query":"sample","model":"gemini-embedding-001","provider":"gemini","api_key":secret})).await;assert_eq!(status,StatusCode::BAD_REQUEST);assert!(!body.to_string().contains(secret));
 let (status,_)=post(&router,"/api/ai-suggest",json!({"id":id,"model":"x","provider":"other","api_key":secret,"cloud_consent":true})).await;assert_eq!(status,StatusCode::BAD_REQUEST);
 drop(router);let journal=std::fs::read(&db).unwrap();assert!(!String::from_utf8_lossy(&journal).contains(secret));assert!(root.join("sample.txt").exists());assert!(!root.join("Sorted").exists());std::fs::remove_dir_all(base).unwrap();
}
