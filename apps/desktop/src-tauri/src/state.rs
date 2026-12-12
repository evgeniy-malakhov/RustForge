use rustforge_core::{error, Profile, Result};
use rustforge_metrics::Sampler;
use rustforge_process::Runtime;
use rustforge_rcon::Connections;
use rustforge_storage::Workspace;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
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
    pub map: crate::world::MapCache,
    pub players: Mutex<rusqlite::Connection>,
    pub players_pending: Mutex<HashSet<String>>,
    pub operations: crate::operations::Journal,
    pub archive_io: tokio::sync::Semaphore,
    snapshots: Mutex<HashMap<(String, &'static str), SnapshotSlot>>,
}

type SnapshotSlot = Arc<tokio::sync::Mutex<Option<(Instant, Result<serde_json::Value>)>>>;

impl App {
    pub fn invalidate_connection(&self, id: &str) {
        self.rcon.invalidate(id);
        if let Ok(mut snapshots) = self.snapshots.lock() {
            snapshots.retain(|(instance, _), _| instance != id);
        }
    }
    pub fn open(data_dir: PathBuf) -> Result<Self> {
        let workspace = Workspace::open(&data_dir)?;
        Ok(Self {
            operations: crate::operations::Journal::open(&data_dir.join("operations.sqlite"))?,
            archive_io: tokio::sync::Semaphore::new(2),
            workspace,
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
            map: Default::default(),
            snapshots: Mutex::default(),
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
            if let Ok(mut snapshots) = app.snapshots.lock() {
                snapshots.remove(&(id.clone(), "playerlist"));
            }
            let _ = handle.emit("players-changed", &id);
        }
    }
}

pub async fn telemetry(handle: &AppHandle, profile: &Profile, command: String) -> Result<String> {
    handle
        .state::<App>()
        .rcon
        .sample(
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

pub async fn snapshot(
    handle: &AppHandle,
    profile: &Profile,
    command: &'static str,
) -> Result<serde_json::Value> {
    let app = handle.state::<App>();
    let slot = app
        .snapshots
        .lock()
        .map_err(error)?
        .entry((profile.id.clone(), command))
        .or_default()
        .clone();
    let mut cached = slot.lock().await;
    if let Some((at, value)) = cached
        .as_ref()
        .filter(|(at, _)| at.elapsed() < Duration::from_secs(2))
    {
        let _ = at;
        return value.clone();
    }
    let value = telemetry(handle, profile, command.into())
        .await
        .and_then(|text| serde_json::from_str(&text).map_err(error));
    *cached = Some((Instant::now(), value.clone()));
    value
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
