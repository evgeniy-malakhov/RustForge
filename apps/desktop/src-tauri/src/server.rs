use crate::state::{logger, rcon, App};
use rustforge_core::{error, origin, Profile, Result};
use rustforge_process::{command, executable, pipe, Journal, Operation};
use rustforge_storage::{atomic_write, files, maintenance as storage, secret};
use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitStatus,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{AppHandle, Manager};
use tokio::{sync::oneshot, time::sleep};

pub fn reserve(
    app: &App,
    profile: &Profile,
    label: &'static str,
    stopped: bool,
    cancel: Option<oneshot::Sender<()>>,
) -> Result<()> {
    profile.local()?;
    reserve_operation(app, profile, label, stopped, cancel)
}

pub fn reserve_operation(
    app: &App,
    profile: &Profile,
    label: &'static str,
    stopped: bool,
    cancel: Option<oneshot::Sender<()>>,
) -> Result<()> {
    let mut runtime = app.runtime.lock().map_err(error)?;
    if runtime.operations.contains_key(&profile.id) {
        return Err("Wait for the current server operation to finish.".into());
    }
    if stopped && runtime.pid(&profile.id)?.is_some() {
        return Err("Stop the server before changing its installation or world files.".into());
    }
    runtime
        .operations
        .insert(profile.id.clone(), Operation { label, cancel });
    Ok(())
}

pub fn finished(app: &App, id: &str) {
    if let Ok(mut runtime) = app.runtime.lock() {
        runtime.operations.remove(id);
    }
}

