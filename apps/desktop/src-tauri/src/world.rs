use crate::{activity, server, state::App};
use rustforge_core::{error, Profile, Result};
use rustforge_map::MAX_MAP_BYTES;
use rustforge_storage::files;
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    io::Read,
    sync::Arc,
    time::{Duration, Instant},
};
use tauri::{ipc::Response, AppHandle, Manager, State};

type MapSlot = Arc<tokio::sync::Mutex<Option<(Instant, Vec<u8>)>>>;

#[derive(Default)]
pub struct MapCache(std::sync::Mutex<HashMap<String, MapSlot>>);

impl MapCache {
    fn slot(&self, key: String) -> Result<MapSlot> {
        let mut cache = self.0.lock().map_err(error)?;
        if let Some(slot) = cache.get(&key) {
            return Ok(slot.clone());
        }
        if cache.len() >= 4 {
            if let Some(old) = cache.keys().next().cloned() {
                cache.remove(&old);
            }
        }
        Ok(cache.entry(key).or_default().clone())
    }
}

#[tauri::command]
pub(crate) async fn open_fight_map(
    handle: AppHandle,
    id: String,
    x: f64,
    z: f64,
    seed: Option<i64>,
    world_size: Option<i64>,
) -> Result<()> {
    let profile = handle.state::<App>().workspace.profile(&id)?;
    if !x.is_finite() || !z.is_finite() || x.abs() > 100_000.0 || z.abs() > 100_000.0 {
        return Err("Invalid combat coordinates.".into());
    }
    let seed = seed.unwrap_or(-1);
    let size = world_size.unwrap_or(-1);
    let query = format!("index.html?tool=map&instance={id}&x={x}&z={z}&seed={seed}&size={size}");
    tauri::WebviewWindowBuilder::new(
        &handle,
        format!("tool-fight-{}", uuid::Uuid::new_v4()),
        tauri::WebviewUrl::App(query.into()),
    )
    .title(format!("RustForge · {}", profile.name))
    .inner_size(1020.0, 740.0)
    .min_inner_size(620.0, 460.0)
    .build()
    .map_err(error)?;
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct MapFile {
    name: String,
    current: bool,
}

fn candidates(profile: &Profile) -> Result<Vec<MapFile>> {
    if profile.mode == "rcon" && !profile.map_url.is_empty() {
        return Ok(vec![MapFile {
            name: "remote".into(),
            current: true,
        }]);
    }
    if profile.mode != "local" || !profile.root.is_dir() {
        return Ok(Vec::new());
    }
    let directory = files::scoped(&profile.root, &format!("server/{}", profile.identity))?;
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let prefix = format!("proceduralmap.{}.{}.", profile.world_size, profile.seed);
    let custom = reqwest::Url::parse(&profile.map_url)
        .ok()
        .and_then(|url| url.path_segments()?.next_back().map(str::to_owned));
    let mut items = Vec::new();
    for child in fs::read_dir(directory).map_err(error)?.flatten() {
        let Some(name) = child.file_name().into_string().ok() else {
            continue;
        };
        if !name.to_ascii_lowercase().ends_with(".map")
            || !child.file_type().is_ok_and(|kind| kind.is_file())
        {
            continue;
        }
        let current = custom
            .as_ref()
            .map_or_else(|| name.starts_with(&prefix), |custom| &name == custom);
        let date = child.metadata().ok().and_then(|data| data.modified().ok());
        items.push((current, date, name));
    }
    items.sort_unstable_by(|a, b| b.cmp(a));
    Ok(items
        .into_iter()
        .enumerate()
        .take(40)
        .map(|(index, (current, _, name))| MapFile {
            name,
            current: index == 0 && current,
        })
        .collect())
}

#[tauri::command]
pub(crate) async fn map_files(app: State<'_, App>, id: String) -> Result<Vec<MapFile>> {
    let profile = app.workspace.profile(&id)?;
    tauri::async_runtime::spawn_blocking(move || candidates(&profile))
        .await
        .map_err(error)?
}

#[tauri::command]
pub(crate) async fn render_world(
    app: State<'_, App>,
    id: String,
    name: String,
) -> Result<Response> {
    let profile = app.workspace.profile(&id)?;
    if !candidates(&profile)?.iter().any(|item| item.name == name) {
        return Err("Choose a map file listed for this instance.".into());
    }
    let key;
    let file = if profile.mode == "local" {
        let file = files::scoped(
            &profile.root,
            &format!("server/{}/{name}", profile.identity),
        )?;
        let metadata = fs::metadata(&file).map_err(error)?;
        key = format!(
            "{}:{name}:{:?}:{}",
            profile.id,
            metadata.modified().ok(),
            metadata.len()
        );
        Some(file)
    } else {
        key = format!("{}:{}", profile.id, profile.map_url);
        None
    };
    let slot = app.map.slot(key)?;
    let mut cache = slot.lock().await;
    if let Some((_, png)) = cache
        .as_ref()
        .filter(|(at, _)| file.is_some() || at.elapsed() < Duration::from_secs(600))
    {
        return Ok(Response::new(png.clone()));
    }
    let remote = if file.is_none() {
        Some(
            rustforge_api::fetch(
                &rustforge_api::downloads()?,
                &profile.map_url,
                MAX_MAP_BYTES,
            )
            .await?,
        )
    } else {
        None
    };
    let encoded = tauri::async_runtime::spawn_blocking(move || {
        let bytes = if let Some(file) = file {
            let mut data = Vec::new();
            fs::File::open(file)
                .map_err(error)?
                .take(MAX_MAP_BYTES as u64 + 1)
                .read_to_end(&mut data)
                .map_err(error)?;
            data
        } else {
            remote.ok_or("Remote map data is missing.")?
        };
        let preview = rustforge_map::render(&bytes)?;
        let mut encoded = preview.size.to_le_bytes().to_vec();
        encoded.extend(preview.png);
        Ok::<_, String>(encoded)
    })
    .await
    .map_err(error)??;
    *cache = Some((Instant::now(), encoded.clone()));
    Ok(Response::new(encoded))
}

#[tauri::command]
pub(crate) async fn world_backups(
    app: State<'_, App>,
    id: String,
) -> Result<Vec<rustforge_storage::maintenance::Archive>> {
    let profile = app.workspace.profile(&id)?;
    profile.local()?;
    tauri::async_runtime::spawn_blocking(move || rustforge_storage::maintenance::archives(&profile))
        .await
        .map_err(error)?
}

#[tauri::command]
pub(crate) async fn verify_world_backup(
    app: State<'_, App>,
    id: String,
    archive: String,
) -> Result<String> {
    let profile = app.workspace.profile(&id)?;
    profile.local()?;
    let _archive = app.archive_io.acquire().await.map_err(error)?;
    tauri::async_runtime::spawn_blocking(move || {
        rustforge_storage::maintenance::verify(&profile, &archive)
    })
    .await
    .map_err(error)?
}

#[tauri::command]
pub(crate) async fn interrupted_maintenance(
    app: State<'_, App>,
    id: String,
) -> Result<Option<rustforge_storage::maintenance::Plan>> {
    let profile = app.workspace.profile(&id)?;
    profile.local()?;
    tauri::async_runtime::spawn_blocking(move || rustforge_storage::maintenance::pending(&profile))
        .await
        .map_err(error)?
}

#[tauri::command]
pub(crate) async fn restore_world(
    handle: AppHandle,
    id: String,
    archive: String,
) -> Result<String> {
    change_world(handle, id, "Restore", move |profile| {
        rustforge_storage::maintenance::restore(&profile, &archive).map(|result| (result, false))
    })
    .await
}

#[tauri::command]
pub(crate) async fn recover_maintenance(
    handle: AppHandle,
    id: String,
    rollback: bool,
) -> Result<String> {
    change_world(
        handle,
        id,
        if rollback {
            "Roll back maintenance"
        } else {
            "Continue maintenance"
        },
        move |profile| {
            let was_wipe = rustforge_storage::maintenance::pending(&profile)?
                .is_some_and(|plan| plan.action == "Wipe" && !plan.rolling_back);
            let result = rustforge_storage::maintenance::recover(&profile, rollback)?;
            Ok((result, was_wipe && !rollback))
        },
    )
    .await
}

async fn change_world(
    handle: AppHandle,
    id: String,
    title: &'static str,
    operation: impl FnOnce(rustforge_core::Profile) -> Result<(String, bool)> + Send + 'static,
) -> Result<String> {
    let app = handle.state::<App>();
    let profile = app.workspace.profile(&id)?;
    crate::operations::manual(&handle, &profile, title, async {
        let _archive = app.archive_io.acquire().await.map_err(error)?;
        server::reserve(&app, &profile, title, true, None)?;
        let instance = profile.clone();
        let result = tauri::async_runtime::spawn_blocking(move || operation(instance)).await;
        server::finished(&app, &id);
        let (message, wipe) = result.map_err(error)??;
        activity::forget_world(&app, &id);
        if wipe {
            crate::players::wipe(&app, &id);
        }
        Ok(message)
    })
    .await
}
