use rusqlite::{functions::FunctionFlags, params, Connection, OptionalExtension};
use rustforge_core::{error, now, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

pub const CHAT_TTL: u64 = 14 * 86_400;
const IP_TTL: u64 = 30 * 86_400;

pub fn open(path: &Path) -> Result<Connection> {
    let db = Connection::open(path).map_err(error)?;
    db.execute_batch(include_str!("schema.sql"))
        .map_err(error)?;
    let stamps: i64 = db
        .query_row(
            "SELECT count(*) FROM pragma_table_info('player') WHERE name='ip_seen'",
            [],
            |row| row.get(0),
        )
        .map_err(error)?;
    if stamps == 0 {
        db.execute_batch(
            "ALTER TABLE player ADD COLUMN ip_seen INTEGER NOT NULL DEFAULT 0;
        UPDATE player SET ip_seen=last_seen WHERE ip<>'';",
        )
        .map_err(error)?;
    }
    db.execute_batch("UPDATE session SET ended=max(started,coalesce((SELECT last_seen FROM player
        WHERE player.instance=session.instance AND player.steam=session.steam),started)) WHERE ended IS NULL;
        UPDATE player SET phase='offline' WHERE phase<>'offline';").map_err(error)?;
    prune(&db)?;
    Ok(db)
}

pub fn prune(db: &Connection) -> Result<()> {
    let at = now();
    db.execute(
        "UPDATE player SET ip='',ip_seen=0 WHERE ip<>'' AND ip_seen<?1",
        [at.saturating_sub(IP_TTL) as i64],
    )
    .map_err(error)?;
    db.execute(
        "DELETE FROM event WHERE kind='chat' AND at<?1",
        [at.saturating_sub(CHAT_TTL) as i64],
    )
    .map_err(error)?;
    Ok(())
}

pub fn gap(db: &Connection, instance: &str) -> Result<Option<i64>> {
    db.query_row(
        "SELECT detected FROM telemetry_gap WHERE instance=?1",
        [instance],
        |row| row.get(0),
    )
    .optional()
    .map_err(error)
}

pub fn stale(db: &mut Connection, instance: &str, now: i64) -> Result<()> {
    let tx = db.transaction().map_err(error)?;
    tx.execute("UPDATE session SET ended=max(started,(SELECT last_seen FROM player WHERE player.instance=session.instance
        AND player.steam=session.steam)) WHERE instance=?1 AND ended IS NULL AND steam IN
        (SELECT steam FROM player WHERE instance=?1 AND phase='online' AND last_seen<=?2)", params![instance,now]).map_err(error)?;
    tx.execute("UPDATE player SET phase='offline' WHERE instance=?1 AND phase<>'offline' AND last_seen<=?2",params![instance,now]).map_err(error)?;
    tx.commit().map_err(error)
}

pub fn steam(value: &str) -> bool {
    value.len() == 17 && value.starts_with("76561") && value.bytes().all(|b| b.is_ascii_digit())
}

fn text<'a>(value: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .find_map(|key| value[*key].as_str())
        .unwrap_or("")
}

pub fn player_id(value: &Value) -> String {
    [
        "SteamID", "SteamId", "steamId", "steamid", "UserID", "userId", "userid",
    ]
    .iter()
    .find_map(|key| {
        value[*key]
            .as_str()
            .map(str::to_owned)
            .or_else(|| value[*key].as_i64().map(|n| n.to_string()))
    })
    .unwrap_or_default()
}

