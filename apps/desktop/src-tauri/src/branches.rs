use crate::state::App;
use rustforge_core::{error, now, Result};
use rustforge_steamcmd::branches::{fallback, Branch};
use rustforge_storage::atomic_write;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::State;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct CachedCatalog {
    fetched_at: u64,
    branches: Vec<Branch>,
}

#[derive(Serialize)]
struct BranchOption {
    #[serde(flatten)]
    branch: Branch,
    frameworks: Vec<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Catalog {
    branches: Vec<BranchOption>,
    frameworks: &'static [rustforge_plugins::Framework],
    source: &'static str,
    fetched_at: Option<u64>,
    warning: Option<String>,
}

fn response(cached: Option<CachedCatalog>, live: bool, warning: Option<String>) -> Catalog {
    let (branches, fetched_at, source) = match cached {
        Some(catalog) => (
            catalog.branches,
            Some(catalog.fetched_at),
            if live { "steam" } else { "cache" },
        ),
        None => (fallback(), None, "built-in"),
    };
    Catalog {
        branches: branches
            .into_iter()
            .map(|branch| {
                let frameworks = rustforge_plugins::framework_options()
                    .iter()
                    .filter(|item| rustforge_plugins::supports(item.id, &branch.name))
                    .map(|item| item.id)
                    .collect();
                BranchOption { branch, frameworks }
            })
            .collect(),
        frameworks: rustforge_plugins::framework_options(),
        source,
        fetched_at,
        warning,
    }
}

async fn refresh(app: &App, configured: &Path) -> Result<CachedCatalog> {
    let _steam = app
        .steam
        .try_lock()
        .map_err(|_| "SteamCMD is busy. Try refreshing after the current operation.")?;
    let path = tokio::time::timeout(
        Duration::from_secs(40),
        rustforge_steamcmd::ensure(&app.data_dir, configured),
    )
    .await
    .map_err(|_| "SteamCMD setup timed out.")??;
    let branches = rustforge_steamcmd::discover(&path).await?;
    Ok(CachedCatalog {
        fetched_at: now(),
        branches,
    })
}

#[tauri::command]
pub(crate) async fn branch_catalog(
    app: State<'_, App>,
    steamcmd: PathBuf,
    refresh_from_steam: bool,
) -> Result<Catalog> {
    let path = app.data_dir.join("steam-branches.json");
    let cached = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if !refresh_from_steam {
        return Ok(response(cached, false, None));
    }
    match refresh(&app, &steamcmd).await {
        Ok(list) => {
            let warning = atomic_write(&path, &serde_json::to_vec(&list).map_err(error)?)
                .err()
                .map(|err| format!("Could not save the Steam branch cache: {err}"));
            Ok(response(Some(list), true, warning))
        }
        Err(err) => Ok(response(cached, false, Some(err))),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuildStatus {
    installed: Option<u64>,
    latest: Option<u64>,
    checked_at: Option<u64>,
    state: &'static str,
    warning: Option<String>,
}

#[tauri::command]
pub(crate) async fn build_status(
    app: State<'_, App>,
    id: String,
    force: bool,
) -> Result<BuildStatus> {
    let profile = app.workspace.profile(&id)?;
    profile.local()?;
    let present = rustforge_process::executable(&profile.root).is_file();
    let installed =
        present.then(|| rustforge_steamcmd::installed_build(&profile.root, &profile.branch));
    let path = app.data_dir.join("steam-branches.json");
    let mut cache: Option<CachedCatalog> = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let mut warning = None;
    if force
        || cache
            .as_ref()
            .is_none_or(|list| now().saturating_sub(list.fetched_at) > 900)
    {
        match refresh(&app, &profile.steamcmd).await {
            Ok(list) => {
                if let Err(err) = serde_json::to_vec(&list)
                    .map_err(error)
                    .and_then(|bytes| atomic_write(&path, &bytes))
                {
                    warning = Some(err);
                }
                cache = Some(list);
            }
            Err(err) => warning = Some(err),
        }
    }
    let latest = cache.as_ref().and_then(|list| {
        list.branches
            .iter()
            .find(|branch| branch.name.eq_ignore_ascii_case(&profile.branch))
            .and_then(|branch| branch.build_id.as_deref()?.parse::<u64>().ok())
    });
    let checked_at = cache.as_ref().map(|list| list.fetched_at);
    let fresh = checked_at.is_some_and(|at| now().saturating_sub(at) <= 900) && warning.is_none();
    let (installed, state) = match installed {
        None => (None, "Not installed"),
        Some(Err(err)) => {
            warning = Some(err);
            (None, "Repair required")
        }
        Some(Ok(build)) => (
            Some(build),
            match latest.filter(|_| fresh) {
                Some(target) if build == target => "Up to date",
                Some(_) => "Update available",
                None => "Update status unknown",
            },
        ),
    };
    Ok(BuildStatus {
        installed,
        latest,
        checked_at,
        state,
        warning,
    })
}
