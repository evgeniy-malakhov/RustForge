use rustforge_core::{error, Result};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};

const UMOD: &str = "https://umod.org/plugins/";
const REMOD: &[&str] = &[
    "RTeleportation",
    "FlyingCarpet",
    "ElectroLock",
    "NoDecay",
    "Waypoints",
    "HumanNPC",
    "MyMiniCopter",
    "SignArtist",
    "Telekinesis",
    "NextGenPVE",
    "PlayerAdministration",
    "Tides",
    "RecycleCost",
    "Cornucopia",
    "RoadFinder",
    "LootProtect",
    "BikeClaim",
    "Stumped",
];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Plugin {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub latest_release_version: String,
    pub page_url: String,
    pub icon_url: Option<String>,
    pub script_name: String,
    #[serde(skip_serializing)]
    download_url: String,
    #[serde(skip_serializing)]
    games_detail: Vec<Game>,
}

#[derive(Deserialize)]
struct Game {
    slug: String,
}

#[derive(Serialize, Deserialize)]
pub struct Catalog {
    pub data: Vec<Plugin>,
    pub current_page: u32,
    pub last_page: u32,
}

fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(20))
        .user_agent("RustForge/0.1")
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 4
                || !matches!(
                    attempt.url().host_str(),
                    Some("umod.org" | "assets.umod.org")
                )
            {
                attempt.error("Unexpected uMod download redirect")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(error)
}

fn compatible(plugin: &Plugin) -> bool {
    plugin
        .games_detail
        .iter()
        .any(|game| matches!(game.slug.as_str(), "rust" | "universal"))
}

fn prepare_umod(plugin: &mut Plugin) {
    plugin.page_url = format!("{UMOD}{}", plugin.slug);
    plugin.icon_url = plugin.icon_url.take().filter(|value| {
        reqwest::Url::parse(value).is_ok_and(|url| {
            url.scheme() == "https"
                && url.host_str() == Some("assets.umod.org")
                && url.username().is_empty()
                && url.password().is_none()
                && url.port().is_none()
                && url.path().starts_with("/images/icons/plugin/")
        })
    });
    plugin.script_name = reqwest::Url::parse(&plugin.download_url)
        .ok()
        .and_then(|url| {
            url.path()
                .rsplit('/')
                .next()?
                .strip_suffix(".cs")
                .and_then(|name| stem(name).ok())
                .map(str::to_owned)
        })
        .unwrap_or_default();
}

pub fn stem(input: &str) -> Result<&str> {
    if input.is_empty()
        || input.len() > 96
        || !input
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return Err("Invalid plugin file name.".into());
    }
    Ok(input)
}

pub async fn search(query: &str, page: u32) -> Result<Catalog> {
    let mut url = reqwest::Url::parse(&format!("{UMOD}search.json")).map_err(error)?;
    let query: String = query.trim().chars().take(120).collect();
    url.query_pairs_mut()
        .append_pair("query", &query)
        .append_pair("page", &page.clamp(1, 250).to_string())
        .append_pair("categories[]", "rust")
        .append_pair("categories[]", "universal");
    let client = client()?;
    let mut catalog: Catalog =
        serde_json::from_slice(&rustforge_api::fetch(&client, url.as_str(), 512 * 1024).await?)
            .map_err(error)?;
    catalog.data.retain(compatible);
    for plugin in &mut catalog.data {
        prepare_umod(plugin);
    }
    let exact = query
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase();
    if catalog.current_page == 1 && query.is_ascii() && stem(&exact).is_ok() {
        if let Some(index) = catalog.data.iter().position(|plugin| plugin.slug == exact) {
            let plugin = catalog.data.remove(index);
            catalog.data.insert(0, plugin);
        } else if let Ok(plugin) = umod_plugin(&client, &exact).await {
            catalog.data.insert(0, plugin);
        }
    }
    Ok(catalog)
}

async fn umod_plugin(client: &reqwest::Client, slug: &str) -> Result<Plugin> {
    stem(slug)?;
    let mut plugin: Plugin = serde_json::from_slice(
        &rustforge_api::fetch(client, &format!("{UMOD}{slug}.json"), 256 * 1024).await?,
    )
    .map_err(error)?;
    if plugin.slug != slug || !compatible(&plugin) {
        return Err("The catalog entry is not a Rust plugin.".into());
    }
    prepare_umod(&mut plugin);
    Ok(plugin)
}

pub async fn details(slug: &str) -> Result<Plugin> {
    umod_plugin(&client()?, slug).await
}

