pub(crate) mod analytics;
pub(crate) mod moderation;
mod store;

use crate::{
    server,
    state::{logger, App},
};
use rustforge_core::{error, now, Profile, Result};
use rustforge_storage::{atomic_write, credential, files, secret};
use serde::Serialize;
use serde_json::{json, Value};
use std::{fs, net::IpAddr, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};

pub(crate) use store::{open, player_id, steam as valid_steam_id, CHAT_TTL};

const SCRIPT: &[u8] = include_bytes!("RustForgePlayers.cs");

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Telemetry {
    installed: bool,
    running: bool,
    steam_configured: bool,
    ip_configured: bool,
    gap_detected: Option<i64>,
}

fn script_path(profile: &Profile) -> Result<&'static str> {
    match (profile.mode.as_str(), profile.framework.as_str()) {
        ("local", "oxide") => Ok("oxide/plugins/RustForgePlayers.cs"),
        ("local", "carbon") => Ok("carbon/plugins/RustForgePlayers.cs"),
        _ => Err("Install Oxide or Carbon on this local instance first.".into()),
    }
}

pub(crate) fn install_script(profile: &Profile, replace: bool) -> Result<()> {
    let path = files::scoped(&profile.root, script_path(profile)?)?;
    if !replace && path.exists() {
        return Ok(());
    }
    fs::create_dir_all(path.parent().ok_or("Missing plugin directory.")?).map_err(error)?;
    if replace {
        crate::plugin_manager::save_previous(profile, "RustForgePlayers", &path)?;
    }
    atomic_write(&path, SCRIPT)
}

#[tauri::command]
pub(crate) fn player_telemetry_state(app: State<'_, App>, id: String) -> Result<Telemetry> {
    let profile = app.workspace.profile(&id)?;
    let installed = script_path(&profile)
        .ok()
        .and_then(|path| files::scoped(&profile.root, path).ok())
        .is_some_and(|path| path.is_file());
    let running = installed && app.runtime.lock().map_err(error)?.pid(&id)?.is_some();
    Ok(Telemetry {
        installed,
        running,
        steam_configured: secret(&id, "players-steam")?.is_some(),
        ip_configured: secret(&id, "players-ipinfo")?.is_some(),
        gap_detected: store::gap(&*app.players.lock().map_err(error)?, &id)?,
    })
}

#[tauri::command]
pub(crate) async fn enable_player_telemetry(handle: AppHandle, id: String) -> Result<String> {
    let app = handle.state::<App>();
    let profile = app.workspace.profile(&id)?;
    script_path(&profile)?;
    server::reserve_operation(&app, &profile, "Installing player telemetry", false, None)?;
    let outcome = async {
        if !rustforge_process::executable(&profile.root).is_file()
            || profile.root.join(".rustforge-maintenance").exists()
        {
            return Err("Finish installing the server and framework first.".into());
        }
        let from = app.runtime.lock().map_err(error)?.sequence;
        let instance = profile.clone();
        tauri::async_runtime::spawn_blocking(move || install_script(&instance, true))
            .await
            .map_err(error)??;
        let change =
            crate::plugin_manager::apply(&handle, &profile, "RustForgePlayers", from).await?;
        crate::plugin_manager::activation(&profile, "RustForgePlayers", change.state)?;
        logger(&handle, &id)(
            "plugin",
            &format!("RustForgePlayers · {} · {}", change.state, change.detail),
        );
        Ok(if change.detail.is_empty() {
            change.state.into()
        } else {
            format!("{} · {}", change.state, change.detail)
        })
    }
    .await;
    server::finished(&app, &id);
    outcome
}

#[tauri::command]
pub(crate) fn set_player_provider(
    app: State<'_, App>,
    id: String,
    provider: String,
    key: String,
) -> Result<()> {
    app.workspace.profile(&id)?;
    let kind = match provider.as_str() {
        "steam" => "players-steam",
        "ipinfo" => "players-ipinfo",
        _ => return Err("Unknown player data provider.".into()),
    };
    if key.len() > 256
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err("Enter a valid provider key.".into());
    }
    if key.is_empty() {
        rustforge_storage::forget_secret(&id, kind)
    } else {
        credential(&id, kind)?.set_password(&key).map_err(error)
    }
}

