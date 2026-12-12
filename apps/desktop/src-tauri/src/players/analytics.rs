use rusqlite::{params, Connection};
use rustforge_core::{error, now, Result};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use tauri::State;

use crate::state::App;

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Day {
    start: i64,
    visits: u32,
    unique_players: usize,
    play_seconds: i64,
    peak_online: u32,
}

#[derive(Default)]
struct DayUsage {
    day: Day,
    players: HashSet<String>,
    changes: Vec<(i64, i32)>,
}

impl DayUsage {
    fn finish(mut self) -> Day {
        // Treat windows as half-open. Ends and starts at the same second share one transition.
        self.changes.sort_unstable_by_key(|change| change.0);
        let (mut last, mut active, mut peak) = (None, 0, 0);
        for (at, delta) in self.changes {
            if last != Some(at) {
                peak = peak.max(active);
                last = Some(at);
            }
            active += delta;
        }
        self.day.unique_players = self.players.len();
        self.day.peak_online = peak.max(active) as u32;
        self.day
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerUsage {
    steam: String,
    name: String,
    visits: u32,
    play_seconds: i64,
    returning: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    sampled_at: i64,
    earliest_session: Option<i64>,
    gap_detected: Option<i64>,
    visits: u32,
    unique_players: usize,
    returning_players: usize,
    play_seconds: i64,
    completed_sessions: u32,
    average_session_seconds: Option<f64>,
    peak_online: u32,
    duration_buckets: [u32; 5],
    days: Vec<Day>,
    top_players: Vec<PlayerUsage>,
}

#[tauri::command]
pub(crate) async fn player_analytics(
    app: State<'_, App>,
    id: String,
    boundaries: Vec<i64>,
) -> Result<Snapshot> {
    let profile = app.workspace.profile(&id)?;
    if profile.mode == "panel" {
        return Err("Select a local or direct WebRCON instance.".into());
    }
    if !(2..=91).contains(&boundaries.len())
        || boundaries[0] < 0
        || boundaries
            .windows(2)
            .any(|day| !(79_200..=93_600).contains(&day[1].saturating_sub(day[0])))
    {
        return Err("Choose a valid date range.".into());
    }
    super::database(app, move |db| read(db, &id, &boundaries, now() as i64)).await
}

fn read(db: &Connection, id: &str, boundaries: &[i64], sampled_at: i64) -> Result<Snapshot> {
    let from = boundaries[0];
    let to = sampled_at.min(boundaries[boundaries.len() - 1]);
    let tx = db.unchecked_transaction().map_err(error)?;
    let gap_detected = super::store::gap(&tx, id)?;
    let earliest_session = tx
        .query_row(
            "SELECT min(started) FROM session WHERE instance=?1",
            [id],
            |row| row.get(0),
        )
        .map_err(error)?;
    let mut query = tx
        .prepare(
            "SELECT s.steam, coalesce(nullif(p.name,''),s.steam), s.started, s.ended,
                coalesce(s.ended,p.last_seen,s.started),
                EXISTS(SELECT 1 FROM session previous WHERE previous.instance=s.instance
                       AND previous.steam=s.steam AND previous.started<?2)
         FROM session s LEFT JOIN player p ON p.instance=s.instance AND p.steam=s.steam
         WHERE ?3>?2 AND s.instance=?1 AND s.started<?3
           AND (s.started>=?2 OR coalesce(s.ended,p.last_seen,s.started)>?2)",
        )
        .map_err(error)?;
    let mut rows = query.query(params![id, from, to]).map_err(error)?;
    let mut days: Vec<_> = boundaries[..boundaries.len() - 1]
        .iter()
        .map(|&start| DayUsage {
            day: Day {
                start,
                ..Day::default()
            },
            ..DayUsage::default()
        })
        .collect();
    let mut players = HashMap::new();
    let (mut visits, mut completed_sessions, mut completed_seconds) = (0, 0, 0);
    let mut duration_buckets = [0; 5];
    while let Some(row) = rows.next().map_err(error)? {
        let steam: String = row.get(0).map_err(error)?;
        let started: i64 = row.get(2).map_err(error)?;
        let completed: Option<i64> = row.get(3).map_err(error)?;
        let observed_until: i64 = row.get(4).map_err(error)?;
        let start = started.max(from);
        let end = observed_until.max(started).min(to).max(start);
        let returning = row.get(5).map_err(error)?;
        let player = players.entry(steam.clone()).or_insert(PlayerUsage {
            steam: steam.clone(),
            name: row.get(1).map_err(error)?,
            returning,
            ..PlayerUsage::default()
        });
        player.play_seconds += end - start;
        let day_index = boundaries.partition_point(|at| *at <= start) - 1;
        if started >= from {
            visits += 1;
            player.visits += 1;
            days[day_index].day.visits += 1;
            days[day_index].players.insert(steam.clone());
            if let Some(completed) = completed.filter(|&at| at <= to && at >= started) {
                let duration = completed - started;
                completed_sessions += 1;
                completed_seconds += duration;
                let bucket = [900, 1800, 3600, 7200].partition_point(|&limit| limit <= duration);
                duration_buckets[bucket] += 1;
            }
        }
        for (index, day) in days
            .iter_mut()
            .enumerate()
            .skip(day_index)
            .take_while(|(_, day)| day.day.start < end)
        {
            let entered = start.max(day.day.start);
            let left = end.min(boundaries[index + 1]);
            if entered < left {
                day.players.insert(steam.clone());
                day.day.play_seconds += left - entered;
                day.changes.extend([(entered, 1), (left, -1)]);
            }
        }
    }
    let days: Vec<_> = days.into_iter().map(DayUsage::finish).collect();
    let peak_online = days
        .iter()
        .map(|day| day.peak_online)
        .max()
        .unwrap_or_default();
    let unique_players = players.len();
    let returning_players = players.values().filter(|player| player.returning).count();
    let play_seconds = players.values().map(|player| player.play_seconds).sum();
    let mut top_players: Vec<_> = players.into_values().collect();
    top_players.sort_unstable_by(|a, b| {
        b.play_seconds
            .cmp(&a.play_seconds)
            .then(b.visits.cmp(&a.visits))
            .then(a.steam.cmp(&b.steam))
    });
    top_players.truncate(20);
    Ok(Snapshot {
        sampled_at,
        earliest_session,
        gap_detected,
        visits,
        unique_players,
        returning_players,
        play_seconds,
        completed_sessions,
        average_session_seconds: (completed_sessions > 0)
            .then(|| completed_seconds as f64 / f64::from(completed_sessions)),
        peak_online,
        duration_buckets,
        days,
        top_players,
    })
}
