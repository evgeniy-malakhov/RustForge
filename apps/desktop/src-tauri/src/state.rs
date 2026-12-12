use rustforge_core::{error, Profile, Result};
use rustforge_metrics::Sampler;
use rustforge_process::Runtime;
use rustforge_rcon::Connections;
use rustforge_storage::Workspace;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Mutex,
};
use tauri::{AppHandle, Emitter, Manager};

pub struct App {
    pub data_dir: PathBuf,
    pub workspace: Workspace,
    pub runtime: Mutex<Runtime>,
    pub metrics: Mutex<Sampler>,
    pub steam: tokio::sync::Mutex<()>,
    pub http: reqwest::Client,
    pub rcon: Connections,
    pub recovery: Mutex<HashMap<String, (u64, u8)>>,
    pub activity: Mutex<crate::activity::Activity>,
    pub map: tokio::sync::Mutex<Option<(String, Vec<u8>)>>,
    pub players: Mutex<rusqlite::Connection>,
    pub players_pending: Mutex<HashSet<String>>,
}

impl App {
    pub fn open(data_dir: PathBuf) -> Result<Self> {
        Ok(Self {
            workspace: Workspace::open(&data_dir)?,
            players: Mutex::new(crate::players::open(&data_dir.join("players.sqlite"))?),
            players_pending: Mutex::default(),
            data_dir,
            runtime: Mutex::default(),
            metrics: Mutex::default(),
            steam: tokio::sync::Mutex::new(()),
            http: rustforge_api::panel_client()?,
            rcon: Connections::default(),
            recovery: Mutex::default(),
            activity: Mutex::default(),
            map: tokio::sync::Mutex::new(None),
        })
    }
}

pub fn logger(handle: &AppHandle, id: &str) -> impl Fn(&str, &str) + Send + Sync + 'static {
    let handle = handle.clone();
    let id = id.to_owned();
    move |source, text| {
        let app = handle.state::<App>();
        let player_event = matches!(
            source,
            "Generic" | "Warning" | "server" | "Connection" | "Disconnect"
        ) && player_connection(text);
        if source.eq_ignore_ascii_case("chat") {
            if let Ok(mut activity) = app.activity.lock() {
                activity.chat(&app.data_dir, &id, text);
            }
        }
        if let Ok(mut runtime) = app.runtime.lock() {
            runtime.log(&id, if player_event { "player" } else { source }, text);
        };
        if player_event {
            let _ = handle.emit("players-changed", &id);
        }
    }
}

fn player_connection(text: &str) -> bool {
    let line = text.to_ascii_lowercase();
    (line.trim_end().ends_with(" joined")
        || [
            " joined [",
            " joined the game",
            " has joined",
            " has connected",
            " joined (",
            " disconnecting:",
            " disconnected",
            " has left",
            " left the game",
        ]
        .iter()
        .any(|signal| line.contains(signal)))
        && !line.contains("steamserver")
}

pub async fn rcon(handle: &AppHandle, profile: &Profile, command: String) -> Result<String> {
    handle
        .state::<App>()
        .rcon
        .send(
            profile,
            || {
                rustforge_storage::secret(&profile.id, "access")?
                    .ok_or_else(|| error("Set the WebRCON password in the instance settings."))
            },
            command,
            logger(handle, &profile.id),
        )
        .await
}