fn endpoint_ip(value: &str) -> Option<IpAddr> {
    value
        .parse()
        .ok()
        .or_else(|| {
            value
                .parse::<std::net::SocketAddr>()
                .ok()
                .map(|endpoint| endpoint.ip())
        })
        .filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

async fn provider(app: &App, url: &str, params: &[(&str, &str)]) -> Result<Value> {
    let response = app
        .http
        .get(url)
        .query(params)
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|error| error.without_url().to_string())?
        .error_for_status()
        .map_err(|error| error.without_url().to_string())?;
    serde_json::from_slice(&rustforge_api::limited(response, 256 * 1024).await?).map_err(error)
}

#[tauri::command]
pub(crate) async fn enrich_player(app: State<'_, App>, id: String, steam: String) -> Result<Value> {
    app.workspace.profile(&id)?;
    if !store::steam(&steam) {
        return Err("Enter a 17-digit Steam ID.".into());
    }
    let (address, mut result) = {
        let db = app.players.lock().map_err(error)?;
        db.query_row(
            "SELECT ip,enrichment FROM player WHERE instance=?1 AND steam=?2",
            rusqlite::params![id, steam],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    serde_json::from_str::<Value>(&row.get::<_, String>(1)?).unwrap_or(json!({})),
                ))
            },
        )
        .map_err(error)?
    };
    let steam_key = secret(&id, "players-steam")?;
    let ip_key = secret(&id, "players-ipinfo")?;
    if steam_key.is_none() && ip_key.is_none() {
        return Err("Configure a Steam or IPinfo key first.".into());
    }
    let mut warnings = Vec::new();
    if let Some(key) = steam_key {
        let user = [("key", key.as_str()), ("steamids", steam.as_str())];
        let game_request = json!({"steamid":steam,"appids_filter":[252490]}).to_string();
        let games = [("key", key.as_str()), ("input_json", game_request.as_str())];
        let (bans, profile, library) = tokio::join!(
            provider(
                &app,
                "https://api.steampowered.com/ISteamUser/GetPlayerBans/v1/",
                &user
            ),
            provider(
                &app,
                "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/",
                &user
            ),
            provider(
                &app,
                "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/",
                &games
            )
        );
        match bans {
            Ok(value) => {
                if let Some(ban) = value["players"].get(0) {
                    result["vac"] = ban["VACBanned"].clone();
                    result["gameBans"] = ban["NumberOfGameBans"].clone();
                    result["communityBan"] = ban["CommunityBanned"].clone();
                }
            }
            Err(err) => warnings.push(err),
        }
        if let Ok(value) = profile {
            result["steamCountry"] = value["response"]["players"][0]["loccountrycode"].clone();
        }
        if let Ok(value) = library {
            result["rustMinutes"] = value["response"]["games"]
                .as_array()
                .and_then(|games| games.iter().find(|game| game["appid"] == 252490))
                .map(|game| game["playtime_forever"].clone())
                .unwrap_or_default();
        }
    }
    if let (Some(key), Some(ip)) = (ip_key, endpoint_ip(&address)) {
        match provider(
            &app,
            &format!("https://api.ipinfo.io/lookup/{ip}"),
            &[("token", key.as_str())],
        )
        .await
        {
            Ok(value) => {
                result["country"] = value["geo"]["country_code"]
                    .as_str()
                    .or(value["country_code"].as_str())
                    .or(value["country"].as_str())
                    .map_or(Value::Null, |s| json!(s));
                result["vpn"] = value["privacy"]["vpn"]
                    .as_bool()
                    .or(value["anonymous"]["is_vpn"].as_bool())
                    .or(value["is_vpn"].as_bool())
                    .map_or(Value::Null, |b| json!(b));
            }
            Err(err) => warnings.push(err),
        }
    }
    result["checkedAt"] = json!(now());
    app.players
        .lock()
        .map_err(error)?
        .execute(
            "UPDATE player SET enrichment=?3 WHERE instance=?1 AND steam=?2",
            rusqlite::params![id, steam, result.to_string()],
        )
        .map_err(error)?;
    Ok(json!({"result":result,"warnings":warnings}))
}