pub fn sync_online(db: &mut Connection, instance: &str, rows: &[Value]) -> Result<()> {
    let at = now() as i64;
    let tx = db.transaction().map_err(error)?;
    let mut online = Vec::with_capacity(rows.len());
    for value in rows {
        let id = player_id(value);
        if !steam(&id) {
            continue;
        }
        online.push(id.clone());
        let name: String = text(value, &["DisplayName", "Name", "displayName"])
            .chars()
            .take(150)
            .collect();
        let ip = text(value, &["Address", "IP", "IpAddress"]);
        let ping = value["Ping"].as_i64();
        let connected = value["ConnectedSeconds"]
            .as_i64()
            .unwrap_or_default()
            .clamp(0, at);
        tx.execute(
            "INSERT INTO player(instance,steam,name,ip,ip_seen,first_seen,last_seen,ping,phase)
             VALUES (?1,?2,?3,?4,CASE WHEN ?4<>'' THEN ?5 ELSE 0 END,?5,?5,?6,'online')
             ON CONFLICT(instance,steam) DO UPDATE SET
             name=coalesce(nullif(excluded.name,''),name), ip=coalesce(nullif(excluded.ip,''),ip), ip_seen=max(ip_seen,excluded.ip_seen),
             last_seen=excluded.last_seen, ping=excluded.ping, phase='online'",
            params![instance, id, name, ip, at, ping],
        )
        .map_err(error)?;
        tx.execute(
            "INSERT OR IGNORE INTO session(instance,steam,started) SELECT ?1,?2,max(?3,coalesce(max(ended),?3))
             FROM session WHERE instance=?1 AND steam=?2",
            params![instance, id, at.saturating_sub(connected)],
        )
        .map_err(error)?;
    }
    tx.execute(
        "UPDATE session SET ended=(SELECT last_seen FROM player
        WHERE player.instance=session.instance AND player.steam=session.steam)
        WHERE instance=?1 AND ended IS NULL AND steam IN
        (SELECT steam FROM player WHERE instance=?1 AND phase='online' AND steam NOT IN (SELECT value FROM json_each(?2)))",
        params![instance, json!(online).to_string()],
    )
    .map_err(error)?;
    tx.execute(
        "UPDATE player SET phase='offline' WHERE instance=?1 AND phase='online' AND steam NOT IN (SELECT value FROM json_each(?2))",
        params![instance, json!(online).to_string()],
    )
    .map_err(error)?;
    tx.execute("UPDATE player SET phase='offline' WHERE instance=?1 AND phase IN ('queue','loading') AND last_seen<?2",
        params![instance, at.saturating_sub(120)]).map_err(error)?;
    tx.commit().map_err(error)
}

