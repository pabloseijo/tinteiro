use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

use tinteiro_sync::{SyncServerState, router};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let bind: SocketAddr = env::var("TINTEIRO_SYNC_BIND")
        .unwrap_or_else(|_| "0.0.0.0:8787".to_owned())
        .parse()
        .expect("invalid TINTEIRO_SYNC_BIND address");
    let data_dir = env::var("TINTEIRO_SYNC_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./tinteiro-sync-data"));

    let listener = TcpListener::bind(bind).await?;
    println!(
        "tinteiro-sync listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, router(SyncServerState::new(data_dir)))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
