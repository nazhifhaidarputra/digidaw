//! Development MCP server for DigiDAW project files.
//!
//! It edits through `karbeat-core-api` on a real audio engine without a sound card, so a project
//! gets the same checks, undo steps, and file format as in the app.

mod analysis;
mod lookup;
mod server;
mod session;
#[cfg(test)]
mod tests;
mod time;
mod tools;

use anyhow::Context;
use rmcp::{ServiceExt, transport::stdio};
use std::io::stderr;
use tokio::runtime::Builder;
use tracing_subscriber::EnvFilter;

use crate::server::ProjectServer;

fn main() -> anyhow::Result<()> {
    // Standard output carries the protocol, so the log goes to standard error.
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(stderr)
        .init();

    Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?
        .block_on(async {
            let service = ProjectServer::new()?
                .serve(stdio())
                .await
                .context("The client did not open the connection")?;
            service.waiting().await?;
            Ok(())
        })
}
