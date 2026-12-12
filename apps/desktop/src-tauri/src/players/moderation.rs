use super::{database, store};
use crate::state::{logger, rcon, App};
use rusqlite::{params, OptionalExtension};
use rustforge_core::{error, now, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State};

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct Action {
    steam: String,
    operation: String,
    argument: String,
    reason: String,
    actor: String,
    duration: String,
    amount: u32,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct Item {
    name: String,
    amount: u32,
}

fn word(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'.' | b'_' | b'-'))
}

fn safe_text(value: &str, limit: usize) -> bool {
    value.chars().count() <= limit
        && !value
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '"' | '\\' | ';'))
}

fn duration(raw: &str) -> Result<Option<u64>> {
    if raw.is_empty() {
        return Ok(None);
    }
    let mut sum = 0_u64;
    let mut digits = None::<u64>;
    for ch in raw.bytes() {
        if ch.is_ascii_digit() {
            digits = Some(
                digits
                    .unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(u64::from(ch - b'0')),
            );
            continue;
        }
        let multiplier = match ch {
            b's' => 1,
            b'm' => 60,
            b'h' => 3600,
            b'd' => 86400,
            b'M' => 2592000,
            _ => return Err("Use a duration such as 7d or 2h30m.".into()),
        };
        sum = sum.saturating_add(
            digits
                .take()
                .ok_or("Use a duration such as 7d or 2h30m.")?
                .saturating_mul(multiplier),
        );
    }
    if digits.is_some() || sum == 0 || sum > 315_360_000 {
        return Err("Use a duration between one second and ten years.".into());
    }
    Ok(Some(sum))
}

