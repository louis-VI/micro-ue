use micro_ue_server::app;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let static_dir = std::env::var("MICRO_UE_STATIC").unwrap_or_else(|_| "web/dist".into());
    let address = std::env::var("MICRO_UE_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Micro UE → http://{address}");
    axum::serve(listener, app(PathBuf::from(static_dir))).await
}
