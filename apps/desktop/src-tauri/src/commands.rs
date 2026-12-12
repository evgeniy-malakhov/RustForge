use crate::{
    server,
    state::{logger, rcon, App},
};
use rustforge_core::{error, now, origin, Profile, Result};
use rustforge_process::Log;
use rustforge_scheduler::Schedule;
use rustforge_storage::{credential, files, secret, Store};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
pub(crate) fn workspace(app: State<'_, App>) -> Result<Store> {
    app.workspace.snapshot()
}

#[tauri::command]
pub(crate) fn save_profile(
    app: State<'_, App>,
    mut profile: Profile,
    access: String,
    branch_secret: String,
) -> Result<Profile> {
    let mut runtime = app.runtime.lock().map_err(error)?;
    if runtime.operations.contains_key(&profile.id) || runtime.pid(&profile.id)?.is_some() {
        return Err(
            "Stop the instance and wait for any maintenance before editing its profile.".into(),
        );
    }
    let previous = if profile.id.is_empty() {
        profile.id = uuid::Uuid::new_v4().to_string();
        None
    } else {
        Some(app.workspace.profile(&profile.id)?)
    };
    if profile.mode == "local" && profile.root.as_os_str().is_empty() {
        profile.root = app.data_dir.join("servers").join(&profile.id);
    }
    profile.validate()?;
    if let Some(old) = previous.as_ref() {
        if profile.mode == "local"
            && old.mode == "local"
            && profile.map_url.is_empty()
            && old.map_url.is_empty()
            && (old.map_preset == "sparse") != (profile.map_preset == "sparse")
            && old.identity == profile.identity
            && old.world_size == profile.world_size
            && old.seed == profile.seed
            && old.root.canonicalize().ok() == profile.root.canonicalize().ok()
            && profile.root.is_dir()
        {
            let path = files::scoped(&profile.root, &format!("server/{}", profile.identity))?;
            let prefix = format!("proceduralmap.{}.{}.", profile.world_size, profile.seed);
            if path.is_dir()
                && std::fs::read_dir(path)
                    .map_err(error)?
                    .flatten()
                    .any(|entry| {
                        let name = entry.file_name();
                        let name = name.to_string_lossy();
                        name.starts_with(&prefix) && name.ends_with(".map")
                    })
            {
                return Err("Use a new seed or wipe the previous world before changing its generation preset.".into());
            }
        }
    }
    if profile.mode == "local"
        && !rustforge_plugins::supports(&profile.framework, &profile.branch)
        && previous.as_ref().is_none_or(|old| {
            old.mode != "local"
                || old.branch != profile.branch
                || old.framework != profile.framework
        })
    {
        return Err("Choose a framework that supports this Steam branch.".into());
    }
    if profile.mode == "panel" && !profile.panel_ca.trim().is_empty() {
        reqwest::Certificate::from_pem(profile.panel_ca.as_bytes()).map_err(error)?;
    }
    profile.branch_password_for = Some(if profile.mode != "local" || profile.branch == "public" {
        String::new()
    } else if !branch_secret.is_empty()
        || previous.as_ref().is_some_and(|old| {
            old.mode == "local"
                && old.branch == profile.branch
                && old
                    .branch_password_for
                    .as_deref()
                    .is_none_or(|branch| branch == profile.branch)
        })
    {
        profile.branch.clone()
    } else {
        String::new()
    });
    if profile.mode == "panel" && !access.is_empty() && !access.starts_with("rsm_") {
        return Err("Enter an RSM Web API key beginning with rsm_.".into());
    }
    if access.chars().any(char::is_control) || branch_secret.chars().any(char::is_control) {
        return Err("Credentials cannot contain control characters.".into());
    }
    if profile.mode == "local"
        && (access.starts_with(['+', '-']) || branch_secret.starts_with(['+', '-']))
    {
        return Err("Local launch credentials cannot begin with + or -.".into());
    }
    app.workspace.edit(|store| {
        if profile.mode == "local" {
            let root = profile.root.canonicalize().unwrap_or_else(|_| profile.root.clone());
            let port = origin(&profile.rcon_endpoint, &["ws", "wss"])?.port();
            for other in store.profiles.iter().filter(|other| other.mode == "local" && other.id != profile.id) {
                let other_root = other.root.canonicalize().unwrap_or_else(|_| other.root.clone());
                let other_port = origin(&other.rcon_endpoint, &["ws", "wss"])?.port();
                if root.starts_with(&other_root) || other_root.starts_with(&root)
                    || port == other_port || [other.game_port, other.query_port].iter().any(|p| [profile.game_port, profile.query_port].contains(p))
                {
                    return Err("Local profiles need separate folders and distinct game, query and WebRCON ports.".into());
                }
            }
        }
        if !access.is_empty() {
            credential(&profile.id, "access")?.set_password(&access).map_err(error)?;
        } else if profile.mode == "local" && secret(&profile.id, "access")?.is_none() {
            credential(&profile.id, "access")?.set_password(&uuid::Uuid::new_v4().simple().to_string()).map_err(error)?;
        }
        if !branch_secret.is_empty() && profile.branch_password_for.as_deref() == Some(profile.branch.as_str()) {
            credential(&profile.id, "branch")?.set_password(&branch_secret).map_err(error)?;
        }
        if !profile.recover_after_crash || profile.mode != "local" { store.running_intent.remove(&profile.id); }
        if let Some(previous) = store.profiles.iter_mut().find(|previous| previous.id == profile.id) {
            *previous = profile.clone();
        } else {
            store.profiles.push(profile.clone());
        }
        Ok(())
    })?;
    if previous.as_ref().is_some_and(|old| {
        old.mode != profile.mode
            || old.root != profile.root
            || old.identity != profile.identity
            || old.seed != profile.seed
            || old.world_size != profile.world_size
            || old.map_url != profile.map_url
            || old.map_preset != profile.map_preset
            || old.rcon_endpoint != profile.rcon_endpoint
    }) {
        crate::activity::forget_world(&app, &profile.id);
    }
    app.invalidate_connection(&profile.id);
    Ok(profile)
}

