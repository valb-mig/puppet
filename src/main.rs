mod core;
mod infra;

use std::env;
use std::sync::Arc;

use crate::core::source::Source;

const PORT: u16 = 7330;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PUPPET_PORT").ok().and_then(|port| port.parse().ok()).unwrap_or(PORT);
    let source: Arc<dyn Source> = Arc::new(infra::claude::Source::local());
    let warm = source.clone();
    tokio::task::spawn_blocking(move || warm.all());
    infra::http::serve(source, port).await
}