pub fn player_rows(
    db: &Connection,
    instance: &str,
    search: &str,
    phase: &str,
    offset: u32,
) -> Result<Value> {
    db.create_scalar_function(
        "rustforge_fold",
        1,
        FunctionFlags::SQLITE_DETERMINISTIC,
        |args| Ok(args.get::<String>(0)?.to_lowercase()),
    )
    .map_err(error)?;
    let mut statement = db.prepare(
        "SELECT p.steam,p.name,p.phase,p.ping,p.last_seen,p.enrichment,
          (EXISTS(SELECT 1 FROM sanction s WHERE s.instance=p.instance AND s.steam=p.steam AND s.kind='ban' AND s.ended IS NULL AND (s.expires IS NULL OR s.expires>?5))
           OR EXISTS(SELECT 1 FROM native_ban b WHERE b.instance=p.instance AND b.steam=p.steam AND (b.expires IS NULL OR b.expires>?5))),
          EXISTS(SELECT 1 FROM sanction s WHERE s.instance=p.instance AND s.steam=p.steam AND s.kind='mute' AND s.ended IS NULL AND (s.expires IS NULL OR s.expires>?5))
        FROM player p WHERE p.instance=?1 AND (?2='' OR p.phase=?2) AND
          (instr(rustforge_fold(p.name),rustforge_fold(?3))>0 OR instr(p.steam,?3)>0)
        ORDER BY CASE p.phase WHEN 'online' THEN 0 WHEN 'loading' THEN 1 WHEN 'queue' THEN 2 ELSE 3 END,last_seen DESC,steam
        LIMIT 101 OFFSET ?4").map_err(error)?;
    let rows = statement.query_map(params![instance,phase,search,offset,now() as i64], |row| {
        let info: String = row.get(5)?;
        Ok(json!({"steam":row.get::<_,String>(0)?,"name":row.get::<_,String>(1)?,"phase":row.get::<_,String>(2)?,
            "ping":row.get::<_,Option<i64>>(3)?,"lastSeen":row.get::<_,i64>(4)?,
            "enrichment":serde_json::from_str::<Value>(&info).unwrap_or(Value::Null),
            "banned":row.get::<_,bool>(6)?,"muted":row.get::<_,bool>(7)?}))
    }).map_err(error)?.collect::<std::result::Result<Vec<_>,_>>().map_err(error)?;
    Ok(json!({"more":rows.len()>100,"players":rows.into_iter().take(100).collect::<Vec<_>>()}))
}

pub fn cursor(db: &Connection, instance: &str) -> Result<i64> {
    db.query_row(
        "SELECT cursor FROM cursor WHERE instance=?1",
        [instance],
        |row| row.get(0),
    )
    .optional()
    .map(|value| value.unwrap_or_default())
    .map_err(error)
}

pub fn native_bans(db: &mut Connection, instance: &str, rows: &[Value]) -> Result<()> {
    let tx = db.transaction().map_err(error)?;
    tx.execute("DELETE FROM native_ban WHERE instance=?1", [instance])
        .map_err(error)?;
    for ban in rows {
        let id = player_id(ban);
        if !steam(&id) {
            continue;
        }
        let name = text(ban, &["Username", "UserName", "username", "Name", "name"]);
        let reason = text(ban, &["Notes", "Reason", "notes", "reason"]);
        let expires = ["Expiry", "Expires", "expiry"]
            .iter()
            .find_map(|field| {
                ban[*field]
                    .as_i64()
                    .or_else(|| ban[*field].as_str()?.parse().ok())
            })
            .filter(|at| *at > 0);
        tx.execute(
            "INSERT OR REPLACE INTO native_ban VALUES(?1,?2,?3,?4,?5)",
            params![instance, id, name, reason, expires],
        )
        .map_err(error)?;
    }
    tx.commit().map_err(error)
}

pub fn event(db: &Connection, instance: &str, value: &Value) -> Result<()> {
    let kind = value["kind"].as_str().unwrap_or_default();
    let at = value["at"].as_i64().unwrap_or_else(|| now() as i64);
    if kind == "chat" && at < now().saturating_sub(CHAT_TTL) as i64 {
        return Ok(());
    }
    let who = value["steam"].as_str().filter(|s| steam(s)).unwrap_or("");
    let other = value["other"].as_str().filter(|s| steam(s)).unwrap_or("");
    if !who.is_empty() {
        db.execute("INSERT OR IGNORE INTO player(instance,steam,name,first_seen,last_seen) VALUES(?1,?2,?3,?4,?4)",
            params![instance,who,value["name"].as_str().unwrap_or(who),at]).map_err(error)?;
    }
    if !other.is_empty() {
        db.execute("INSERT OR IGNORE INTO player(instance,steam,name,first_seen,last_seen) VALUES(?1,?2,?3,?4,?4)",
            params![instance,other,value["opponentName"].as_str().unwrap_or(other),at]).map_err(error)?;
    }
    if matches!(kind, "queue" | "loading" | "online" | "offline") && !who.is_empty() {
        db.execute(
            "UPDATE player SET phase=CASE WHEN last_seen<=?4 THEN ?3 ELSE phase END,
            last_seen=max(last_seen,?4),first_seen=min(first_seen,?4),
            name=CASE WHEN last_seen<=?4 OR name='' THEN coalesce(nullif(?5,''),name) ELSE name END,
            ip=CASE WHEN ip_seen<=?4 THEN coalesce(nullif(?6,''),ip) ELSE ip END,
            ip_seen=CASE WHEN ?6<>'' THEN max(ip_seen,?4) ELSE ip_seen END,
            system=coalesce(nullif(?7,''),system) WHERE instance=?1 AND steam=?2",
            params![
                instance,
                who,
                kind,
                at,
                value["name"].as_str(),
                value["ip"]
                    .as_str()
                    .filter(|_| at >= now().saturating_sub(IP_TTL) as i64)
                    .unwrap_or_default(),
                value["system"].as_str()
            ],
        )
        .map_err(error)?;
        if kind == "online" {
            db.execute(
                "INSERT OR IGNORE INTO session(instance,steam,started) VALUES(?1,?2,?3)",
                params![instance, who, at],
            )
            .map_err(error)?;
        }
        if kind == "offline" {
            db.execute("UPDATE session SET ended=?3 WHERE instance=?1 AND steam=?2 AND ended IS NULL AND started<=?3",
                params![instance,who,at]).map_err(error)?;
        }
    } else if matches!(
        kind,
        "fight" | "staff" | "moderation" | "demo" | "chat" | "wipe"
    ) {
        if kind == "moderation" && !who.is_empty() && value["seq"].is_i64() {
            let action = value["action"].as_str().unwrap_or_default();
            let actor = value["actor"].as_str().unwrap_or("Server");
            let duplicate: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM event WHERE instance=?1 AND steam=?2 AND kind='moderation'
                AND at BETWEEN ?3 AND ?4 AND json_extract(data,'$.action')=?5 AND json_extract(data,'$.seq') IS NULL
                AND json_extract(data,'$.error') IS NULL)",params![instance,who,at-5,at+5,action],|r|r.get(0)).map_err(error)?;
            if duplicate && actor == "Server" {
                return Ok(());
            }
            if matches!(action, "banid" | "unban") {
                db.execute("UPDATE sanction SET ended=?3 WHERE instance=?1 AND steam=?2 AND kind='ban' AND ended IS NULL AND at<=?3",
                    params![instance,who,at]).map_err(error)?;
                if action == "banid" {
                    db.execute("INSERT INTO sanction(instance,steam,kind,at,expires,actor,reason)
                        SELECT ?1,?2,'ban',?3,?4,?5,?6 WHERE NOT EXISTS (
                        SELECT 1 FROM sanction WHERE instance=?1 AND steam=?2 AND kind='ban' AND ended IS NULL AND at>?3)",
                        params![instance,who,at,value["expires"].as_i64().filter(|t|*t>0),actor,
                            value["text"].as_str().unwrap_or_default()]).map_err(error)?;
                }
            }
        }
        db.execute(
            "INSERT INTO event(instance,at,kind,steam,other,weapon,distance,headshot,data)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                instance,
                at,
                kind,
                who,
                other,
                value["weapon"].as_str().unwrap_or_default(),
                value["distance"].as_f64(),
                value["headshot"].as_bool().unwrap_or_default(),
                value.to_string()
            ],
        )
        .map_err(error)?;
    }
    Ok(())
}

