mod server;

use anyhow::Result;
use rmcp::transport::stdio;
use rmcp::ServiceExt;
use server::AltiusServer;

#[tokio::main]
async fn main() -> Result<()> {
    let service = AltiusServer::new().serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
