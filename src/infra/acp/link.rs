use std::str::FromStr;
use std::sync::Arc;

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    CancelNotification, ContentBlock, InitializeRequest, PromptRequest, RequestPermissionRequest,
    ResumeSessionRequest, SessionNotification, TextContent,
};
use agent_client_protocol::{AcpAgent, Agent, Client};
use tokio::sync::mpsc::UnboundedReceiver;

use super::shared::Shared;

pub enum Command {
    Prompt { id: String, cwd: String, text: String },
    Stop { id: String },
}

pub async fn run(command: String, mut rx: UnboundedReceiver<Command>, shared: Arc<Shared>) {
    while let Some(first) = rx.recv().await {
        if let Err(error) = connect(&command, first, &mut rx, shared.clone()).await {
            eprintln!("puppet: agente caiu: {error}");
        }
        shared.reset();
    }
}

async fn connect(
    command: &str,
    first: Command,
    rx: &mut UnboundedReceiver<Command>,
    shared: Arc<Shared>,
) -> Result<(), agent_client_protocol::Error> {
    let agent = AcpAgent::from_str(command)?;
    let held = shared.clone();
    Client
        .v1()
        .name("puppet")
        .on_receive_notification(
            async move |_: SessionNotification, _| Ok(()),
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |request: RequestPermissionRequest, responder, _| {
                held.hold(request, responder);
                Ok(())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(agent, async |cx: ConnectionTo<Agent>| {
            cx.send_request(InitializeRequest::new(ProtocolVersion::V1)).block_task().await?;
            handle(&cx, first, &shared);
            while let Some(command) = rx.recv().await {
                handle(&cx, command, &shared);
            }
            Ok(())
        })
        .await
}

fn handle(cx: &ConnectionTo<Agent>, command: Command, shared: &Arc<Shared>) {
    match command {
        Command::Prompt { id, cwd, text } => {
            tokio::spawn(prompt(cx.clone(), id, cwd, text, shared.clone()));
        }
        Command::Stop { id } => {
            shared.forget(&id);
            if let Err(error) = cx.send_notification(CancelNotification::new(id)) {
                eprintln!("puppet: não deu para parar: {error}");
            }
        }
    }
}

async fn prompt(cx: ConnectionTo<Agent>, id: String, cwd: String, text: String, shared: Arc<Shared>) {
    if !shared.owns(&id) {
        shared.own(&id);
        if let Err(error) = cx.send_request(ResumeSessionRequest::new(id.clone(), cwd)).block_task().await {
            eprintln!("puppet: não deu para retomar {id}: {error}");
            shared.release(&id);
            return;
        }
    }
    let request = PromptRequest::new(id.clone(), vec![ContentBlock::Text(TextContent::new(text))]);
    if let Err(error) = cx.send_request(request).block_task().await {
        eprintln!("puppet: a mensagem para {id} falhou: {error}");
    }
    shared.forget(&id);
}
