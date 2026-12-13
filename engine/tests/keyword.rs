use axum::{body::{Body,to_bytes},http::{Request,StatusCode}};use serde_json::{json,Value};use tower::ServiceExt;
async fn post(r:&axum::Router,path:&str,body:Value,status:StatusCode)->Value{let req=Request::post(path).header("content-type","application/json").body(Body::from(body.to_string())).unwrap();let res=r.clone().oneshot(req).await.unwrap();assert_eq!(res.status(),status);serde_json::from_slice(&to_bytes(res.into_body(),300_000).await.unwrap()).unwrap()}
#[tokio::test] async fn keyword_search_is_bounded_local_and_review_only(){
 let base=std::env::temp_dir().join(format!("dropsort-keyword-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
 std::fs::write(root.join("BUDGET.txt"),"Quarterly expenses for Pune studio\n").unwrap();std::fs::write(root.join("notes.txt"),"Completely unrelated\n").unwrap();std::fs::write(root.join("record.pdf"),"Pune studio").unwrap();
 let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);
 post(&router,"/api/preview",json!({"folder":"."}),StatusCode::OK).await;
 let result=post(&router,"/api/keyword-search",json!({"query":"pUnE STUDIO"}),StatusCode::OK).await;assert_eq!(result["scanned"],3);assert_eq!(result["hits"].as_array().unwrap().len(),1);assert_eq!(result["hits"][0]["method"],"Plain text, first 32 KB");
 let result=post(&router,"/api/keyword-search",json!({"query":"budget"}),StatusCode::OK).await;assert_eq!(result["hits"][0]["method"],"Filename");
 std::fs::write(root.join("BUDGET.txt"),"Changed content longer than before").unwrap();let result=post(&router,"/api/keyword-search",json!({"query":"budget"}),StatusCode::OK).await;assert_eq!(result["skipped"],1);assert!(result["hits"].as_array().unwrap().is_empty());
 post(&router,"/api/keyword-search",json!({"query":"\n"}),StatusCode::BAD_REQUEST).await;post(&router,"/api/keyword-search",json!({"query":"a".repeat(301)}),StatusCode::BAD_REQUEST).await;
 assert!(!root.join("Sorted").exists());assert!(root.join("notes.txt").exists());drop(router);std::fs::remove_dir_all(base).unwrap();
}
#[tokio::test] async fn keyword_search_limits_queue_and_results(){
 let base=std::env::temp_dir().join(format!("dropsort-keyword-limit-{}",uuid::Uuid::new_v4()));let root=base.join("files");std::fs::create_dir_all(&root).unwrap();
 for i in 0..75 {std::fs::write(root.join(format!("match-{i}.txt")),"sample").unwrap();}
 let app=dropsort_engine::open_selected_workspace(&root,&base.join("journal.sqlite3")).unwrap();let router=dropsort_engine::router(app);post(&router,"/api/preview",json!({"folder":"."}),StatusCode::OK).await;
 let result=post(&router,"/api/keyword-search",json!({"query":"match"}),StatusCode::OK).await;assert_eq!(result["scanned"],75);assert_eq!(result["hits"].as_array().unwrap().len(),50);assert_eq!(result["limited"],true);
 drop(router);std::fs::remove_dir_all(base).unwrap();
}