pub async fn source(slug: &str) -> Result<(String, Plugin, Vec<u8>)> {
    let client = client()?;
    let plugin = umod_plugin(&client, slug).await?;
    let url = reqwest::Url::parse(&plugin.download_url).map_err(error)?;
    if url.scheme() != "https"
        || url.host_str() != Some("umod.org")
        || !url.path().starts_with("/plugins/")
    {
        return Err("uMod returned an unsupported download URL.".into());
    }
    let name = Path::new(url.path())
        .file_stem()
        .and_then(|file| file.to_str())
        .ok_or("Invalid plugin file name.")?;
    if !url.path().ends_with(".cs") {
        return Err("Only single-file C# plugins are supported.".into());
    }
    let name = stem(name)?.to_owned();
    let bytes = rustforge_api::fetch(&client, url.as_str(), 4 * 1024 * 1024).await?;
    validate_script(&bytes)?;
    Ok((name, plugin, bytes))
}

pub fn validate_script(bytes: &[u8]) -> Result<()> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("Plugins are limited to 4 MiB.".into());
    }
    let text = std::str::from_utf8(bytes)
        .map_err(error)?
        .trim_start_matches('\u{feff}')
        .trim_start();
    if text.starts_with('<') || !text.contains("class ") || !text.contains("[Info") {
        return Err("The download is not a supported C# plugin.".into());
    }
    Ok(())
}

pub async fn github_script(input: &str) -> Result<(String, Vec<u8>)> {
    let url = reqwest::Url::parse(input).map_err(error)?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Use an HTTPS link to a public GitHub C# file.".into());
    }
    let path = if url.host_str() == Some("github.com") {
        let parts: Vec<_> = url.path().trim_start_matches('/').split('/').collect();
        if parts.len() < 5 || parts[2] != "blob" {
            return Err("Use a GitHub file link, including the .cs file name.".into());
        }
        format!("/{}/{}/{}", parts[0], parts[1], parts[3..].join("/"))
    } else if url.host_str() == Some("raw.githubusercontent.com") {
        url.path().to_owned()
    } else {
        return Err("Use an HTTPS link to a public GitHub C# file.".into());
    };
    let name = path
        .rsplit('/')
        .next()
        .and_then(|file| file.strip_suffix(".cs"))
        .ok_or("Only single-file C# plugins are supported.")?;
    let name = stem(name)?.to_owned();
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(error)?;
    let bytes = rustforge_api::fetch(
        &client,
        &format!("https://raw.githubusercontent.com{path}"),
        4 * 1024 * 1024,
    )
    .await?;
    validate_script(&bytes)?;
    Ok((name, bytes))
}

async fn github_json(path: &str) -> Result<serde_json::Value> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(20))
        .user_agent("RustForge/0.1")
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(error)?;
    serde_json::from_slice(
        &rustforge_api::fetch(
            &client,
            &format!("https://api.github.com/{path}"),
            3 * 1024 * 1024,
        )
        .await?,
    )
    .map_err(error)
}

pub async fn remod_search(query: &str, page: u32) -> Result<Catalog> {
    let repos = github_json("orgs/Remod-org/repos?per_page=100").await?;
    let query = query.to_lowercase();
    let mut plugins = Vec::new();
    for repo in repos
        .as_array()
        .ok_or("Unexpected ReMod catalog response.")?
    {
        let name = repo["name"].as_str().unwrap_or_default();
        let description = repo["description"].as_str().unwrap_or_default();
        if !REMOD.contains(&name)
            || !(name.to_lowercase().contains(&query)
                || description.to_lowercase().contains(&query))
        {
            continue;
        }
        plugins.push(Plugin {
            slug: name.into(),
            title: name.into(),
            description: description.into(),
            author: "ReMod".into(),
            page_url: format!("https://github.com/Remod-org/{name}"),
            ..Plugin::default()
        });
    }
    plugins.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    let last_page = plugins.len().div_ceil(12).max(1) as u32;
    let current_page = page.clamp(1, last_page);
    Ok(Catalog {
        data: plugins
            .into_iter()
            .skip((current_page as usize - 1) * 12)
            .take(12)
            .collect(),
        current_page,
        last_page,
    })
}

pub async fn remod_source(slug: &str) -> Result<(String, Vec<u8>)> {
    if !REMOD.contains(&slug) {
        return Err("Unknown ReMod plugin.".into());
    }
    let repo = github_json(&format!("repos/Remod-org/{slug}")).await?;
    let branch = stem(repo["default_branch"].as_str().unwrap_or_default())?;
    let tree = github_json(&format!(
        "repos/Remod-org/{slug}/git/trees/{branch}?recursive=1"
    ))
    .await?;
    let filename = format!("{slug}.cs");
    let path = tree["tree"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["path"].as_str())
        .filter(|path| {
            path.rsplit('/')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case(&filename))
        })
        .min_by_key(|path| path.matches('/').count())
        .ok_or("This repository does not publish a single matching C# plugin.")?;
    github_script(&format!(
        "https://raw.githubusercontent.com/Remod-org/{slug}/{branch}/{path}"
    ))
    .await
}