#[tauri::command]
pub(crate) fn remove_profile(app: State<'_, App>, id: String) -> Result<()> {
    let mut runtime = app.runtime.lock().map_err(error)?;
    if runtime.pid(&id)?.is_some() || runtime.operations.contains_key(&id) {
        return Err("Stop the instance before removing it.".into());
    }
    app.workspace.edit(|store| {
        store.profiles.retain(|profile| profile.id != id);
        store.notes.remove(&id);
        store.running_intent.remove(&id);
        for job in store.jobs.iter().filter(|job| job.profile_id == id) {
            app.operations.cancel_schedule(&job.id)?;
        }
        store.jobs.retain(|job| job.profile_id != id);
        Ok(())
    })?;
    runtime.logs.remove(&id);
    crate::activity::forget_world(&app, &id);
    app.invalidate_connection(&id);
    for kind in ["access", "branch", "players-steam", "players-ipinfo"] {
        if let Ok(entry) = credential(&id, kind) {
            let _ = entry.delete_credential();
        }
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Status {
    state: String,
    installed: bool,
    cpu: Option<f32>,
    memory: Option<u64>,
    disk_free: Option<u64>,
    uptime: Option<u64>,
    info: Value,
    connection_error: Option<String>,
    maintenance_pending: bool,
}

#[tauri::command]
pub(crate) async fn server_status(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
) -> Result<Status> {
    let profile = app.workspace.profile(&id)?;
    let (pid, operation, startup) = {
        let mut runtime = app.runtime.lock().map_err(error)?;
        let pid = runtime.pid(&id)?;
        let operation = runtime.operations.get(&id).map(|operation| operation.label);
        let startup = runtime.startup.get(&id).cloned();
        (pid, operation, startup)
    };
    let (cpu, memory, uptime) = if let Some(pid) = pid {
        app.metrics.lock().map_err(error)?.process(pid)
    } else {
        (None, None, None)
    };
    let disk_free = (profile.mode == "local")
        .then(|| rustforge_metrics::available_disk(&profile.root))
        .flatten();
    let mut status = Status {
        state: operation
            .unwrap_or(if pid.is_some() {
                "Starting"
            } else if profile.mode == "local" {
                "Stopped"
            } else {
                "Disconnected"
            })
            .into(),
        installed: profile.mode == "local"
            && rustforge_process::executable(&profile.root).is_file(),
        cpu,
        memory,
        disk_free,
        uptime,
        info: Value::Null,
        connection_error: None,
        maintenance_pending: profile.mode == "local"
            && operation.is_none()
            && profile.root.join(".rustforge-operation.json").is_file(),
    };
    if profile.mode != "panel" && (pid.is_some() || profile.mode == "rcon") {
        match crate::state::snapshot(&handle, &profile, "serverinfo").await {
            Ok(info) if info.is_object() => {
                let ticking = profile.mode != "local"
                    || (startup
                        .as_ref()
                        .is_some_and(|ready| ready.load(std::sync::atomic::Ordering::Relaxed))
                        && info["Framerate"].as_f64().is_some_and(|fps| fps > 0.0));
                status.info = info;
                if operation.is_none() && ticking {
                    status.state = "Online".into();
                }
            }
            Ok(_) => {
                status.connection_error =
                    Some("WebRCON returned invalid server information.".into())
            }
            Err(err) => status.connection_error = Some(err),
        }
    }
    Ok(status)
}

#[tauri::command]
pub(crate) fn console_logs(app: State<'_, App>, id: String, after: u64) -> Result<Vec<Log>> {
    Ok(app
        .runtime
        .lock()
        .map_err(error)?
        .logs
        .get(&id)
        .into_iter()
        .flatten()
        .filter(|log| log.sequence > after)
        .cloned()
        .collect())
}

#[tauri::command]
pub(crate) async fn server_output(app: State<'_, App>, id: String) -> Result<tauri::ipc::Response> {
    app.workspace.profile(&id)?.local()?;
    let path = server::server_log_path(&app, &id)?;
    let output =
        tauri::async_runtime::spawn_blocking(move || rustforge_process::Journal::read(&path))
            .await
            .map_err(error)?
            .map_err(error)?;
    if output.is_empty() {
        return Err("No server output has been recorded yet.".into());
    }
    Ok(tauri::ipc::Response::new(output))
}

#[tauri::command]
pub(crate) async fn console_command(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
    command: String,
) -> Result<String> {
    let profile = app.workspace.profile(&id)?;
    if profile.mode == "panel" {
        return Err("Use the RSM Web console endpoints for this instance.".into());
    }
    let result = rcon(&handle, &profile, command.clone()).await;
    // Avoid storing arbitrary command arguments or echoed secrets in the workspace.
    logger(&handle, &id)(
        "command",
        &format!(
            "{} · {}",
            command.split_whitespace().next().unwrap_or(""),
            if result.is_ok() {
                "completed"
            } else {
                "failed"
            }
        ),
    );
    result
}

#[tauri::command]
pub(crate) async fn player_list(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
) -> Result<Value> {
    let profile = app.workspace.profile(&id)?;
    if profile.mode == "panel" {
        return Err("Use the RSM Web player endpoints for this instance.".into());
    }
    let mut value = crate::state::snapshot(&handle, &profile, "playerlist").await?;
    let players = value
        .as_array_mut()
        .ok_or("WebRCON returned an unexpected player list.")?;
    for player in players.iter_mut() {
        for key in ["SteamID", "SteamId", "steamId", "UserID"] {
            if let Some(number) = player[key].as_u64() {
                player[key] = Value::String(number.to_string());
            }
        }
    }
    crate::players::remember(&app, &id, players)?;
    Ok(value)
}

#[tauri::command]
pub(crate) async fn server_action(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
    action: String,
    countdown: u64,
) -> Result<String> {
    let profile = app.workspace.profile(&id)?;
    let work = server::maintenance(&handle, &profile, &action, countdown);
    let result = if action == "cancel" {
        work.await
    } else {
        crate::operations::manual(&handle, &profile, &action, work).await
    };
    let message = match &result {
        Ok(message) | Err(message) => message,
    };
    logger(&handle, &id)(if result.is_ok() { "forge" } else { "error" }, message);
    result
}

#[tauri::command]
pub(crate) async fn list_files(
    app: State<'_, App>,
    id: String,
    path: String,
) -> Result<Vec<files::Entry>> {
    let profile = app.workspace.profile(&id)?;
    tauri::async_runtime::spawn_blocking(move || files::list(&profile, &path))
        .await
        .map_err(error)?
}

#[tauri::command]
pub(crate) async fn read_file(app: State<'_, App>, id: String, path: String) -> Result<String> {
    let profile = app.workspace.profile(&id)?;
    tauri::async_runtime::spawn_blocking(move || files::read(&profile, &path))
        .await
        .map_err(error)?
}

#[tauri::command]
pub(crate) async fn download_file(
    app: State<'_, App>,
    id: String,
    path: String,
) -> Result<tauri::ipc::Response> {
    let profile = app.workspace.profile(&id)?;
    profile.local()?;
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        use std::io::Read;
        let file = std::fs::File::open(files::scoped(&profile.root, &path)?).map_err(error)?;
        let limit = 32 * 1024 * 1024;
        let mut bytes = Vec::new();
        file.take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(error)?;
        if bytes.len() as u64 > limit {
            return Err("Download exceeds 32 MiB.".into());
        }
        Ok::<_, String>(bytes)
    })
    .await
    .map_err(error)??;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub(crate) async fn write_file(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
    path: String,
    previous: Option<String>,
    content: String,
) -> Result<()> {
    let profile = app.workspace.profile(&id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        let runtime = app.runtime.lock().map_err(error)?;
        if runtime.operations.contains_key(&profile.id) {
            return Err("Wait for server maintenance to finish.".into());
        }
        files::write(&profile, &path, previous, &content)
    })
    .await
    .map_err(error)?
}

