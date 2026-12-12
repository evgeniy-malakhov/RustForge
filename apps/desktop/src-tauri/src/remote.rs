use crate::{
    server,
    state::{rcon, App},
};
use rustforge_core::{error, validate_ssh, Profile, Result};
use std::{path::PathBuf, time::Duration};
use tauri::{AppHandle, Manager};
use tokio::time::{sleep, timeout};

pub async fn systemctl(profile: &Profile, action: &str) -> Result<String> {
    validate_ssh(&profile.ssh_host, &profile.ssh_service)?;
    let ssh = if cfg!(windows) {
        PathBuf::from(
            std::env::var_os("SystemRoot").ok_or("Windows system directory is unavailable.")?,
        )
        .join("System32/OpenSSH/ssh.exe")
    } else {
        PathBuf::from("/usr/bin/ssh")
    };
    if !ssh.is_file() {
        return Err("OpenSSH Client is required for remote lifecycle controls.".into());
    }
    let mut process = rustforge_process::command(&ssh);
    process.kill_on_drop(true).args([
        "-T",
        "-o",
        "BatchMode=yes",
        "-o",
        "StrictHostKeyChecking=yes",
        "-o",
        "ConnectTimeout=8",
        "--",
        &profile.ssh_host,
    ]);
    if action != "is-active" {
        process.args(["sudo", "-n"]);
    }
    let output = timeout(
        Duration::from_secs(45),
        process
            .args(["systemctl", action, &profile.ssh_service])
            .output(),
    )
    .await
    .map_err(|_| "The OpenSSH operation timed out.")?
    .map_err(error)?;
    let result = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if output.status.success()
        || (action == "is-active"
            && matches!(
                result.as_str(),
                "inactive" | "failed" | "activating" | "deactivating" | "reloading"
            ))
    {
        return Ok(result);
    }
    let detail = String::from_utf8_lossy(&output.stderr);
    Err(format!(
        "SSH lifecycle request failed: {}",
        detail.trim().chars().take(500).collect::<String>()
    ))
}

pub async fn lifecycle(
    handle: &AppHandle,
    profile: &Profile,
    action: &str,
    countdown: u64,
) -> Result<String> {
    if !matches!(action, "start" | "stop" | "restart")
        || profile.mode != "rcon"
        || profile.ssh_host.is_empty()
    {
        return Err("Remote lifecycle controls require an SSH host and systemd service.".into());
    }
    let state = handle.state::<App>();
    server::reserve_operation(
        &state,
        profile,
        match action {
            "start" => "Starting",
            "stop" => "Stopping",
            _ => "Restarting",
        },
        false,
        None,
    )?;
    let result = async {
        if action != "start" && systemctl(profile, "is-active").await? == "active" {
            if countdown > 0 {
                let countdown = countdown.min(120);
                if rcon(
                    handle,
                    profile,
                    format!("say Server restarting in {countdown} seconds"),
                )
                .await
                .is_ok()
                {
                    sleep(Duration::from_secs(countdown)).await;
                }
            }
            if let Err(error) = rcon(handle, profile, "server.save".into()).await {
                crate::state::logger(handle, &profile.id)(
                    "error",
                    &format!("Remote world save request failed: {error}"),
                );
            }
        }
        systemctl(profile, action).await?;
        state.invalidate_connection(&profile.id);
        Ok(format!("Remote service {action} completed."))
    }
    .await;
    server::finished(&state, &profile.id);
    result
}