#[tauri::command]
pub(crate) async fn player_directory(
    app: State<'_, App>,
    id: String,
    search: String,
    phase: String,
    offset: u32,
) -> Result<Value> {
    app.workspace.profile(&id)?;
    database(app, move |db| {
        store::player_rows(
            db,
            &id,
            &search.chars().take(120).collect::<String>(),
            &phase,
            offset,
        )
    })
    .await
}

#[tauri::command]
pub(crate) async fn player_detail(
    app: State<'_, App>,
    id: String,
    steam: String,
    filter: store::Filter,
) -> Result<Value> {
    app.workspace.profile(&id)?;
    if !store::steam(&steam) {
        return Err("Enter a 17-digit Steam ID.".into());
    }
    database(app, move |db| store::detail(db, &id, &steam, &filter)).await
}

#[tauri::command]
pub(crate) async fn open_player_profile(
    handle: AppHandle,
    id: String,
    steam: String,
) -> Result<()> {
    if !store::steam(&steam) {
        return Err("Enter a 17-digit Steam ID.".into());
    }
    let instance = uuid::Uuid::parse_str(&id).map_err(error)?;
    let profile = handle.state::<App>().workspace.profile(&id)?;
    if profile.mode == "panel" {
        return Err("Select a local or direct WebRCON instance.".into());
    }
    let label = format!("tool-player-{instance}-{steam}");
    if let Some(window) = handle.get_webview_window(&label) {
        window.unminimize().map_err(error)?;
        return window.set_focus().map_err(error);
    }
    tauri::WebviewWindowBuilder::new(
        &handle,
        label,
        tauri::WebviewUrl::App(
            format!("index.html?tool=player-profile&instance={instance}&steam={steam}").into(),
        ),
    )
    .title(format!("RustForge · {} · {steam}", profile.name))
    .inner_size(760.0, 760.0)
    .min_inner_size(480.0, 420.0)
    .build()
    .map_err(error)?;
    Ok(())
}

#[tauri::command]
pub(crate) async fn player_fights(
    app: State<'_, App>,
    id: String,
    filter: store::Filter,
) -> Result<Value> {
    app.workspace.profile(&id)?;
    database(app, move |db| store::fights(db, &id, &filter)).await
}

#[tauri::command]
pub(crate) async fn recent_game_events(app: State<'_, App>, id: String) -> Result<Vec<Value>> {
    app.workspace.profile(&id)?;
    database(app, move |db| {
        let mut stmt = db.prepare("SELECT id,data FROM event WHERE instance=?1 AND kind='fight' ORDER BY at DESC,id DESC LIMIT 16").map_err(error)?;
        let rows = stmt.query_map([id], |row| Ok((row.get::<_,i64>(0)?,row.get::<_,String>(1)?))).map_err(error)?;
        let mut feed = Vec::new();
        for row in rows {
            let (id, raw) = row.map_err(error)?;
            let mut item: Value = serde_json::from_str(&raw).map_err(error)?;
            if let Some(object) = item.as_object_mut() { object.remove("hits"); object.insert("id".into(),json!(id)); }
            feed.push(item);
        }
        Ok(feed)
    }).await
}

async fn database<T: Send + 'static>(
    app: State<'_, App>,
    task: impl FnOnce(&rusqlite::Connection) -> Result<T> + Send + 'static,
) -> Result<T> {
    let path = app.data_dir.join("players.sqlite");
    tauri::async_runtime::spawn_blocking(move || {
        let db =
            rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(error)?;
        db.busy_timeout(Duration::from_secs(5)).map_err(error)?;
        task(&db)
    })
    .await
    .map_err(error)?
}

pub(crate) fn wipe(app: &App, id: &str) {
    if let Ok(db) = app.players.lock() {
        let _ = store::event(&db, id, &json!({"kind":"wipe"}));
    }
}

