use futures_util::{SinkExt, StreamExt};
use rustforge_core::{error, origin, Profile, Result};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tokio::{
    sync::{mpsc, oneshot},
    time::timeout,
};
use tokio_tungstenite::{
    connect_async_with_config,
    tungstenite::{protocol::WebSocketConfig, Message},
};

type Reply = oneshot::Sender<Result<String>>;
type Call = (String, Reply);

#[derive(Default)]
pub struct Connections(Mutex<HashMap<String, mpsc::Sender<Call>>>);

impl Connections {
    pub async fn send(
        &self,
        profile: &Profile,
        password: impl FnOnce() -> Result<String>,
        command: String,
        log: impl Fn(&str, &str) + Send + 'static,
    ) -> Result<String> {
        if command.is_empty() || command.len() > 8192 || command.contains(['\n', '\r', '\0']) {
            return Err("Enter a single console command of at most 8 KiB.".into());
        }
        let sender = {
            let mut entries = self.0.lock().map_err(error)?;
            let entry = entries.entry(profile.id.clone());
            match entry {
                std::collections::hash_map::Entry::Occupied(entry) if !entry.get().is_closed() => {
                    entry.get().clone()
                }
                entry => {
                    let mut endpoint = origin(&profile.rcon_endpoint, &["ws", "wss"])?;
                    let password = password()?;
                    endpoint
                        .path_segments_mut()
                        .map_err(|_| "Invalid WebRCON URL.")?
                        .clear()
                        .push(&password);
                    let (sender, receiver) = mpsc::channel(24);
                    match entry {
                        std::collections::hash_map::Entry::Occupied(mut entry) => {
                            entry.insert(sender.clone());
                        }
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            entry.insert(sender.clone());
                        }
                    }
                    tokio::spawn(run_socket(endpoint, receiver, log));
                    sender
                }
            }
        };
        let (reply, response) = oneshot::channel();
        sender
            .try_send((command, reply))
            .map_err(|_| "WebRCON is busy or disconnected. Retry the request.")?;
        timeout(Duration::from_secs(9), response)
            .await
            .map_err(|_| "WebRCON response timed out.")?
            .map_err(|_| {
                "Could not connect to WebRCON. Check the address, password and server state."
            })?
    }

    pub fn invalidate(&self, id: &str) {
        if let Ok(mut entries) = self.0.lock() {
            entries.remove(id);
        }
    }
}

async fn run_socket(endpoint: url::Url, mut calls: mpsc::Receiver<Call>, log: impl Fn(&str, &str)) {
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
    let mut deadline = Box::pin(tokio::time::sleep(Duration::from_secs(20)));
    loop {
        tokio::select! {
            _ = &mut deadline => break,
            call = calls.recv(), if pending.is_none() => {
                let Some((command, reply)) = call else { break };
                if reply.is_closed() { continue; }
                sequence += 1;
                let message = json!({"Identifier": sequence, "Message": command, "Name": "WebRcon"});
                if !matches!(timeout(Duration::from_secs(3), socket.send(Message::Text(message.to_string().into()))).await, Ok(Ok(()))) {
                    break;
                }
                pending = Some(reply);
                deadline.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(5));
            }
            message = socket.next() => {
                match message {
                    Some(Ok(Message::Text(text))) => {
                        let Ok(packet) = serde_json::from_str::<Value>(&text) else { continue };
                        let Some(message) = packet["Message"].as_str() else { continue };
                        if packet["Identifier"].as_i64() == Some(sequence) {
                            if let Some(reply) = pending.take() {
                                let result = if matches!(packet["Type"].as_str(), Some("Error" | "Exception")) {
                                    Err(message.to_owned())
                                } else { Ok(message.to_owned()) };
                                let _ = reply.send(result);
                                deadline.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(20));
                            }
                        } else {
                            let category = packet["Type"].as_str().unwrap_or("rcon");
                            log(category, message);
                        }
                    }
                    Some(Ok(Message::Ping(_))) => {
                        if !matches!(timeout(Duration::from_secs(2), socket.flush()).await, Ok(Ok(()))) { break; }
                    }
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => {}
                }
            }
        }
    }
}