#[tauri::command]
pub(crate) async fn moderation_action(
    handle: AppHandle,
    id: String,
    action: Action,
) -> Result<String> {
    let app = handle.state::<App>();
    let profile = app.workspace.profile(&id)?;
    if profile.mode == "panel" {
        return Err("Use the RSM Web moderation endpoints for this instance.".into());
    }
    let Action {
        steam,
        operation,
        argument,
        reason,
        actor,
        duration: span,
        amount,
    } = action;
    if !store::steam(&steam) {
        return Err("Enter a 17-digit Steam ID.".into());
    }
    if !safe_text(&reason, 180) || !safe_text(&actor, 80) {
        return Err("Remove quotes, semicolons and backslashes from the reason.".into());
    }
    let seconds = duration(&span)?;
    if seconds.is_some() && operation != "banid" && operation != "mute" {
        return Err("A duration applies only to a ban or mute.".into());
    }
    let at = now() as i64;
    let expires = seconds.map(|value| at + value as i64);
    let actor = if actor.trim().is_empty() {
        "RustForge"
    } else {
        actor.trim()
    };
    let commands = match operation.as_str() {
        "banid" => {
            let reason = if reason.is_empty() {
                "Banned by an operator"
            } else {
                &reason
            };
            vec![format!(
                "banid {steam} \"{steam}\" \"{reason}\"{}",
                seconds.map_or(String::new(), |n| format!(" {n}s"))
            )]
        }
        "kick" => vec![format!("kick {steam} \"{reason}\"")],
        "unban" | "ownerid" | "removeowner" | "moderatorid" | "removemoderator" => {
            vec![format!("{operation} {steam}")]
        }
        "mute" | "unmute"
            if seconds.is_some() || profile.framework != "vanilla" || profile.mode == "rcon" =>
        {
            let until = if operation == "unmute" {
                -1
            } else {
                expires.unwrap_or_default() as i64
            };
            vec![format!("rustforge.player.mute {steam} {until}")]
        }
        "mute" | "unmute" => vec![format!("{operation} {steam}")],
        "teleport" if store::steam(&argument) && argument != steam => {
            let cmd = if profile.framework == "vanilla" && profile.mode == "local" {
                "teleport"
            } else {
                "rustforge.player.teleport"
            };
            vec![format!("{cmd} {steam} {argument}")]
        }
        "give" if word(&argument) && (1..=10000).contains(&amount) => {
            vec![format!("inventory.giveto {steam} {argument} {amount}")]
        }
        "loadout" if safe_text(&argument, 64) => {
            let saved: Option<String> = app
                .players
                .lock()
                .map_err(error)?
                .query_row(
                    "SELECT data FROM loadout WHERE instance=?1 AND name=?2",
                    params![id, argument],
                    |row| row.get(0),
                )
                .optional()
                .map_err(error)?;
            let items: Vec<Item> =
                serde_json::from_str(&saved.ok_or("Loadout not found.")?).map_err(error)?;
            items
                .into_iter()
                .map(|item| format!("inventory.giveto {steam} {} {}", item.name, item.amount))
                .collect()
        }
        "demo.record" | "demo.stop" => vec![format!("{operation} {steam}")],
        "oxide.grant" | "oxide.revoke" if word(&argument) => {
            vec![format!("{operation} user {steam} {argument}")]
        }
        "oxide.usergroup add" | "oxide.usergroup remove" if word(&argument) => {
            vec![format!("{operation} {steam} {argument}")]
        }
        _ => return Err("Check the action and its arguments.".into()),
    };
    if commands.is_empty() {
        return Err("This loadout has no items.".into());
    }
    if matches!(
        operation.as_str(),
        "give" | "loadout" | "teleport" | "demo.record" | "demo.stop"
    ) {
        let response = rcon(&handle, &profile, "playerlist".into()).await?;
        let players: Vec<Value> = serde_json::from_str(&response).map_err(error)?;
        let online = |id: &str| players.iter().any(|player| store::player_id(player) == id);
        if !online(&steam) || (operation == "teleport" && !online(&argument)) {
            return Err("Every player involved must be online.".into());
        }
    }
    let mut replies = Vec::new();
    for command in commands {
        let needs_ack = command.starts_with("rustforge.");
        match rcon(&handle, &profile, command).await.and_then(|reply| {
            let lower = reply.to_ascii_lowercase();
            if needs_ack && reply.trim() != "OK" {
                Err(if reply.is_empty() {
                    "The server did not confirm the action. Check the telemetry plugin.".into()
                } else {
                    reply
                })
            } else if [
                "error:",
                "unknown command",
                "not found",
                "couldn't find",
                "no matching",
                "invalid item",
                "not online",
            ]
            .iter()
            .any(|phrase| lower.contains(phrase))
            {
                Err(reply)
            } else {
                Ok(reply)
            }
        }) {
            Ok(reply) => replies.push(reply),
            Err(err) => {
                let _ = store::event(
                    &*app.players.lock().map_err(error)?,
                    &id,
                    &json!({"kind":"moderation","steam":steam,
                    "action":operation,"actor":actor,"text":reason,"error":err,"completed":replies.len()}),
                );
                return Err(if replies.is_empty() {
                    err
                } else {
                    format!(
                        "{} items delivered before the action failed: {err}",
                        replies.len()
                    )
                });
            }
        }
    }
    {
        let mut db = app.players.lock().map_err(error)?;
        let tx = db.transaction().map_err(error)?;
        if let Some(kind) = match operation.as_str() {
            "banid" | "unban" => Some("ban"),
            "mute" | "unmute" => Some("mute"),
            _ => None,
        } {
            tx.execute("UPDATE sanction SET ended=?4 WHERE instance=?1 AND steam=?2 AND kind=?3 AND ended IS NULL",
                params![id,steam,kind,at]).map_err(error)?;
            if operation == "mute" || operation == "banid" {
                tx.execute("INSERT INTO sanction(instance,steam,kind,at,expires,actor,reason) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    params![id,steam,kind,at,expires,actor,reason]).map_err(error)?;
            }
        }
        store::event(
            &tx,
            &id,
            &json!({"kind":"moderation","steam":steam,"action":operation,"actor":actor,
            "text":reason,"expires":expires,"argument":argument,"at":at}),
        )?;
        tx.commit().map_err(error)?;
    }
    if matches!(
        operation.as_str(),
        "banid" | "unban" | "ownerid" | "removeowner" | "moderatorid" | "removemoderator"
    ) {
        if let Err(err) = rcon(&handle, &profile, "server.writecfg".into()).await {
            return Err(format!("Action sent, but server.writecfg failed: {err}"));
        }
    }
    logger(&handle, &id)("command", &format!("{operation} · {steam}"));
    Ok(replies
        .into_iter()
        .filter(|reply| !reply.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n"))
}

#[tauri::command]
pub(crate) async fn moderation_history(
    app: State<'_, App>,
    id: String,
    active: bool,
    staff: bool,
    offset: Option<u32>,
) -> Result<Value> {
    app.workspace.profile(&id)?;
    database(app,move|db|{
        if active {
            let mut stmt=db.prepare("SELECT steam,kind,at,expires,actor,reason FROM (
                SELECT steam,kind,at,expires,actor,reason FROM sanction
                WHERE instance=?1 AND ended IS NULL AND (expires IS NULL OR expires>?2)
                UNION ALL
                SELECT b.steam,'ban',0,b.expires,'Server',b.reason FROM native_ban b
                WHERE b.instance=?1 AND (b.expires IS NULL OR b.expires>?2)
                AND NOT EXISTS(SELECT 1 FROM sanction s WHERE s.instance=b.instance AND s.steam=b.steam AND s.kind='ban'
                    AND s.ended IS NULL AND (s.expires IS NULL OR s.expires>?2))
                ) ORDER BY at DESC,steam LIMIT 201 OFFSET ?3").map_err(error)?;
            let rows=stmt.query_map(params![id,now() as i64,offset.unwrap_or_default()],|r|Ok(json!({"steam":r.get::<_,String>(0)?,
                "action":r.get::<_,String>(1)?,"at":r.get::<_,i64>(2)?,"expires":r.get::<_,Option<i64>>(3)?,
                "actor":r.get::<_,String>(4)?,"text":r.get::<_,String>(5)?})))
                .map_err(error)?.collect::<std::result::Result<Vec<_>,_>>().map_err(error)?;
            return Ok(json!(rows));
        }
        let mut stmt=db.prepare("SELECT data FROM event WHERE instance=?1 AND
            ((?2 AND (kind='staff' OR (kind='moderation' AND json_extract(data,'$.action') IN ('ownerid','removeowner','moderatorid','removemoderator'))))
             OR (NOT ?2 AND kind='moderation')) ORDER BY id DESC LIMIT 201 OFFSET ?3").map_err(error)?;
        let rows=stmt.query_map(params![id,staff,offset.unwrap_or_default()],|r|Ok(serde_json::from_str::<Value>(&r.get::<_,String>(0)?).unwrap_or_default()))
            .map_err(error)?.collect::<std::result::Result<Vec<_>,_>>().map_err(error)?;
        Ok(json!(rows))
    }).await
}

#[tauri::command]
pub(crate) async fn player_loadouts(app: State<'_, App>, id: String) -> Result<Vec<String>> {
    app.workspace.profile(&id)?;
    database(app, move |db| {
        let mut stmt = db
            .prepare("SELECT name FROM loadout WHERE instance=?1 ORDER BY name")
            .map_err(error)?;
        let rows = stmt
            .query_map([id], |row| row.get(0))
            .map_err(error)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(error)?;
        Ok(rows)
    })
    .await
}

#[tauri::command]
pub(crate) fn save_loadout(
    app: State<'_, App>,
    id: String,
    name: String,
    items: Vec<Item>,
) -> Result<()> {
    app.workspace.profile(&id)?;
    if name.trim().is_empty()
        || !safe_text(&name, 64)
        || items.is_empty()
        || items.len() > 30
        || items
            .iter()
            .any(|i| !word(&i.name) || !(1..=10000).contains(&i.amount))
    {
        return Err(
            "Enter a loadout name and up to 30 valid item short names and quantities.".into(),
        );
    }
    let data = serde_json::to_string(&items).map_err(error)?;
    app.players
        .lock()
        .map_err(error)?
        .execute(
            "INSERT INTO loadout VALUES(?1,?2,?3)
        ON CONFLICT(instance,name) DO UPDATE SET data=excluded.data",
            params![id, name.trim(), data],
        )
        .map_err(error)?;
    Ok(())
}
