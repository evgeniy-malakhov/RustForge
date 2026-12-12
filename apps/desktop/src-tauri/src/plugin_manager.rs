use crate::{
    server,
    state::{logger, rcon, App},
};
use rustforge_core::{error, Profile, Result};
use rustforge_plugins::catalog::{self, Catalog};
use rustforge_storage::{atomic_write, files};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, time::Duration};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

fn directories(profile: &Profile) -> Result<(&str, &str, &str)> {
    profile.local()?;
    match profile.framework.as_str() {
        "oxide" => Ok(("oxide/plugins", "oxide/config", "oxide")),
        "carbon" => Ok(("carbon/plugins", "carbon/configs", "c")),
        _ => Err("Install Oxide or Carbon before managing plugins.".into()),
    }
}

fn config_path(profile: &Profile, plugin: &str) -> Result<String> {
    Ok(format!(
        "{}/{}.json",
        directories(profile)?.1,
        catalog::stem(plugin)?
    ))
}

#[derive(Serialize)]
pub(crate) struct InstalledPlugin {
    name: String,
    config: bool,
    enabled: bool,
    version: Option<String>,
    origin: Option<Origin>,
}

#[derive(Serialize, Deserialize)]
struct Origin {
    provider: String,
    reference: String,
}

#[tauri::command]
pub(crate) async fn plugin_catalog(
    provider: Option<String>,
    query: String,
    page: u32,
) -> Result<Catalog> {
    match provider.as_deref().unwrap_or("umod") {
        "umod" => catalog::search(&query, page).await,
        "remod" => catalog::remod_search(&query, page).await,
        _ => Err("Unknown plugin catalog.".into()),
    }
}

#[tauri::command]
pub(crate) async fn plugin_release(slug: String) -> Result<catalog::Plugin> {
    catalog::details(&slug).await
}

fn script_version(source: &str) -> Option<String> {
    source.lines().find_map(|line| {
        let args = line.trim_start().strip_prefix("[Info(")?;
        args.split('"')
            .nth(5)
            .filter(|v| !v.is_empty() && v.len() <= 40)
            .map(str::to_owned)
    })
}

fn origin_path(profile: &Profile, name: &str) -> Result<PathBuf> {
    files::scoped(
        &profile.root,
        &format!(
            ".rustforge-plugin-sources/{}/{name}.json",
            profile.framework
        ),
    )
}

#[tauri::command]
pub(crate) async fn installed_plugins(
    app: State<'_, App>,
    id: String,
) -> Result<Vec<InstalledPlugin>> {
    let profile = app.workspace.profile(&id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (scripts, _, _) = directories(&profile)?;
        if !profile.root.is_dir() {
            return Ok(Vec::new());
        }
        let path = files::scoped(&profile.root, scripts)?;
        if !path.is_dir() {
            return Ok(Vec::new());
        }
        let mut plugins = Vec::new();
        for entry in fs::read_dir(path).map_err(error)?.flatten() {
            let path = entry.path();
            if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let Some(file) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let enabled = file.ends_with(".cs");
            let Some(name) = file
                .strip_suffix(if enabled { ".cs" } else { ".cs.disabled" })
                .filter(|name| catalog::stem(name).is_ok())
            else {
                continue;
            };
            let config = files::scoped(&profile.root, &config_path(&profile, name)?)?.is_file();
            let origin = fs::read(origin_path(&profile, name)?)
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok());
            let version = fs::metadata(&path)
                .ok()
                .filter(|m| m.len() <= 4 * 1024 * 1024)
                .and_then(|_| fs::read_to_string(&path).ok())
                .and_then(|source| script_version(&source));
            plugins.push(InstalledPlugin {
                name: name.into(),
                config,
                enabled,
                version,
                origin,
            });
        }
        plugins.sort_unstable_by_key(|plugin| plugin.name.to_ascii_lowercase());
        Ok(plugins)
    })
    .await
    .map_err(error)?
}

#[derive(Serialize)]
pub(crate) struct Change {
    state: &'static str,
    detail: String,
}

fn plugin_key(text: &str) -> String {
    text.bytes()
        .filter(u8::is_ascii_alphanumeric)
        .map(|byte| char::from(byte.to_ascii_lowercase()))
        .collect()
}

fn applied_message(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("loaded plugin") && !lower.contains("unloaded plugin")
}

