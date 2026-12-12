use futures_util::{SinkExt, StreamExt};
use rustforge_core::{error, origin, Profile, Result};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU8, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tokio::{
    sync::{mpsc, oneshot, Notify},
    time::timeout,
};
use tokio_tungstenite::{
    connect_async_with_config,
    tungstenite::{protocol::WebSocketConfig, Message},
};

const UNKNOWN: &str =
    "WebRCON outcome is unknown. Check the server state before issuing another command.";
type Reply = oneshot::Sender<Result<String>>;

struct Call {
    command: String,
    reply: Reply,
    dispatch: Arc<AtomicU8>,
}

#[derive(Clone)]
struct Link {
    control: mpsc::Sender<Call>,
    telemetry: mpsc::Sender<Call>,
    stop: Arc<Notify>,
}

#[derive(Default)]
pub struct Connections(Mutex<HashMap<String, Link>>);

impl Connections {
    pub async fn send(
        &self,
        profile: &Profile,
        password: impl FnOnce() -> Result<String>,
        command: String,
        log: impl Fn(&str, &str) + Send + 'static,
    ) -> Result<String> {
        self.request(profile, password, command, log, false).await
    }

    pub async fn sample(
        &self,
        profile: &Profile,
        password: impl FnOnce() -> Result<String>,
        command: String,
        log: impl Fn(&str, &str) + Send + 'static,
    ) -> Result<String> {
        self.request(profile, password, command, log, true).await
    }

    async fn request(
        &self,
        profile: &Profile,
        password: impl FnOnce() -> Result<String>,
        command: String,
        log: impl Fn(&str, &str) + Send + 'static,
        sampling: bool,
    ) -> Result<String> {
        if command.is_empty() || command.len() > 8192 || command.contains(['\n', '\r', '\0']) {
            return Err("Enter a single console command of at most 8 KiB.".into());
        }
        let link = {
            let mut entries = self.0.lock().map_err(error)?;
            match entries
                .get(&profile.id)
                .filter(|entry| !entry.control.is_closed())
            {
                Some(link) => link.clone(),
                None => {
                    let mut endpoint = origin(&profile.rcon_endpoint, &["ws", "wss"])?;
                    endpoint
                        .path_segments_mut()
                        .map_err(|_| "Invalid WebRCON URL.")?
                        .clear()
                        .push(&password()?);
                    let (control, control_rx) = mpsc::channel(24);
                    let (telemetry, telemetry_rx) = mpsc::channel(8);
                    let link = Link {
                        control,
                        telemetry,
                        stop: Arc::default(),
                    };
                    entries.insert(profile.id.clone(), link.clone());
                    tokio::spawn(run_socket(
                        endpoint,
                        control_rx,
                        telemetry_rx,
                        link.stop.clone(),
                        log,
                    ));
                    link
                }
            }
        };
        let (reply, response) = oneshot::channel();
        // 0 queued, 1 sending or sent, 2 cancelled before sending.
        let dispatch = Arc::new(AtomicU8::new(0));
        let sender = if sampling {
            link.telemetry
        } else {
            link.control
        };
        sender
            .try_send(Call {
                command,
                reply,
                dispatch: dispatch.clone(),
            })
            .map_err(|_| "WebRCON queue is busy. Command was not sent.")?;
        match timeout(Duration::from_secs(12), response).await {
            Ok(Ok(result)) => result,
            _ if dispatch
                .compare_exchange(0, 2, Ordering::AcqRel, Ordering::Acquire)
                .is_err() =>
            {
                Err(UNKNOWN.into())
            }
            _ => Err("WebRCON disconnected or timed out before the command was sent.".into()),
        }
    }

    pub fn invalidate(&self, id: &str) {
        if let Ok(mut entries) = self.0.lock() {
            if let Some(link) = entries.remove(id) {
                link.stop.notify_one();
            }
        }
    }
}

async fn run_socket(
    endpoint: url::Url,
    mut control: mpsc::Receiver<Call>,
    mut telemetry: mpsc::Receiver<Call>,
    stop: Arc<Notify>,
    log: impl Fn(&str, &str),
) {
    let config = WebSocketConfig::default()
        .max_message_size(Some(8 * 1024 * 1024))
        .max_frame_size(Some(8 * 1024 * 1024));
    let Ok(Ok((mut socket, _))) = timeout(
        Duration::from_secs(3),
        connect_async_with_config(endpoint.as_str(), Some(config), false),
    )
    .await
    else {
        return;
    };
    let mut sequence = 0_i64;
    let mut pending: Option<Reply> = None;
    let idle = Duration::from_secs(20);
    let mut deadline = Box::pin(tokio::time::sleep(idle));
    loop {
        tokio::select! {
            biased;
            _=stop.notified()=>break,
            _=&mut deadline => break,
            call=control.recv(), if pending.is_none() && !(control.is_closed()&&control.is_empty()) => {
                if let Some(call)=call {
                    if !send_call(call,&mut sequence,&mut pending,&mut socket,deadline.as_mut()).await { break; }
                }
            }
            call=telemetry.recv(), if pending.is_none() && !(telemetry.is_closed()&&telemetry.is_empty()) => {
                if let Some(call)=call {
                    if !send_call(call,&mut sequence,&mut pending,&mut socket,deadline.as_mut()).await { break; }
                }
            }
            message=socket.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let Ok(packet)=serde_json::from_str::<Value>(&text) else {continue;};
                    let Some(message)=packet["Message"].as_str() else {continue;};
                    if packet["Identifier"].as_i64()==Some(sequence) {
                        if let Some(reply)=pending.take() {
                            let result=if matches!(packet["Type"].as_str(),Some("Error"|"Exception")) {Err(message.into())} else {Ok(message.into())};
                            let _=reply.send(result);
                            deadline.as_mut().reset(tokio::time::Instant::now()+idle);
                        }
                    } else {
                        log(packet["Type"].as_str().unwrap_or("rcon"),message);
                    }
                }
                Some(Ok(Message::Ping(_))) => {
                    if !matches!(timeout(Duration::from_secs(2),socket.flush()).await,Ok(Ok(()))) {break;}
                }
                Some(Ok(Message::Close(_)))|Some(Err(_))|None=>break,
                _=>{}
            }
        }
    }
    if let Some(reply) = pending {
        let _ = reply.send(Err(UNKNOWN.into()));
    }
}

async fn send_call<S>(
    call: Call,
    sequence: &mut i64,
    pending: &mut Option<Reply>,
    socket: &mut S,
    mut deadline: std::pin::Pin<&mut tokio::time::Sleep>,
) -> bool
where
    S: futures_util::Sink<Message> + Unpin,
{
    if call.reply.is_closed()
        || call
            .dispatch
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
    {
        return true;
    }
    *sequence += 1;
    let message = json!({"Identifier":*sequence,"Message":call.command,"Name":"WebRcon"});
    *pending = Some(call.reply);
    if !matches!(
        timeout(
            Duration::from_secs(3),
            socket.send(Message::Text(message.to_string().into()))
        )
        .await,
        Ok(Ok(()))
    ) {
        return false;
    }
    deadline
        .as_mut()
        .reset(tokio::time::Instant::now() + Duration::from_secs(5));
    true
}
