use crate::{
    branches::{tokens, Token},
    RUST_APP_ID,
};
use rustforge_core::{error, Result};
use std::{fs, path::Path};

pub fn installed_build(root: &Path, branch: &str) -> Result<u64> {
    let manifest = fs::read_to_string(
        root.join(format!("steamapps/appmanifest_{RUST_APP_ID}.acf")),
    )
    .map_err(|err| format!("Could not read the Rust Dedicated Server Steam manifest: {err}"))?;
    let mut stream = tokens(&manifest);
    if stream.next() != Some(Token::Text("AppState".into())) || stream.next() != Some(Token::Open) {
        return Err("Invalid Rust Dedicated Server Steam manifest.".into());
    }
    let mut sections = Vec::new();
    let mut app_id = None;
    let mut flags = None;
    let mut build = None;
    let mut target = None;
    let mut mounted_branch = String::from("public");
    loop {
        let key = match stream.next() {
            Some(Token::Text(key)) => key,
            Some(Token::Close) if sections.pop().is_some() => continue,
            Some(Token::Close) => break,
            _ => return Err("Incomplete Rust Dedicated Server Steam manifest.".into()),
        };
        match stream.next() {
            Some(Token::Open) => sections.push(key),
            Some(Token::Text(value)) if sections.is_empty() => match key.as_str() {
                "appid" => app_id = Some(value),
                "StateFlags" => flags = value.parse::<u32>().ok(),
                "buildid" => build = value.parse::<u64>().ok(),
                "TargetBuildID" => target = value.parse::<u64>().ok(),
                _ => {}
            },
            Some(Token::Text(value)) => {
                if sections.len() == 1 && sections[0] == "MountedConfig" && key == "BetaKey" {
                    mounted_branch = value;
                }
            }
            _ => {
                return Err(error(
                    "Invalid field in the Rust Dedicated Server Steam manifest.",
                ))
            }
        }
    }
    let build = build
        .filter(|number| *number > 0)
        .ok_or("Steam has no installed Rust build.")?;
    if app_id.as_deref() != Some(RUST_APP_ID)
        || flags != Some(4)
        || target.is_some_and(|number| number > 0 && number != build)
    {
        return Err("Steam has not finished committing the Rust Dedicated Server build.".into());
    }
    if !mounted_branch.eq_ignore_ascii_case(branch) {
        return Err(format!(
            "Steam mounted branch {mounted_branch}; the profile requires {branch}."
        ));
    }
    Ok(build)
}
