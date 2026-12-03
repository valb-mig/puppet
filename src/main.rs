mod core;
mod infra;

use std::env;
use std::sync::Arc;

use crate::core::agent::Agent;
use crate::core::source::Source;

const PORT: u16 = 7330;
const CLAUDE: &str = "npx -y @agentclientprotocol/claude-agent-acp";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = env::var("PUPPET_PORT").ok().and_then(|port| port.parse().ok()).unwrap_or(PORT);
    let command = env::var("PUPPET_CLAUDE").unwrap_or_else(|_| CLAUDE.to_owned());
    let source: Arc<dyn Source> = Arc::new(infra::claude::Source::local());
    let agent: Arc<dyn Agent> = Arc::new(infra::acp::Agent::spawn(command));
    let warm = source.clone();
    tokio::task::spawn_blocking(move || warm.all());
    infra::http::serve(source, agent, port).await
}