pub(crate) fn stopped(app: &App, id: &str) {
    if let Ok(mut db) = app.players.lock() {
        let _ = store::stale(&mut db, id, now() as i64);
    }
}

pub(crate) fn remember(app: &App, id: &str, players: &[Value]) -> Result<()> {
    let mut db = app.players.lock().map_err(error)?;
    store::sync_online(&mut db, id, players)
}

pub(crate) async fn run(handle: AppHandle) {
    let mut timer = tokio::time::interval(Duration::from_secs(2));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut tick = 0u32;
    loop {
        timer.tick().await;
        let roster_due = tick.is_multiple_of(4);
        let bans_due = tick.is_multiple_of(16);
        if tick != 0 && tick.is_multiple_of(1800) {
            let handle = handle.clone();
            tauri::async_runtime::spawn_blocking(move || {
                if let Ok(db) = handle.state::<App>().players.lock() {
                    let _ = store::prune(&db);
                }
            });
        }
        tick = tick.wrapping_add(1);
        let app = handle.state::<App>();
        let Ok(workspace) = app.workspace.snapshot() else {
            continue;
        };
        for profile in workspace.profiles.into_iter().filter(|p| p.mode != "panel") {
            if profile.mode == "local"
                && !app
                    .runtime
                    .lock()
                    .ok()
                    .and_then(|mut r| r.pid(&profile.id).ok().flatten())
                    .is_some()
            {
                continue;
            }
            if profile.mode == "rcon" && !profile.collect_activity {
                continue;
            }
            let Ok(mut pending) = app.players_pending.lock() else {
                continue;
            };
            if !pending.insert(profile.id.clone()) {
                continue;
            }
            let handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                collect(&handle, &profile, roster_due, bans_due).await;
                if let Ok(mut pending) = handle.state::<App>().players_pending.lock() {
                    pending.remove(&profile.id);
                }
            });
        }
    }
}

async fn collect(handle: &AppHandle, profile: &Profile, roster_due: bool, bans_due: bool) {
    let app = handle.state::<App>();
    collect_events(handle, profile).await;
    if roster_due {
        if let Ok(value) = crate::state::snapshot(handle, profile, "playerlist").await {
            if let Some(list) = value.as_array() {
                let _ = remember(&app, &profile.id, list);
            }
        }
    }
    if !bans_due {
        return;
    }
    let Ok(reply) = crate::state::telemetry(handle, profile, "bans".into()).await else {
        return;
    };
    let Ok(rows) = serde_json::from_str::<Vec<Value>>(&reply) else {
        return;
    };
    if !rows.is_empty() && !rows.iter().any(|row| store::steam(&store::player_id(row))) {
        return;
    }
    if let Ok(mut db) = app.players.lock() {
        let _ = store::native_bans(&mut db, &profile.id, &rows);
    };
}

async fn collect_events(handle: &AppHandle, profile: &Profile) {
    let app = handle.state::<App>();
    if profile.mode == "local"
        && !script_path(profile).is_ok_and(|path| profile.root.join(path).is_file())
    {
        return;
    }
    let last = app
        .players
        .lock()
        .ok()
        .and_then(|db| store::cursor(&db, &profile.id).ok())
        .unwrap_or_default();
    let Ok(reply) =
        crate::state::telemetry(handle, profile, format!("rustforge.players {last} meta")).await
    else {
        return;
    };
    let Ok(packet) = serde_json::from_str::<Value>(&reply) else {
        return;
    };
    let Some(rows) = packet.as_array().or_else(|| packet["events"].as_array()) else {
        return;
    };
    let dropped = packet["droppedThrough"].as_i64().unwrap_or_default();
    if rows.is_empty() && dropped <= last {
        return;
    }
    let stored = app
        .players
        .lock()
        .is_ok_and(|mut db| store::ingest(&mut db, &profile.id, rows, dropped).is_ok());
    if stored && dropped > last {
        logger(handle, &profile.id)("player", "Player telemetry history has a gap.");
    }
    if stored && rows.iter().any(|row| row["kind"] == "fight") {
        let _ = handle.emit("game-activity", &profile.id);
    }
}
