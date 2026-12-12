pub mod branches;
mod manifest;

pub use manifest::installed_build;

use rustforge_api::{downloads, fetch};
use rustforge_core::{error, Result};
use rustforge_process::command;
use rustforge_storage::files;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{process::Command, time::timeout};

const STEAMCMD_URL: &str = "https://steamcdn-a.akamaihd.net/client/installer/steamcmd.zip";
const RUST_APP_ID: &str = "258550";

pub fn path(data_dir: &Path, configured: &Path) -> Result<PathBuf> {
    if configured.as_os_str().is_empty() && cfg!(windows) {
        return Ok(data_dir.join("steamcmd").join("steamcmd.exe"));
    }
    if !configured.is_absolute() {
        return Err("Enter an absolute path to SteamCMD.".into());
    }
    Ok(configured.to_path_buf())
}

pub async fn ensure(data_dir: &Path, configured: &Path) -> Result<PathBuf> {
    let exe = path(data_dir, configured)?;
    if exe.is_file() {
        return Ok(exe);
    }
    if !configured.as_os_str().is_empty() || !cfg!(windows) {
        return Err("The configured SteamCMD executable was not found.".into());
    }
    let tool = exe
        .parent()
        .ok_or("Missing SteamCMD directory.")?
        .to_path_buf();
    std::fs::create_dir_all(&tool).map_err(error)?;
    let bytes = fetch(&downloads()?, STEAMCMD_URL, 16 * 1024 * 1024).await?;
    tokio::task::spawn_blocking(move || files::extract(std::io::Cursor::new(bytes), &tool, true))
        .await
        .map_err(error)??;
    if !exe.is_file() {
        return Err("SteamCMD package did not contain its executable.".into());
    }
    Ok(exe)
}

fn steam_command(executable: &Path) -> Result<Command> {
    let mut cmd = command(executable);
    cmd.current_dir(executable.parent().ok_or("Invalid SteamCMD path.")?)
        .kill_on_drop(true)
        .args([
            "+@ShutdownOnFailedCommand",
            "1",
            "+@NoPromptForPassword",
            "1",
        ]);
    Ok(cmd)
}

pub fn install_command(
    executable: &Path,
    root: &Path,
    branch: &str,
    password: Option<&str>,
) -> Result<Command> {
    let mut cmd = steam_command(executable)?;
    cmd.arg("+force_install_dir").arg(root).args([
        "+login",
        "anonymous",
        "+app_update",
        RUST_APP_ID,
        "-beta",
        branch,
    ]);
    if branch != "public" {
        if let Some(password) = password {
            cmd.args(["-betapassword", password]);
        }
    }
    cmd.args(["validate", "+quit"]);
    Ok(cmd)
}

pub async fn discover(executable: &Path) -> Result<Vec<branches::Branch>> {
    let output = timeout(
        Duration::from_secs(85),
        steam_command(executable)?
            .args([
                "+login",
                "anonymous",
                "+app_info_update",
                "1",
                "+app_info_print",
                RUST_APP_ID,
                "+quit",
            ])
            .output(),
    )
    .await
    .map_err(|_| "SteamCMD branch lookup timed out.")?
    .map_err(error)?;
    if !output.status.success() {
        return Err(format!("SteamCMD branch lookup failed ({})", output.status));
    }
    branches::parse(&String::from_utf8_lossy(&output.stdout))
}
