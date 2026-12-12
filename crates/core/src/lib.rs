use serde::{Deserialize, Serialize};
use std::{net::Ipv4Addr, path::PathBuf};

pub type Result<T> = std::result::Result<T, String>;

pub fn error(err: impl std::fmt::Display) -> String {
    err.to_string()
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub mode: String,
    pub root: PathBuf,
    pub identity: String,
    pub branch: String,
    #[serde(default)]
    pub branch_password_for: Option<String>,
    pub framework: String,
    pub steamcmd: PathBuf,
    pub game_port: u16,
    pub query_port: u16,
    #[serde(default)]
    pub bind_ip: Option<Ipv4Addr>,
    pub rcon_endpoint: String,
    pub panel_url: String,
    #[serde(default)]
    pub panel_ca: String,
    pub max_players: u16,
    pub world_size: u16,
    pub seed: u32,
    pub map_url: String,
    #[serde(default)]
    pub map_preset: String,
    #[serde(default)]
    pub ssh_host: String,
    #[serde(default)]
    pub ssh_service: String,
    #[serde(default)]
    pub recover_after_crash: bool,
    #[serde(default)]
    pub collect_activity: bool,
    pub group: String,
}

impl Profile {
    pub fn local(&self) -> Result<()> {
        (self.mode == "local")
            .then_some(())
            .ok_or("Select a local instance.".into())
    }

    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() || self.name.chars().any(char::is_control) {
            return Err("Enter a server name without control characters.".into());
        }
        if !matches!(self.mode.as_str(), "local" | "rcon" | "panel") {
            return Err("Unknown instance type.".into());
        }
        if self.mode == "local" {
            if !self.root.is_absolute() || self.root.parent().is_none() {
                return Err("Choose an absolute, dedicated server folder.".into());
            }
            slug(&self.identity)?;
            slug(&self.branch)?;
            if !matches!(self.map_preset.as_str(), "" | "standard" | "sparse") {
                return Err("Choose a supported procedural preset.".into());
            }
            if !matches!(self.framework.as_str(), "vanilla" | "oxide" | "carbon") {
                return Err("Unknown mod framework.".into());
            }
            if !(1000..=6000).contains(&self.world_size)
                || self.max_players == 0
                || self.seed > i32::MAX as u32
                || self.game_port == 0
                || self.query_port == 0
                || self.game_port == self.query_port
            {
                return Err(
                    "Check world size, seed, player limit and distinct game/query ports.".into(),
                );
            }
            if !self.map_url.is_empty() {
                let url = url::Url::parse(&self.map_url).map_err(error)?;
                if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
                    return Err("Enter an HTTP(S) custom map URL.".into());
                }
            }
        }
        if self.mode == "panel" {
            origin(&self.panel_url, &["https"])?;
            if self.panel_ca.len() > 64 * 1024 {
                return Err("The trusted PEM certificate must be at most 64 KiB.".into());
            }
        } else {
            let url = origin(&self.rcon_endpoint, &["ws", "wss"])?;
            if self.mode == "local"
                && (!matches!(url.host_str(), Some("127.0.0.1" | "localhost"))
                    || url.port().is_none())
            {
                return Err("Local WebRCON requires a loopback address and explicit port.".into());
            }
            if self.mode == "rcon" {
                match (self.ssh_host.is_empty(), self.ssh_service.is_empty()) {
                    (true, true) => {}
                    (false, false) => {
                        validate_ssh(&self.ssh_host, &self.ssh_service)?;
                    }
                    _ => {
                        return Err(
                            "Set both the SSH destination and systemd unit, or leave both blank."
                                .into(),
                        )
                    }
                }
                if !self.map_url.is_empty() {
                    let url = url::Url::parse(&self.map_url).map_err(error)?;
                    if url.scheme() != "https"
                        || url.host().is_none()
                        || !url.username().is_empty()
                        || url.password().is_some()
                    {
                        return Err("Enter an HTTPS URL for the remote map file.".into());
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn validate_ssh(host: &str, service: &str) -> Result<()> {
    fn valid(value: &str) -> bool {
        !value.is_empty()
            && value.len() <= 120
            && value.as_bytes()[0].is_ascii_alphanumeric()
            && value
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || b".-_".contains(&ch))
    }
    let destination = match host.split_once('@') {
        Some((user, hostname)) => valid(user) && valid(hostname),
        None => valid(host),
    };
    let unit = service
        .strip_suffix(".service")
        .is_some_and(|name| match name.split_once('@') {
            Some((template, instance)) => valid(template) && valid(instance),
            None => valid(name),
        });
    if !destination || !unit {
        return Err("Use an OpenSSH host alias or user@host and an explicit .service unit.".into());
    }
    Ok(())
}

pub fn origin(value: &str, schemes: &[&str]) -> Result<url::Url> {
    let url = url::Url::parse(value).map_err(error)?;
    if !schemes.contains(&url.scheme())
        || url.host().is_none()
        || url.path() != "/"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(format!(
            "Enter a {} origin without credentials, path or query.",
            schemes.join("/")
        ));
    }
    Ok(url)
}

pub fn slug(value: &str) -> Result<&str> {
    if value.is_empty()
        || value.len() > 120
        || !value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
    {
        return Err("Use letters, numbers, underscores and dashes.".into());
    }
    Ok(value)
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
