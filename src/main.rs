mod core;
mod infra;

use std::env;
use std::process::ExitCode;
use std::sync::Arc;

use crate::core::agent::Agent;
use crate::core::source::Source;

const PORT: u16 = 7330;
const CLAUDE: &str = "npx -y @agentclientprotocol/claude-agent-acp";
const USAGE: &str = "uso: puppet [serve]\n\n  puppet        mostra o link e o QR code do painel\n  puppet serve  sobe o serviço";

async fn serve(port: u16) -> std::io::Result<()> {
    let command = env::var("PUPPET_CLAUDE").unwrap_or_else(|_| CLAUDE.to_owned());
    let source: Arc<dyn Source> = Arc::new(infra::claude::Source::local());
    let agent: Arc<dyn Agent> = Arc::new(infra::acp::Agent::spawn(command));
    let warm = source.clone();
    tokio::task::spawn_blocking(move || warm.all());
    infra::http::serve(source, agent, port).await
}

#[tokio::main]
async fn main() -> ExitCode {
    let port = env::var("PUPPET_PORT").ok().and_then(|port| port.parse().ok()).unwrap_or(PORT);
    match env::args().nth(1).as_deref() {
        Some("serve") => match serve(port).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("puppet: {error}");
                ExitCode::FAILURE
            }
        },
        None | Some("link") => {
            infra::cli::link::show(port);
            ExitCode::SUCCESS
        }
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(_) => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
