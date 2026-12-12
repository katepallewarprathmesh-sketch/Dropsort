use std::{path::PathBuf, net::SocketAddr};
#[tokio::main] async fn main()->Result<(),Box<dyn std::error::Error + Send + Sync>>{
 let base=PathBuf::from(std::env::var("DROPSORT_ROOT").unwrap_or_else(|_|"./workspace".into()));
 std::fs::create_dir_all(&base)?;
 let app=dropsort_engine::open_workspace(&base,&base.join("dropsort.sqlite3"))?;
 let addr:SocketAddr=std::env::var("DROPSORT_ENGINE_ADDR").unwrap_or_else(|_|"127.0.0.1:4312".into()).parse()?;
 let listener=tokio::net::TcpListener::bind(addr).await?;
 println!("DropSort Rust engine: {addr}; workspace: {}",base.display());
 axum::serve(listener,dropsort_engine::router(app)).await?;Ok(())
}
