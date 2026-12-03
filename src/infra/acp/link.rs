use std::str::FromStr;
use std::sync::Arc;

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    CancelNotification, ContentBlock, InitializeRequest, NewSessionRequest, PromptRequest, RequestPermissionRequest,
    ResumeSessionRequest, SessionNotification,
};
use agent_client_protocol::{AcpAgent, Agent, Client};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot::Sender;

use super::shared::Shared;

pub enum Command {
    Create { cwd: String, blocks: Vec<ContentBlock>, reply: Sender<Option<String>> },
    Prompt { id: String, cwd: String, blocks: Vec<ContentBlock> },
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
        Command::Create { cwd, blocks, reply } => {
            tokio::spawn(create(cx.clone(), cwd, blocks, reply, shared.clone()));
        }
        Command::Prompt { id, cwd, blocks } => {
            tokio::spawn(prompt(cx.clone(), id, cwd, blocks, shared.clone()));
        }
        Command::Stop { id } => {
            shared.forget(&id);
            if let Err(error) = cx.send_notification(CancelNotification::new(id)) {
                eprintln!("puppet: não deu para parar: {error}");
            }
        }
    }
}

async fn create(
    cx: ConnectionTo<Agent>,
    cwd: String,
    blocks: Vec<ContentBlock>,
    reply: Sender<Option<String>>,
    shared: Arc<Shared>,
) {
    match cx.send_request(NewSessionRequest::new(cwd)).block_task().await {
        Ok(session) => {
            let id = session.session_id.to_string();
            shared.own(&id);
            let _ = reply.send(Some(id.clone()));
            turn(&cx, id, blocks, &shared).await;
        }
        Err(error) => {
            eprintln!("puppet: não deu para criar a conversa: {error}");
            let _ = reply.send(None);
        }
    }
}

async fn prompt(cx: ConnectionTo<Agent>, id: String, cwd: String, blocks: Vec<ContentBlock>, shared: Arc<Shared>) {
    if !shared.owns(&id) {
        shared.own(&id);
        if let Err(error) = cx.send_request(ResumeSessionRequest::new(id.clone(), cwd)).block_task().await {
            eprintln!("puppet: não deu para retomar {id}: {error}");
            shared.release(&id);
            return;
        }
    }
    turn(&cx, id, blocks, &shared).await;
}

async fn turn(cx: &ConnectionTo<Agent>, id: String, blocks: Vec<ContentBlock>, shared: &Shared) {
    let request = PromptRequest::new(id.clone(), blocks);
    if let Err(error) = cx.send_request(request).block_task().await {
        eprintln!("puppet: a mensagem para {id} falhou: {error}");
    }
    shared.forget(&id);
}