async fn apply(handle: &AppHandle, profile: &Profile, name: &str, from: u64) -> Result<Change> {
    let app = handle.state::<App>();
    if app
        .runtime
        .lock()
        .map_err(error)?
        .pid(&profile.id)?
        .is_none()
    {
        return Ok(Change {
            state: "Saved for next start",
            detail: String::new(),
        });
    }
    let prefix = directories(profile)?.2;
    let reply = rcon(handle, profile, format!("{prefix}.reload {name}")).await;
    let detail = match reply {
        Ok(reply) => reply,
        Err(err) => {
            return Ok(Change {
                state: "Saved, activation unconfirmed",
                detail: err,
            })
        }
    };
    let lower = detail.to_ascii_lowercase();
    if ["error", "failed", "could not", "unable", "unknown command"]
        .iter()
        .any(|word| lower.contains(word))
    {
        return Ok(Change {
            state: "Saved, activation unconfirmed",
            detail,
        });
    }
    if applied_message(&detail) {
        return Ok(Change {
            state: "Plugin applied",
            detail,
        });
    }
    let key = plugin_key(name);
    for _ in 0..14 {
        let observed = {
            let runtime = app.runtime.lock().map_err(error)?;
            runtime.logs.get(&profile.id).and_then(|lines| {
                lines
                    .iter()
                    .rev()
                    .take_while(|line| line.sequence > from)
                    .find_map(|line| {
                        if !plugin_key(&line.text).contains(&key) {
                            return None;
                        }
                        let lower = line.text.to_ascii_lowercase();
                        if applied_message(&line.text) {
                            Some(("Plugin applied", line.text.clone()))
                        } else if lower.contains("error while compiling")
                            || lower.contains("failed to load")
                        {
                            Some(("Saved, activation unconfirmed", line.text.clone()))
                        } else {
                            None
                        }
                    })
            })
        };
        if let Some((state, detail)) = observed {
            return Ok(Change { state, detail });
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    Ok(Change {
        state: "Reload requested",
        detail,
    })
}

#[tauri::command]
pub(crate) async fn install_plugin(
    handle: AppHandle,
    id: String,
    slug: String,
    provider: Option<String>,
) -> Result<Change> {
    let profile = handle.state::<App>().workspace.profile(&id)?;
    directories(&profile)?;
    if server::installed_framework(&profile).as_deref() != Some(&profile.framework) {
        return Err("Finish installing the server and framework first.".into());
    }
    let provider = provider.unwrap_or_else(|| "umod".into());
    let (name, bytes) = match provider.as_str() {
        "umod" => {
            let (name, release, bytes) = catalog::source(&slug).await?;
            if !release.latest_release_version.is_empty()
                && std::str::from_utf8(&bytes)
                    .ok()
                    .and_then(script_version)
                    .is_some_and(|version| {
                        version.trim_start_matches(['v', 'V'])
                            != release
                                .latest_release_version
                                .trim_start_matches(['v', 'V'])
                    })
            {
                return Err(
                    "The downloaded plugin version differs from the catalog. Try again later."
                        .into(),
                );
            }
            (name, bytes)
        }
        "remod" => catalog::remod_source(&slug).await?,
        "github" => catalog::github_script(&slug).await?,
        _ => return Err("Unknown plugin catalog.".into()),
    };
    install_script(
        handle,
        id,
        name,
        bytes,
        Some(Origin {
            provider,
            reference: slug,
        }),
    )
    .await
}

#[tauri::command]
pub(crate) async fn import_plugin(
    handle: AppHandle,
    id: String,
    filename: String,
    content: String,
) -> Result<Change> {
    let name = catalog::stem(
        filename
            .strip_suffix(".cs")
            .ok_or("Choose a C# plugin file.")?,
    )?
    .to_owned();
    let bytes = content.into_bytes();
    catalog::validate_script(&bytes)?;
    install_script(handle, id, name, bytes, None).await
}

async fn install_script(
    handle: AppHandle,
    id: String,
    name: String,
    bytes: Vec<u8>,
    origin: Option<Origin>,
) -> Result<Change> {
    let app = handle.state::<App>();
    let profile = app.workspace.profile(&id)?;
    let (directory, _, _) = directories(&profile)?;
    let directory = directory.to_owned();
    server::reserve_operation(&app, &profile, "Installing plugin", false, None)?;
    let result = async {
        let from = app.runtime.lock().map_err(error)?.sequence;
        let instance = profile.clone();
        let file_name = name.clone();
        let enabled = tauri::async_runtime::spawn_blocking(move || {
            if server::installed_framework(&instance).as_deref() != Some(&instance.framework) {
                return Err("Finish installing the server and framework first.".into());
            }
            let disabled = files::scoped(
                &instance.root,
                &format!("{directory}/{file_name}.cs.disabled"),
            )?;
            let enabled = !disabled.is_file();
            let path = if enabled {
                files::scoped(&instance.root, &format!("{directory}/{file_name}.cs"))?
            } else {
                disabled
            };
            fs::create_dir_all(path.parent().ok_or("Missing plugins directory.")?)
                .map_err(error)?;
            atomic_write(&path, &bytes)?;
            let tracking = origin_path(&instance, &file_name)?;
            if let Some(origin) = origin {
                fs::create_dir_all(
                    tracking
                        .parent()
                        .ok_or("Missing plugin metadata directory.")?,
                )
                .map_err(error)?;
                atomic_write(&tracking, &serde_json::to_vec(&origin).map_err(error)?)?;
            } else if tracking.is_file() {
                fs::remove_file(tracking).map_err(error)?;
            }
            Ok::<_, String>(enabled)
        })
        .await
        .map_err(error)??;
        let change = if enabled {
            apply(&handle, &profile, &name, from).await?
        } else {
            Change {
                state: "Plugin updated while disabled",
                detail: String::new(),
            }
        };
        logger(&handle, &id)("plugin", &format!("{name} · {}", change.state));
        Ok(change)
    }
    .await;
    server::finished(&app, &id);
    result
}

#[tauri::command]
pub(crate) async fn manage_plugin(
    handle: AppHandle,
    id: String,
    plugin: String,
    operation: String,
) -> Result<Change> {
    let name = catalog::stem(&plugin)?;
    let app = handle.state::<App>();
    let profile = app.workspace.profile(&id)?;
    let (directory, _, prefix) = directories(&profile)?;
    if server::installed_framework(&profile).as_deref() != Some(&profile.framework) {
        return Err("Finish installing the server and framework first.".into());
    }
    let active = files::scoped(&profile.root, &format!("{directory}/{name}.cs"))?;
    let disabled = files::scoped(&profile.root, &format!("{directory}/{name}.cs.disabled"))?;
    server::reserve_operation(&app, &profile, "Managing plugin", false, None)?;
    let result = async {
        let (from, running) = {
            let mut runtime = app.runtime.lock().map_err(error)?;
            (runtime.sequence, runtime.pid(&id)?.is_some())
        };
        match operation.as_str() {
            "reload" if active.is_file() => return apply(&handle, &profile, name, from).await,
            "enable" if disabled.is_file() && !active.exists() => {
                fs::rename(disabled, active).map_err(error)?;
                return apply(&handle, &profile, name, from).await;
            }
            "disable" if active.is_file() && !disabled.exists() => {
                fs::rename(&active, &disabled).map_err(error)?
            }
            "remove" if active.is_file() || disabled.is_file() => {
                let source = if active.is_file() { &active } else { &disabled };
                let backup = files::scoped(
                    &profile.root,
                    &format!(
                        ".rustforge-trash/plugins/{}/{name}.cs",
                        uuid::Uuid::new_v4()
                    ),
                )?;
                fs::create_dir_all(backup.parent().ok_or("Missing trash directory.")?)
                    .map_err(error)?;
                fs::rename(source, backup).map_err(error)?;
            }
            _ => return Err("This plugin action is unavailable.".into()),
        }
        let detail = if running {
            rcon(&handle, &profile, format!("{prefix}.unload {name}"))
                .await
                .unwrap_or_else(|error| error)
        } else {
            String::new()
        };
        Ok(Change {
            state: if operation == "remove" {
                "Plugin removed"
            } else {
                "Plugin disabled"
            },
            detail,
        })
    }
    .await;
    server::finished(&app, &id);
    result
}

#[tauri::command]
pub(crate) async fn plugin_config(
    app: State<'_, App>,
    id: String,
    plugin: String,
) -> Result<String> {
    let profile = app.workspace.profile(&id)?;
    let path = config_path(&profile, &plugin)?;
    tauri::async_runtime::spawn_blocking(move || files::read(&profile, &path))
        .await
        .map_err(error)?
}

#[tauri::command]
pub(crate) async fn apply_plugin_config(
    handle: AppHandle,
    id: String,
    plugin: String,
    previous: String,
    content: String,
) -> Result<Change> {
    let app = handle.state::<App>();
    let profile = app.workspace.profile(&id)?;
    let path = config_path(&profile, &plugin)?;
    if content.len() > 1024 * 1024 {
        return Err("Plugin configuration exceeds 1 MiB.".into());
    }
    serde_json::from_str::<serde_json::Value>(&content).map_err(error)?;
    server::reserve_operation(&app, &profile, "Applying plugin configuration", false, None)?;
    let result = async {
        let from = app.runtime.lock().map_err(error)?.sequence;
        let instance = profile.clone();
        tauri::async_runtime::spawn_blocking(move || {
            files::write(&instance, &path, Some(previous), &content)
        })
        .await
        .map_err(error)??;
        let change = apply(&handle, &profile, &plugin, from).await?;
        logger(&handle, &id)("plugin", &format!("{plugin} · {}", change.state));
        Ok(change)
    }
    .await;
    server::finished(&app, &id);
    result
}

#[tauri::command]
pub(crate) async fn open_plugin_config(
    handle: AppHandle,
    app: State<'_, App>,
    id: String,
    plugin: String,
) -> Result<()> {
    let profile = app.workspace.profile(&id)?;
    let config: PathBuf = files::scoped(&profile.root, &config_path(&profile, &plugin)?)?;
    if !config.is_file() {
        return Err("This plugin has not generated a configuration file.".into());
    }
    let label = format!("tool-config-{id}-{plugin}");
    if let Some(window) = handle.get_webview_window(&label) {
        return window.set_focus().map_err(error);
    }
    WebviewWindowBuilder::new(
        &handle,
        label,
        WebviewUrl::App(
            format!("index.html?tool=plugin-config&instance={id}&plugin={plugin}").into(),
        ),
    )
    .title(format!("RustForge · {plugin}.json"))
    .inner_size(860.0, 665.0)
    .min_inner_size(500.0, 420.0)
    .build()
    .map_err(error)?;
    Ok(())
}