#[tauri::command]
pub(crate) async fn manage_file(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
    action: String,
    path: String,
    target: String,
    bytes: Vec<u8>,
) -> Result<()> {
    let profile = app.workspace.profile(&id)?;
    server::reserve(&app, &profile, "Managing files", true, None)?;
    let instance = profile.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        files::file_action(&instance, &action, &path, &target, &bytes)
    })
    .await;
    server::finished(&handle.state::<App>(), &id);
    result.map_err(error)?
}

#[tauri::command]
pub(crate) async fn panel_request(
    app: State<'_, App>,
    id: String,
    method: String,
    route: String,
    body: Option<Value>,
    upload: Option<rustforge_api::Upload>,
) -> Result<rustforge_api::PanelResponse> {
    let profile = app.workspace.profile(&id)?;
    let key = secret(&id, "access")?.ok_or("Set an RSM Web API key in instance settings.")?;
    rustforge_api::panel(&app.http, &profile, &key, &method, &route, body, upload).await
}

#[tauri::command]
pub(crate) fn save_note(app: State<'_, App>, id: String, content: String) -> Result<()> {
    app.workspace.profile(&id)?;
    if content.len() > 512 * 1024 {
        return Err("Notes are limited to 512 KiB.".into());
    }
    app.workspace.edit(|store| {
        store.notes.insert(id, content);
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn add_schedule(
    app: State<'_, App>,
    id: String,
    title: String,
    command: String,
    minutes: u64,
    action: Option<String>,
    start_at: Option<u64>,
    countdown: Option<u64>,
) -> Result<()> {
    let profile = app.workspace.profile(&id)?;
    if profile.mode == "panel" {
        return Err("Use the RSM Web automation API on this instance.".into());
    }
    let action = action.unwrap_or_else(|| "command".into());
    let first = start_at.unwrap_or_else(|| now().saturating_add(minutes.saturating_mul(60)));
    if title.trim().is_empty()
        || title.len() > 200
        || minutes > 525_600
        || first <= now()
        || (action == "command"
            && (command.trim().is_empty()
                || command.len() > 8192
                || command.contains(['\r', '\n', '\0'])))
        || !matches!(
            action.as_str(),
            "command" | "restart" | "wipe" | "wipe-blueprints" | "backup" | "backup-full"
        )
        || (action != "command"
            && profile.mode != "local"
            && !(action == "restart" && !profile.ssh_host.is_empty()))
    {
        return Err(
            "Provide a valid name, action, and future run time or interval for this instance."
                .into(),
        );
    }
    app.workspace.edit(|store| {
        store.jobs.push(Schedule {
            id: uuid::Uuid::new_v4().to_string(),
            profile_id: id,
            title,
            command,
            minutes,
            next_at: first,
            last_result: String::new(),
            action,
            countdown: countdown.unwrap_or_default().min(120),
        });
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn remove_schedule(app: State<'_, App>, id: String) -> Result<()> {
    app.workspace.edit(|store| {
        app.operations.cancel_schedule(&id)?;
        store.jobs.retain(|job| job.id != id);
        Ok(())
    })
}

#[tauri::command]
pub(crate) async fn open_console(handle: AppHandle, app: State<'_, App>, id: String) -> Result<()> {
    let profile = app.workspace.profile(&id)?;
    let label = format!("console-{}", profile.id);
    if let Some(window) = handle.get_webview_window(&label) {
        return window.set_focus().map_err(error);
    }
    WebviewWindowBuilder::new(
        &handle,
        label,
        WebviewUrl::App(format!("index.html?console={}", profile.id).into()),
    )
    .title(format!("RustForge · {} Console", profile.name))
    .inner_size(900.0, 630.0)
    .min_inner_size(680.0, 460.0)
    .build()
    .map_err(error)?;
    Ok(())
}

#[tauri::command]
pub(crate) async fn open_server_window(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
    tool: String,
) -> Result<()> {
    let profile = app.workspace.profile(&id)?;
    let heading = match tool.as_str() {
        "map" => "World map",
        "chat" => "Chat log",
        "maintenance" => "Maintenance",
        _ => return Err("Unknown server window.".into()),
    };
    let label = format!("tool-{tool}-{id}");
    if let Some(window) = handle.get_webview_window(&label) {
        return window.set_focus().map_err(error);
    }
    WebviewWindowBuilder::new(
        &handle,
        label,
        WebviewUrl::App(format!("index.html?tool={tool}&instance={id}").into()),
    )
    .title(format!("RustForge · {} · {heading}", profile.name))
    .inner_size(1020.0, 740.0)
    .min_inner_size(620.0, 460.0)
    .build()
    .map_err(error)?;
    Ok(())
}
