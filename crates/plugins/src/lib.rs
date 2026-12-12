use rustforge_api::fetch;
use rustforge_core::{error, Result};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct Framework {
    pub id: &'static str,
    pub name: &'static str,
}

const FRAMEWORKS: [Framework; 3] = [
    Framework {
        id: "vanilla",
        name: "Vanilla",
    },
    Framework {
        id: "oxide",
        name: "uMod / Oxide",
    },
    Framework {
        id: "carbon",
        name: "Carbon",
    },
];

fn release(framework: &str, branch: &str) -> Option<(&'static str, &'static str)> {
    match (framework, branch) {
        ("oxide", "public") => Some(("OxideMod/Oxide.Rust/releases/latest", "Oxide.Rust.zip")),
        ("carbon", "public") => Some((
            "CarbonCommunity/Carbon/releases/tags/production_build",
            "Carbon.Windows.Release.zip",
        )),
        ("carbon", "staging") => Some((
            "CarbonCommunity/Carbon/releases/tags/rustbeta_staging_build",
            "Carbon.Windows.Debug.zip",
        )),
        _ => None,
    }
}

pub fn supports(framework: &str, branch: &str) -> bool {
    framework == "vanilla" || (cfg!(windows) && release(framework, branch).is_some())
}

pub fn framework_options() -> &'static [Framework] {
    &FRAMEWORKS
}

pub async fn download(
    framework: &str,
    branch: &str,
    client: &reqwest::Client,
) -> Result<Option<Vec<u8>>> {
    if framework == "vanilla" {
        return Ok(None);
    }
    if !supports(framework, branch) {
        return Err("No built-in framework distribution supports this branch. Choose Vanilla or install a compatible package manually.".into());
    }
    let (api_path, archive) = release(framework, branch).ok_or("Missing framework release.")?;
    let metadata = fetch(
        client,
        &format!("https://api.github.com/repos/{api_path}"),
        2 * 1024 * 1024,
    )
    .await?;
    let metadata: Value = serde_json::from_slice(&metadata).map_err(error)?;
    let url = metadata["assets"]
        .as_array()
        .and_then(|assets| assets.iter().find(|asset| asset["name"] == archive))
        .and_then(|asset| asset["browser_download_url"].as_str())
        .ok_or("Framework release lacks the expected Windows archive.")?;
    if !url.starts_with("https://github.com/") {
        return Err("Unexpected framework download URL.".into());
    }
    Ok(Some(fetch(client, url, 128 * 1024 * 1024).await?))
}
pub mod catalog;