pub fn installed_framework(profile: &Profile) -> Option<String> {
    if !executable(&profile.root).is_file() || profile.root.join(".rustforge-maintenance").exists()
    {
        return None;
    }
    if let Ok(name) = fs::read_to_string(profile.root.join(".rustforge-framework-id")) {
        return Some(name);
    }
    let managed: Vec<String> = fs::read(profile.root.join(".rustforge-framework.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    if managed
        .iter()
        .any(|name| name.to_ascii_lowercase().starts_with("carbon/"))
    {
        Some("carbon".into())
    } else if managed
        .iter()
        .any(|name| name.to_ascii_lowercase().contains("oxide.core.dll"))
    {
        Some("oxide".into())
    } else if managed.is_empty() {
        Some("vanilla".into())
    } else {
        None
    }
}

#[tauri::command]
pub(crate) fn framework_status(
    app: tauri::State<'_, App>,
    id: String,
) -> Result<serde_json::Value> {
    let profile = app.workspace.profile(&id)?;
    profile.local()?;
    let mut runtime = app.runtime.lock().map_err(error)?;
    Ok(serde_json::json!({
        "installed": installed_framework(&profile), "selected": profile.framework,
        "ready": executable(&profile.root).is_file(), "running": runtime.pid(&id)?.is_some(),
        "busy": runtime.operations.contains_key(&id),
        "available": rustforge_plugins::framework_options().iter()
            .filter(|option| rustforge_plugins::supports(option.id, &profile.branch))
            .map(|option| option.id).collect::<Vec<_>>()
    }))
}

#[tauri::command]
pub(crate) async fn install_framework(
    handle: AppHandle,
    id: String,
    framework: String,
) -> Result<String> {
    let app = handle.state::<App>();
    let mut profile = app.workspace.profile(&id)?;
    if !rustforge_plugins::supports(&framework, &profile.branch) {
        return Err("Choose a framework that supports this Steam branch.".into());
    }
    let (sender, receiver) = oneshot::channel();
    reserve(&app, &profile, "Installing framework", true, Some(sender))?;
    profile.framework = framework;
    let result = async {
        let message = install(&handle, &profile, receiver).await?;
        app.workspace.edit(|workspace| {
            let saved = workspace
                .profiles
                .iter_mut()
                .find(|saved| saved.id == id)
                .ok_or("Unknown instance.")?;
            saved.framework.clone_from(&profile.framework);
            Ok(())
        })?;
        Ok(message)
    }
    .await;
    finished(&app, &id);
    result
}

pub fn start(handle: &AppHandle, profile: &Profile) -> Result<()> {
    if storage::pending(profile)?.is_some() {
        return Err("Resolve interrupted maintenance before starting the server.".into());
    }
    let app = handle.state::<App>();
    let mut runtime = app.runtime.lock().map_err(error)?;
    if runtime.pid(&profile.id)?.is_some() {
        return Err("This instance is already running.".into());
    }
    let root = profile
        .root
        .canonicalize()
        .map_err(|_| "Install the server before starting it.")?;
    let exe = executable(&root);
    if !exe.is_file() {
        return Err("Install the server before starting it.".into());
    }
    if root.join(".rustforge-maintenance").exists() {
        return Err(
            "The last installation was interrupted. Run Install / repair before starting.".into(),
        );
    }
    if installed_framework(profile)
        .as_deref()
        .is_some_and(|actual| actual != profile.framework)
    {
        return Err("Apply the selected framework in Install & mods before starting.".into());
    }
    if root.join("steamapps/appmanifest_258550.acf").is_file() {
        rustforge_steamcmd::installed_build(&root, &profile.branch)?;
    }
    let endpoint = origin(&profile.rcon_endpoint, &["ws", "wss"])?;
    let port = endpoint.port().ok_or("Missing local WebRCON port.")?;
    let password = secret(&profile.id, "access")?.ok_or("Set a WebRCON password.")?;
    let cfg = files::scoped(&root, &format!("server/{}/cfg", profile.identity))?;
    fs::create_dir_all(cfg).map_err(error)?;
    let mut cmd = command(&exe);
    cmd.current_dir(&root).args([
        "-batchmode",
        "-nographics",
        "-noconsole",
        "-logfile",
        "-",
        "+server.identity",
        &profile.identity,
        "+server.hostname",
        &profile.name,
        "+server.port",
        &profile.game_port.to_string(),
        "+server.queryport",
        &profile.query_port.to_string(),
        "+server.maxplayers",
        &profile.max_players.to_string(),
        "+server.level",
        "Procedural Map",
        "+rcon.web",
        "1",
        "+rcon.ip",
        "127.0.0.1",
        "+rcon.port",
        &port.to_string(),
        "+rcon.password",
        &password,
    ]);
    if profile.map_url.is_empty() {
        cmd.args([
            "+server.worldsize",
            &profile.world_size.to_string(),
            "+server.seed",
            &profile.seed.to_string(),
        ]);
        if profile.map_preset == "sparse" {
            let settings = files::scoped(&root, ".rustforge-world-generation.json")?;
            atomic_write(&settings, br#"{"MainRoads":false,"SideRoads":false,"Trails":false,"Powerlines":false,"AboveGroundRails":false,"BelowGroundRails":false}"#)?;
            cmd.arg("+world.configfile").arg(settings);
        }
    } else {
        cmd.args(["+server.levelurl", &profile.map_url]);
    }
    if let Some(bind_ip) = profile.bind_ip {
        let bind_ip = bind_ip.to_string();
        cmd.args(["+server.ip", &bind_ip, "+app.listenip", &bind_ip]);
    }
    let launch = format!(
        "Starting RustDedicated: branch {}, identity {}, game UDP {}, query UDP {}, WebRCON TCP {}.",
        profile.branch, profile.identity, profile.game_port, profile.query_port, port
    );
    runtime.log(&profile.id, "launch", &launch);
    let journal = match Journal::start(server_log_path(&app, &profile.id)?) {
        Ok(mut journal) => {
            let _ = journal.record("launch", &launch);
            Some(journal)
        }
        Err(error) => {
            runtime.log(
                &profile.id,
                "error",
                &format!("Could not open the server output archive: {error}"),
            );
            None
        }
    };
    let journal = Arc::new(Mutex::new(journal));
    let mut child = cmd.spawn().map_err(error)?;
    let startup = Arc::new(AtomicBool::new(false));
    if let Some(reader) = child.stdout.take() {
        pipe(
            "server",
            reader,
            vec![password.clone()],
            startup_log(handle, &profile.id, startup.clone(), journal.clone()),
        );
    }
    if let Some(reader) = child.stderr.take() {
        pipe(
            "error",
            reader,
            vec![password],
            startup_log(handle, &profile.id, startup.clone(), journal),
        );
    }
    runtime.track(
        profile.id.clone(),
        child,
        profile.recover_after_crash,
        startup,
    )?;
    Ok(())
}

pub fn server_log_path(app: &App, id: &str) -> Result<PathBuf> {
    let id = uuid::Uuid::parse_str(id).map_err(error)?;
    Ok(app.data_dir.join("logs").join(format!("{id}.log")))
}

fn startup_log(
    handle: &AppHandle,
    id: &str,
    startup: Arc<AtomicBool>,
    journal: Arc<Mutex<Option<Journal>>>,
) -> impl Fn(&str, &str) + Send + Sync + 'static {
    let log = logger(handle, id);
    move |source, line| {
        if line.contains("Server startup complete") {
            startup.store(true, Ordering::Relaxed);
        }
        if let Ok(mut journal) = journal.lock() {
            if let Some(output) = journal.as_mut() {
                if let Err(error) = output.record(source, line) {
                    *journal = None;
                    log(
                        "error",
                        &format!("Could not write the server output archive: {error}"),
                    );
                }
            }
        }
        log(source, line);
    }
}

pub fn set_intent(app: &App, profile: &Profile, running: bool) -> Result<()> {
    if app
        .workspace
        .snapshot()?
        .running_intent
        .contains(&profile.id)
        == running
    {
        return Ok(());
    }
    app.workspace.edit(|store| {
        if running {
            store.running_intent.insert(profile.id.clone());
        } else {
            store.running_intent.remove(&profile.id);
        }
        Ok(())
    })
}

pub async fn stop(
    handle: &AppHandle,
    profile: &Profile,
    force: bool,
    countdown: u64,
) -> Result<()> {
    let app = handle.state::<App>();
    {
        let mut runtime = app.runtime.lock().map_err(error)?;
        if runtime.pid(&profile.id)?.is_none() {
            return Ok(());
        }
        if force {
            if let Some(child) = runtime.servers.get_mut(&profile.id) {
                child.start_kill().map_err(error)?;
            }
        }
    }
    let mut quit_error = None;
    if !force {
        if countdown > 0 {
            rcon(
                handle,
                profile,
                format!("say Server restarting in {countdown} seconds"),
            )
            .await?;
            sleep(Duration::from_secs(countdown)).await;
        }
        rcon(handle, profile, "server.save".into()).await?;
        sleep(Duration::from_secs(2)).await;
        quit_error = rcon(handle, profile, "quit".into()).await.err();
    }
    for _ in 0..45 {
        if app
            .runtime
            .lock()
            .map_err(error)?
            .pid(&profile.id)?
            .is_none()
        {
            app.invalidate_connection(&profile.id);
            crate::players::stopped(&app, &profile.id);
            return Ok(());
        }
        sleep(Duration::from_secs(1)).await;
    }
    Err(quit_error.unwrap_or_else(|| {
        "Server is still running. Check the console before retrying or using Force stop.".into()
    }))
}

pub async fn install(
    handle: &AppHandle,
    profile: &Profile,
    mut cancel: oneshot::Receiver<()>,
) -> Result<String> {
    let app = handle.state::<App>();
    let id = &profile.id;
    logger(handle, id)("install", "Waiting for the SteamCMD workspace.");
    let _steam = tokio::select! {
        _ = &mut cancel => return Err("Installation cancelled.".into()),
        guard = app.steam.lock() => guard,
    };
    let (archive, steamcmd) = tokio::select! {
        _ = &mut cancel => return Err("Installation cancelled.".into()),
        result = async {
            logger(handle, id)("install", "Checking the framework distribution and SteamCMD.");
            let archive = rustforge_plugins::download(&profile.framework, &profile.branch, &rustforge_api::downloads()?).await?;
            fs::create_dir_all(&profile.root).map_err(error)?;

            let steamcmd = rustforge_steamcmd::ensure(&app.data_dir, &profile.steamcmd).await?;
            Ok::<_, String>((archive, steamcmd))
        } => result?,
    };
    let root = profile.root.canonicalize().map_err(error)?;
    let marker = files::scoped(&root, ".rustforge-maintenance")?;
    let manifest = files::scoped(&root, ".rustforge-framework.json")?;
    let quarantine = files::scoped(
        &root,
        &format!(".rustforge-trash/framework-{}", uuid::Uuid::new_v4()),
    )?;
    atomic_write(
        &marker,
        b"Run Install / repair before starting RustDedicated.",
    )?;
    if manifest.exists() {
        let managed: Vec<String> =
            serde_json::from_slice(&fs::read(&manifest).map_err(error)?).map_err(error)?;
        for relative in managed {
            if files::preserve_framework_data(Path::new(&relative)) {
                continue;
            }
            let source = files::scoped(&root, &relative)?;
            if source.is_file() {
                fs::create_dir_all(&quarantine).map_err(error)?;
                let destination = files::scoped(&quarantine, &relative)?;
                fs::create_dir_all(destination.parent().ok_or("Invalid framework file.")?)
                    .map_err(error)?;
                fs::rename(source, destination).map_err(error)?;
            }
        }
    }
    let branch_password = if profile.branch != "public"
        && profile
            .branch_password_for
            .as_deref()
            .is_none_or(|branch| branch == profile.branch)
    {
        secret(id, "branch")?
    } else {
        None
    };
    let mut status = run_steamcmd(
        handle,
        profile,
        &steamcmd,
        branch_password.as_deref(),
        &mut cancel,
    )
    .await?;
    if status.code() == Some(7) {
        logger(handle, id)(
            "install",
            "SteamCMD exited during its bootstrap cycle. Retrying validation once.",
        );
        tokio::select! {
            _ = &mut cancel => return Err("Installation cancelled. Run Install / repair before starting.".into()),
            _ = sleep(Duration::from_secs(2)) => {},
        }
        status = run_steamcmd(
            handle,
            profile,
            &steamcmd,
            branch_password.as_deref(),
            &mut cancel,
        )
        .await?;
    }
    if !status.success() || !executable(&root).is_file() {
        return Err(format!(
            "SteamCMD did not complete the installation ({status}). See the console."
        ));
    }
    let build = rustforge_steamcmd::installed_build(&root, &profile.branch)?;
    if let Some(bytes) = archive {
        logger(handle, id)("install", "Applying the framework archive.");
        let overlay = root.clone();
        let managed = tauri::async_runtime::spawn_blocking(move || {
            files::extract(std::io::Cursor::new(bytes), &overlay, true)
        })
        .await
        .map_err(error)??;
        atomic_write(
            &manifest,
            &serde_json::to_vec_pretty(&managed).map_err(error)?,
        )?;
    } else {
        atomic_write(&manifest, b"[]")?;
    }
    if profile.framework != "vanilla" {
        crate::players::install_script(profile, false)?;
    }
    atomic_write(
        &root.join(".rustforge-framework-id"),
        profile.framework.as_bytes(),
    )?;
    fs::remove_file(marker).map_err(error)?;
    Ok(format!(
        "Installed {} build {build} with {}.",
        profile.branch, profile.framework
    ))
}

async fn run_steamcmd(
    handle: &AppHandle,
    profile: &Profile,
    steamcmd: &Path,
    password: Option<&str>,
    cancel: &mut oneshot::Receiver<()>,
) -> Result<ExitStatus> {
    let mut child =
        rustforge_steamcmd::install_command(steamcmd, &profile.root, &profile.branch, password)?
            .spawn()
            .map_err(error)?;
    let redacted: Vec<String> = password.into_iter().map(str::to_owned).collect();
    if let Some(reader) = child.stdout.take() {
        pipe(
            "steamcmd",
            reader,
            redacted.clone(),
            logger(handle, &profile.id),
        );
    }
    if let Some(reader) = child.stderr.take() {
        pipe("error", reader, redacted, logger(handle, &profile.id));
    }
    tokio::select! {
        _ = cancel => {
            child.kill().await.map_err(error)?;
            Err("Installation cancelled. Run Install / repair before starting.".into())
        }
        result = child.wait() => result.map_err(error),
    }
}

pub async fn maintenance(
    handle: &AppHandle,
    profile: &Profile,
    action: &str,
    countdown: u64,
) -> Result<String> {
    let app = handle.state::<App>();
    if profile.mode == "rcon" {
        return crate::remote::lifecycle(handle, profile, action, countdown).await;
    }
    match action {
        "start" | "stop" | "restart" | "force" => {
            let label = match action {
                "start" => "Starting",
                "restart" => "Restarting",
                _ => "Stopping",
            };
            reserve(&app, profile, label, false, None)?;
            let result = async {
                if matches!(action, "stop" | "force") {
                    set_intent(&app, profile, false)?;
                }
                if action != "start" {
                    stop(handle, profile, action == "force", countdown.min(120)).await?;
                }
                if matches!(action, "start" | "restart") {
                    start(handle, profile)?;
                    if profile.recover_after_crash {
                        if let Err(err) = set_intent(&app, profile, true) {
                            logger(handle, &profile.id)("error", &err);
                        }
                    }
                    if let Ok(mut recovery) = app.recovery.lock() {
                        recovery.remove(&profile.id);
                    }
                }
                Ok(format!("{label} request completed."))
            }
            .await;
            finished(&app, &profile.id);
            result
        }
        "install" => {
            let (sender, receiver) = oneshot::channel();
            reserve(&app, profile, "Installing", true, Some(sender))?;
            let result = install(handle, profile, receiver).await;
            finished(&app, &profile.id);
            result
        }
        "cancel" => {
            let mut runtime = app.runtime.lock().map_err(error)?;
            let sender = runtime
                .operations
                .get_mut(&profile.id)
                .and_then(|operation| operation.cancel.take())
                .ok_or("There is no cancellable installation.")?;
            sender
                .send(())
                .map_err(|_| "The installation is finishing.")?;
            Ok("Cancellation requested.".into())
        }
        "backup" | "backup-full" | "wipe" | "wipe-blueprints" => {
            if storage::pending(profile)?.is_some() {
                return Err("Resolve interrupted maintenance before changing world files.".into());
            }
            let wiped = action.starts_with("wipe");
            reserve(
                &app,
                profile,
                if wiped { "Wiping" } else { "Backing up" },
                wiped,
                None,
            )?;
            let result = async {
                let _archive = app.archive_io.acquire().await.map_err(error)?;
                let running = app
                    .runtime
                    .lock()
                    .map_err(error)?
                    .pid(&profile.id)?
                    .is_some();
                if running {
                    stop(handle, profile, false, countdown.min(120)).await?;
                }
                let instance = profile.clone();
                let blueprints = action == "wipe-blueprints";
                let scope = if action == "backup-full" {
                    storage::Scope::Full
                } else {
                    storage::Scope::World
                };
                let result = tauri::async_runtime::spawn_blocking(move || {
                    if wiped {
                        storage::wipe(&instance, blueprints)
                    } else {
                        storage::backup(&instance, scope)
                    }
                })
                .await
                .map_err(error)
                .and_then(|result| result);
                if running {
                    if let Err(err) = start(handle, profile) {
                        let outcome = match result {
                            Ok(message) | Err(message) => message,
                        };
                        return Err(format!("{outcome} Restart after backup failed: {err}"));
                    }
                }
                result
            }
            .await;
            finished(&app, &profile.id);
            if result.is_ok() && wiped {
                crate::activity::forget_world(&app, &profile.id);
                crate::players::wipe(&app, &profile.id);
            }
            result
        }
        _ => Err("Unknown server action.".into()),
    }
}

pub async fn scheduled_wipe(
    handle: &AppHandle,
    profile: &Profile,
    blueprints: bool,
    countdown: u64,
) -> Result<String> {
    let app = handle.state::<App>();
    if storage::pending(profile)?.is_some() {
        return Err("Resolve interrupted maintenance before scheduling another wipe.".into());
    }
    reserve(&app, profile, "Wiping", false, None)?;
    let result = async {
        let _archive = app.archive_io.acquire().await.map_err(error)?;
        let was_running = app
            .runtime
            .lock()
            .map_err(error)?
            .pid(&profile.id)?
            .is_some();
        if was_running {
            set_intent(&app, profile, false)?;
            let countdown = countdown.min(120);
            if countdown > 0 {
                rcon(
                    handle,
                    profile,
                    format!("say Scheduled world wipe in {countdown} seconds"),
                )
                .await?;
                sleep(Duration::from_secs(countdown)).await;
            }
            stop(handle, profile, false, 0).await?;
        }
        let profile_copy = profile.clone();
        let result =
            tauri::async_runtime::spawn_blocking(move || storage::wipe(&profile_copy, blueprints))
                .await
                .map_err(error)??;
        crate::activity::forget_world(&app, &profile.id);
        crate::players::wipe(&app, &profile.id);
        if was_running {
            start(handle, profile)?;
            if profile.recover_after_crash {
                set_intent(&app, profile, true)?;
            }
        }
        Ok(result)
    }
    .await;
    finished(&app, &profile.id);
    result
}