pub fn ingest(
    db: &mut Connection,
    instance: &str,
    rows: &[Value],
    dropped_through: i64,
) -> Result<()> {
    let tx = db.transaction().map_err(error)?;
    let mut last = cursor(&tx, instance)?;
    if dropped_through > last {
        tx.execute("INSERT INTO telemetry_gap VALUES(?1,?2,?3) ON CONFLICT(instance) DO UPDATE SET through=excluded.through,detected=excluded.detected",
            params![instance,dropped_through,now() as i64]).map_err(error)?;
        last = dropped_through;
    }
    for row in rows.iter().take(256) {
        let Some(next) = row["seq"].as_i64().filter(|seq| *seq > last) else {
            continue;
        };
        event(&tx, instance, row)?;
        last = next;
    }
    tx.execute("INSERT INTO cursor VALUES(?1,?2) ON CONFLICT(instance) DO UPDATE SET cursor=excluded.cursor",
        params![instance,last]).map_err(error)?;
    tx.commit().map_err(error)
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Filter {
    pub scope: String,
    pub from: i64,
    pub to: i64,
    pub player: String,
    pub opponent: String,
    pub weapon: String,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub headshots: bool,
    pub before: Option<i64>,
}

pub fn period(db: &Connection, instance: &str, filter: &Filter) -> Result<(i64, i64)> {
    let from = if filter.scope == "wipe" {
        db.query_row(
            "SELECT coalesce(max(at),0) FROM event WHERE instance=?1 AND kind='wipe'",
            [instance],
            |row| row.get(0),
        )
        .map_err(error)?
    } else {
        filter.from
    };
    Ok((
        from,
        if filter.to == 0 {
            now() as i64
        } else {
            filter.to
        },
    ))
}

pub fn fights(db: &Connection, instance: &str, filter: &Filter) -> Result<Value> {
    let (from, to) = period(db, instance, filter)?;
    let mut statement=db.prepare("SELECT id,data FROM event WHERE instance=?1 AND kind='fight' AND at BETWEEN ?2 AND ?3
        AND (?4='' OR steam=?4 OR other=?4) AND (?5='' OR steam=?5 OR other=?5)
        AND instr(lower(weapon),lower(?6))>0 AND (?7 IS NULL OR distance>=?7) AND (?8 IS NULL OR distance<=?8)
        AND (NOT ?9 OR headshot OR EXISTS(SELECT 1 FROM json_each(data,'$.hits')
            WHERE json_extract(value,'$.headshot')=1))
        AND (?10 IS NULL OR id<?10) ORDER BY id DESC LIMIT 51").map_err(error)?;
    let mut rows = statement
        .query_map(
            params![
                instance,
                from,
                to,
                filter.player,
                filter.opponent,
                filter.weapon,
                filter.minimum,
                filter.maximum,
                filter.headshots,
                filter.before
            ],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
        )
        .map_err(error)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(error)?;
    let more = rows.len() > 50;
    rows.truncate(50);
    let next = if more {
        rows.last().map(|row| row.0)
    } else {
        None
    };
    Ok(json!({"next":next,"fights":rows.into_iter().map(|(id,raw)|{
        let mut value:Value=serde_json::from_str(&raw).unwrap_or_default(); value["id"]=json!(id); value
    }).collect::<Vec<_>>()}))
}

pub fn detail(db: &Connection, instance: &str, id: &str, filter: &Filter) -> Result<Value> {
    let (from, to) = period(db, instance, filter)?;
    let player=db.query_row("SELECT name,ip,system,first_seen,last_seen,enrichment,phase FROM player WHERE instance=?1 AND steam=?2",
        params![instance,id],|row|Ok(json!({"steam":id,"name":row.get::<_,String>(0)?,"ip":row.get::<_,String>(1)?,
        "system":row.get::<_,String>(2)?,"firstSeen":row.get::<_,i64>(3)?,"lastSeen":row.get::<_,i64>(4)?,
        "enrichment":serde_json::from_str::<Value>(&row.get::<_,String>(5)?).unwrap_or_default(),"phase":row.get::<_,String>(6)?})))
        .optional().map_err(error)?.unwrap_or(json!({"steam":id,"name":id,"phase":"offline"}));
    let stats=db.query_row("WITH fights AS MATERIALIZED (
        SELECT steam,other,distance,headshot FROM event WHERE instance=?1 AND kind='fight' AND at BETWEEN ?3 AND ?4
        ), participants AS (
            SELECT steam FROM fights WHERE steam<>'' UNION SELECT other FROM fights WHERE other<>''
        ) SELECT count(CASE WHEN steam=?2 AND other<>?2 THEN 1 END),
        count(CASE WHEN other=?2 THEN 1 END),count(CASE WHEN steam=?2 AND other<>?2 AND headshot THEN 1 END),
        avg(CASE WHEN steam=?2 AND other<>?2 THEN distance END),max(CASE WHEN steam=?2 AND other<>?2 THEN distance END),
        round(avg(CASE WHEN steam<>other AND steam<>'' THEN headshot*100.0 END),1),
        (SELECT count(*) FROM participants),count(CASE WHEN steam<>other AND steam<>'' THEN 1 END),count(*)
        FROM fights",
        params![instance,id,from,to],|row|{
            let kills=row.get::<_,i64>(0)?; let deaths=row.get::<_,i64>(1)?;
            let participants=row.get::<_,i64>(6)?;
            let total_kills=row.get::<_,i64>(7)?;
            let total_deaths=row.get::<_,i64>(8)?;
            Ok(json!({"kills":kills,"deaths":deaths,"kd":if deaths==0 {None} else {Some(kills as f64/deaths as f64)},
                "headshots":row.get::<_,i64>(2)?,"averageDistance":row.get::<_,Option<f64>>(3)?,"maxDistance":row.get::<_,Option<f64>>(4)?,
                "serverHeadshotRate":row.get::<_,Option<f64>>(5)?,
                "serverKillsAverage":(participants>0).then(|| total_kills as f64/participants as f64),
                "serverDeathsAverage":(participants>0).then(|| total_deaths as f64/participants as f64),
                "serverKd":(total_deaths>0).then(|| total_kills as f64/total_deaths as f64)}))
        }).map_err(error)?;
    let mut query=db.prepare("SELECT started,ended FROM session WHERE instance=?1 AND steam=?2 AND started<=?4 AND coalesce(ended,?4)>=?3 ORDER BY started DESC LIMIT 100").map_err(error)?;
    let sessions = query
        .query_map(params![instance, id, from, to], |row| {
            Ok(json!({"from":row.get::<_,i64>(0)?,"to":row.get::<_,Option<i64>>(1)?}))
        })
        .map_err(error)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(error)?;
    let seconds = db
        .query_row(
            "SELECT coalesce(sum(max(0,min(coalesce(ended,?4),?4)-max(started,?3))),0)
        FROM session WHERE instance=?1 AND steam=?2 AND started<=?4 AND coalesce(ended,?4)>=?3",
            params![instance, id, from, to],
            |row| row.get::<_, i64>(0),
        )
        .map_err(error)?;
    let mut query=db.prepare("SELECT data FROM event WHERE instance=?1 AND (steam=?2 OR other=?2)
        AND kind IN ('chat','moderation','staff','demo') AND at BETWEEN ?3 AND ?4 ORDER BY id DESC LIMIT 150").map_err(error)?;
    let timeline = query
        .query_map(params![instance, id, from, to], |row| {
            Ok(serde_json::from_str::<Value>(&row.get::<_, String>(0)?).unwrap_or_default())
        })
        .map_err(error)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(error)?;
    let breakdown = |sql: &str| -> Result<Vec<Value>> {
        let mut stmt = db.prepare(sql).map_err(error)?;
        let rows = stmt
            .query_map(params![instance, id, from, to], |row| {
                Ok(json!({"name":row.get::<_,String>(0)?,"count":row.get::<_,i64>(1)?}))
            })
            .map_err(error)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(error)?;
        Ok(rows)
    };
    let weapons=breakdown("SELECT weapon,count(*) FROM event WHERE instance=?1 AND steam=?2 AND kind='fight' AND at BETWEEN ?3 AND ?4 AND weapon<>'' GROUP BY weapon ORDER BY count(*) DESC LIMIT 8")?;
    let rivals=breakdown("SELECT CASE WHEN e.steam=?2 THEN coalesce(v.name,e.other) ELSE coalesce(a.name,e.steam) END AS rival,count(*) FROM event e
        LEFT JOIN player v ON v.instance=e.instance AND v.steam=e.other LEFT JOIN player a ON a.instance=e.instance AND a.steam=e.steam
        WHERE e.instance=?1 AND (e.steam=?2 OR e.other=?2) AND e.steam<>'' AND e.steam<>e.other AND e.kind='fight' AND e.at BETWEEN ?3 AND ?4
        GROUP BY rival ORDER BY count(*) DESC LIMIT 8")?;
    Ok(
        json!({"player":player,"stats":stats,"sessions":sessions,"seconds":seconds,"timeline":timeline,"weapons":weapons,"rivals":rivals}),
    )
}
