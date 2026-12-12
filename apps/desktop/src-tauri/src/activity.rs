use crate::state::{rcon, App};
use rustforge_core::{error, now, Profile, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ChatLine {
    time: u64,
    sequence: u64,
    channel: String,
    author: String,
    message: String,
}

#[derive(Default)]
struct Chat {
    rows: VecDeque<ChatLine>,
    dirty: bool,
    touched: u64,
}

#[derive(Clone, Serialize)]
pub(crate) struct Point {
    time: u64,
    kind: &'static str,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    steam: Option<String>,
    x: f32,
    z: f32,
}

#[derive(Default)]
struct Track {
    history: VecDeque<Point>,
    live: Vec<Point>,
    cursor: usize,
    touched: u64,
    sampled: u64,
    error: Option<String>,
}

#[derive(Default)]
pub struct Activity {
    chats: HashMap<String, Chat>,
    tracks: HashMap<String, Track>,
    busy: HashSet<String>,
}

fn chat_path(root: &Path, id: &str) -> Option<PathBuf> {
    uuid::Uuid::parse_str(id)
        .ok()
        .map(|id| root.join("chat").join(format!("{id}.json")))
}

impl Activity {
    fn chat_buffer(&mut self, root: &Path, id: &str) -> &mut Chat {
        self.chats.entry(id.into()).or_insert_with(|| {
            let rows = chat_path(root, id)
                .and_then(|file| fs::read(file).ok())
                .and_then(|bytes| serde_json::from_slice::<VecDeque<ChatLine>>(&bytes).ok())
                .unwrap_or_default();
            Chat {
                rows: rows
                    .into_iter()
                    .rev()
                    .take(2000)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect(),
                dirty: false,
                touched: 0,
            }
        })
    }

    pub fn chat(&mut self, root: &Path, id: &str, text: &str) {
        let data = serde_json::from_str::<Value>(text).unwrap_or(Value::Null);
        let content = data["Message"]
            .as_str()
            .or_else(|| data["message"].as_str())
            .unwrap_or(text);
        let author = data["Username"]
            .as_str()
            .or_else(|| data["UserName"].as_str())
            .unwrap_or("");
        let channel = data["Channel"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| {
                data["Channel"].as_i64().map(|n| {
                    match n {
                        0 => "Global",
                        1 => "Team",
                        2 => "Server",
                        3 => "Local",
                        4 => "Clan",
                        _ => "Other",
                    }
                    .into()
                })
            })
            .unwrap_or_default();
        let chat = self.chat_buffer(root, id);
        let sequence = chat.rows.back().map_or(1, |row| row.sequence + 1);
        if chat.rows.len() >= 2000 {
            chat.rows.pop_front();
        }
        chat.rows.push_back(ChatLine {
            time: now(),
            sequence,
            channel: channel.chars().take(40).collect(),
            author: author.chars().take(80).collect(),
            message: content.chars().take(2000).collect(),
        });
        chat.dirty = true;
    }
}

pub fn forget_world(app: &App, id: &str) {
    if let Ok(mut activity) = app.activity.lock() {
        activity.tracks.remove(id);
    }
}

pub fn flush(app: &App) {
    let Ok(mut activity) = app.activity.lock() else {
        return;
    };
    let target = app.data_dir.join("chat");
    if !activity.chats.values().any(|chat| chat.dirty) || fs::create_dir_all(target).is_err() {
        return;
    }
    for (id, chat) in &mut activity.chats {
        if let (true, Some(path)) = (chat.dirty, chat_path(&app.data_dir, id)) {
            if let Ok(data) = serde_json::to_vec(&chat.rows) {
                if rustforge_storage::atomic_write(&path, &data).is_ok() {
                    chat.dirty = false;
                }
            }
        }
    }
}

#[tauri::command]
pub(crate) fn chat_lines(app: State<'_, App>, id: String, after: u64) -> Result<Vec<ChatLine>> {
    app.workspace.profile(&id)?;
    let mut activity = app.activity.lock().map_err(error)?;
    let chat = activity.chat_buffer(&app.data_dir, &id);
    chat.touched = now();
    let rows = &chat.rows;
    let first = if after == 0 {
        rows.len().saturating_sub(500)
    } else {
        0
    };
    Ok(rows
        .iter()
        .skip(first)
        .filter(|row| row.sequence > after)
        .take(500)
        .cloned()
        .collect())
}

#[derive(Serialize)]
pub(crate) struct WorldActivity {
    pub sampled: u64,
    pub live: Vec<Point>,
    pub history: Vec<Point>,
    pub error: Option<String>,
}

#[tauri::command]
pub(crate) fn world_activity(
    app: State<'_, App>,
    id: String,
    after: Option<u64>,
) -> Result<WorldActivity> {
    let profile = app.workspace.profile(&id)?;
    let running = profile.mode != "local" || app.runtime.lock().map_err(error)?.pid(&id)?.is_some();
    let mut activity = app.activity.lock().map_err(error)?;
    let track = activity.tracks.entry(id).or_default();
    let at = now();
    track.touched = at;
    let fresh = running && track.sampled > at.saturating_sub(70);
    let cutoff = after.unwrap_or_default().max(at.saturating_sub(3600));
    Ok(WorldActivity {
        sampled: track.sampled,
        live: if fresh {
            track.live.clone()
        } else {
            Vec::new()
        },
        history: track
            .history
            .iter()
            .filter(|point| point.time > cutoff)
            .cloned()
            .collect(),
        error: track.error.clone(),
    })
}

fn position(text: &str) -> Option<(f32, f32)> {
    let (_, text) = text.split_once('(')?;
    let (value, _) = text.split_once(')')?;
    let mut xyz = value.split(',').map(|item| item.trim().parse::<f32>().ok());
    let (x, _, z) = (xyz.next()??, xyz.next()??, xyz.next()??);
    (x.is_finite() && z.is_finite()).then_some((x, z))
}

async fn positions(
    handle: &AppHandle,
    profile: &Profile,
    cursor: usize,
    at: u64,
) -> Result<(usize, Vec<Point>)> {
    let data = rcon(handle, profile, "playerlist".into()).await?;
    let players: Vec<Value> = serde_json::from_str(&data).map_err(error)?;
    let mut points = Vec::new();
    for player in players
        .iter()
        .cycle()
        .skip(cursor % players.len().max(1))
        .take(players.len().min(20))
    {
        let id = crate::players::player_id(player);
        if !crate::players::valid_steam_id(&id) {
            continue;
        }
        if let Ok(response) = rcon(handle, profile, format!("printpos {id}")).await {
            if let Some((x, z)) = position(&response) {
                let name = player["DisplayName"]
                    .as_str()
                    .unwrap_or(&id)
                    .chars()
                    .take(64)
                    .collect();
                points.push(Point {
                    time: at,
                    kind: "player",
                    name,
                    steam: Some(id),
                    x,
                    z,
                });
            }
        }
    }
    for (query, kind) in [
        ("cargoship", "cargo"),
        ("cargo_plane", "cargo"),
        ("patrolhelicopter", "helicopter"),
        ("bradleyapc", "bradley"),
    ] {
        let Ok(response) = rcon(handle, profile, format!("entity.find_entity {query}")).await
        else {
            continue;
        };
        for line in response.lines().take(400) {
            let Some((columns, _)) = line.split_once('(') else {
                continue;
            };
            let Some(prefab) = columns.split_whitespace().last() else {
                continue;
            };
            let name = prefab
                .rsplit('/')
                .next()
                .unwrap_or(prefab)
                .trim_end_matches(".prefab");
            if !name.starts_with(query) || name.contains("gib") || name.contains("spawner") {
                continue;
            }
            if let Some((x, z)) = position(line) {
                points.push(Point {
                    time: at,
                    kind,
                    name: name.into(),
                    steam: None,
                    x,
                    z,
                });
            }
        }
    }
    Ok((cursor.wrapping_add(20), points))
}

async fn capture(handle: AppHandle, profile: Profile, at: u64, cursor: Option<usize>) {
    let app = handle.state::<App>();
    let snapshot = rcon(&handle, &profile, "serverinfo".into()).await;
    let sample = if let Some(cursor) = cursor {
        match snapshot {
            Ok(info)
                if serde_json::from_str::<Value>(&info)
                    .ok()
                    .is_some_and(|info| info["Framerate"].as_f64().is_none_or(|n| n > 0.0)) =>
            {
                Some(positions(&handle, &profile, cursor, at).await)
            }
            Err(error) => Some(Err(error)),
            _ => None,
        }
    } else {
        None
    };
    if let Ok(mut activity) = app.activity.lock() {
        activity.busy.remove(&profile.id);
        if let (Some(track), Some(sample)) = (activity.tracks.get_mut(&profile.id), sample) {
            match sample {
                Ok((cursor, points)) => {
                    track.error = None;
                    track.cursor = cursor;
                    track.sampled = at;
                    track.history.retain(|p| p.time > at.saturating_sub(3600));
                    track.history.extend(points.iter().cloned());
                    if track.history.len() > 6000 {
                        track.history.drain(..track.history.len() - 6000);
                    }
                    track.live = points;
                }
                Err(error) => track.error = Some(error),
            }
        }
    };
}

pub async fn run(handle: AppHandle) {
    let mut interval = tokio::time::interval(Duration::from_secs(12));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        interval.tick().await;
        let app = handle.state::<App>();
        let at = now();
        let Ok(workspace) = app.workspace.snapshot() else {
            continue;
        };
        for profile in workspace.profiles.into_iter().filter(|p| p.mode != "panel") {
            let local = profile.mode == "local";
            if local
                && app
                    .runtime
                    .lock()
                    .ok()
                    .and_then(|mut runtime| runtime.pid(&profile.id).ok().flatten())
                    .is_none()
            {
                continue;
            }
            let sample = {
                let Ok(mut activity) = app.activity.lock() else {
                    continue;
                };
                let chat_open = activity
                    .chats
                    .get(&profile.id)
                    .is_some_and(|chat| chat.touched > at.saturating_sub(50));
                let track = activity.tracks.entry(profile.id.clone()).or_default();
                let observed = track.touched > at.saturating_sub(50);
                if !observed && !chat_open && !profile.collect_activity {
                    continue;
                }
                let cursor = ((observed || profile.collect_activity)
                    && at.saturating_sub(track.sampled) >= 22)
                    .then_some(track.cursor);
                if !activity.busy.insert(profile.id.clone()) {
                    continue;
                }
                cursor
            };
            tauri::async_runtime::spawn(capture(handle.clone(), profile, at, sample));
        }
        let handle = handle.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || flush(&handle.state::<App>())).await;
    }
}
