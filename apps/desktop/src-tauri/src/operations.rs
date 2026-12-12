use crate::{
    server,
    state::{logger, rcon, App},
};
use rusqlite::{params, Connection, OptionalExtension};
use rustforge_core::{error, now, Profile, Result};
use rustforge_scheduler::Schedule;
use serde::Serialize;
use std::{
    collections::HashMap,
    future::Future,
    path::Path,
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Manager, State};

type Gate = Arc<tokio::sync::Mutex<()>>;

pub struct Journal {
    db: Mutex<Connection>,
    gates: Mutex<HashMap<String, Gate>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Run {
    id: String,
    schedule: Option<String>,
    title: String,
    due_at: i64,
    started_at: Option<i64>,
    finished_at: Option<i64>,
    status: String,
    detail: String,
}

impl Journal {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path).map_err(error)?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA busy_timeout=3000;
            CREATE TABLE IF NOT EXISTS job_run(id TEXT PRIMARY KEY, instance TEXT NOT NULL,
              schedule TEXT, title TEXT NOT NULL, due_at INTEGER NOT NULL, started_at INTEGER, finished_at INTEGER,
              status TEXT NOT NULL, detail TEXT NOT NULL DEFAULT '', job TEXT,
              UNIQUE(schedule,due_at));
            CREATE INDEX IF NOT EXISTS job_queue ON job_run(instance,status,due_at);") .map_err(error)?;
        db.execute("UPDATE job_run SET status='Interrupted', finished_at=?1, detail='RustForge closed before the operation reported its result.'
                    WHERE status='Running' OR (status='Queued' AND schedule IS NULL)",[now() as i64]).map_err(error)?;
        Ok(Self {
            db: Mutex::new(db),
            gates: Mutex::default(),
        })
    }

    fn gate(&self, id: &str) -> Result<Gate> {
        Ok(self
            .gates
            .lock()
            .map_err(error)?
            .entry(id.into())
            .or_default()
            .clone())
    }

    pub fn enqueue(&self, job: &Schedule) -> Result<()> {
        let at = now();
        let late_wipe = job.action.starts_with("wipe") && at.saturating_sub(job.next_at) > 60;
        let (status, detail) = if late_wipe {
            (
                "Approval required",
                "The scheduled wipe missed its time window.",
            )
        } else {
            ("Queued", "")
        };
        self.db.lock().map_err(error)?.execute("INSERT OR IGNORE INTO job_run(id,instance,schedule,title,due_at,status,detail,job) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![uuid::Uuid::new_v4().to_string(),job.profile_id,job.id,job.title,job.next_at as i64,status,detail,serde_json::to_string(job).map_err(error)?]).map_err(error)?;
        Ok(())
    }

    pub fn cancel_schedule(&self, id: &str) -> Result<()> {
        self.db.lock().map_err(error)?.execute("UPDATE job_run SET status='Cancelled', finished_at=?2,detail='Schedule removed before execution.' WHERE schedule=?1 AND status IN ('Queued','Approval required')",params![id,now() as i64]).map_err(error)?;
        Ok(())
    }

    pub fn queued_instances(&self) -> Result<Vec<String>> {
        let db = self.db.lock().map_err(error)?;
        let mut stmt = db.prepare("SELECT DISTINCT instance FROM job_run WHERE status='Queued' AND schedule IS NOT NULL").map_err(error)?;
        let rows = stmt.query_map([], |row| row.get(0)).map_err(error)?;
        rows.collect::<std::result::Result<_, _>>().map_err(error)
    }

    fn next(&self, instance: &str) -> Result<Option<(String, Schedule)>> {
        let mut db = self.db.lock().map_err(error)?;
        let tx = db.transaction().map_err(error)?;
        loop {
            let next: Option<(String,String,String)> = tx.query_row("SELECT id,job,detail FROM job_run WHERE instance=?1 AND status='Queued' AND schedule IS NOT NULL ORDER BY due_at,id LIMIT 1",[instance],
                |row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))).optional().map_err(error)?;
            let Some((id, payload, detail)) = next else {
                tx.commit().map_err(error)?;
                return Ok(None);
            };
            let job: Schedule = serde_json::from_str(&payload).map_err(error)?;
            if job.action.starts_with("wipe")
                && now().saturating_sub(job.next_at) > 60
                && detail != "Operator approved this run."
            {
                tx.execute("UPDATE job_run SET status='Approval required',detail='The scheduled wipe missed its time window.' WHERE id=?1",[id]).map_err(error)?;
                continue;
            }
            tx.execute(
                "UPDATE job_run SET status='Running',started_at=?2 WHERE id=?1",
                params![id, now() as i64],
            )
            .map_err(error)?;
            tx.commit().map_err(error)?;
            return Ok(Some((id, job)));
        }
    }

    fn finish(&self, id: &str, result: &Result<String>) -> Result<()> {
        let (status, detail) = match result {
            Ok(detail) => ("Completed", detail),
            Err(detail) if detail.contains("outcome is unknown") => ("Outcome unknown", detail),
            Err(detail) => ("Failed", detail),
        };
        self.db
            .lock()
            .map_err(error)?
            .execute(
                "UPDATE job_run SET status=?2,detail=?3,finished_at=?4 WHERE id=?1",
                params![id, status, detail, now() as i64],
            )
            .map_err(error)?;
        Ok(())
    }
}

pub async fn manual(
    handle: &AppHandle,
    profile: &Profile,
    title: &str,
    work: impl Future<Output = Result<String>>,
) -> Result<String> {
    let app = handle.state::<App>();
    let gate = app.operations.gate(&profile.id)?;
    let id = uuid::Uuid::new_v4().to_string();
    app.operations
        .db
        .lock()
        .map_err(error)?
        .execute(
            "INSERT INTO job_run(id,instance,title,due_at,status) VALUES(?1,?2,?3,?4,'Queued')",
            params![id, profile.id, title, now() as i64],
        )
        .map_err(error)?;
    let _guard = gate.lock().await;
    app.operations
        .db
        .lock()
        .map_err(error)?
        .execute(
            "UPDATE job_run SET status='Running',started_at=?2 WHERE id=?1",
            params![id, now() as i64],
        )
        .map_err(error)?;
    let result = match app.workspace.profile(&profile.id) {
        Ok(current) if current==*profile => work.await,
        Ok(_) => Err("The instance settings changed while the operation was queued. Review the settings before trying again.".into()),
        Err(err) => Err(err),
    };
    app.operations.finish(&id, &result)?;
    result
}

pub async fn run_queue(handle: AppHandle, instance: String) -> Result<()> {
    let app = handle.state::<App>();
    let gate = app.operations.gate(&instance)?;
    let Ok(_guard) = gate.try_lock() else {
        return Ok(());
    };
    while !app
        .runtime
        .lock()
        .map_err(error)?
        .operations
        .contains_key(&instance)
    {
        let Some((id, job)) = app.operations.next(&instance)? else {
            break;
        };
        let result = async {
            let profile = app.workspace.profile(&instance)?;
            match job.action.as_str() {
                "wipe" | "wipe-blueprints" => {
                    server::scheduled_wipe(
                        &handle,
                        &profile,
                        job.action == "wipe-blueprints",
                        job.countdown,
                    )
                    .await
                }
                "restart" | "backup" | "backup-full" => {
                    server::maintenance(&handle, &profile, &job.action, job.countdown).await
                }
                _ => rcon(&handle, &profile, job.command)
                    .await
                    .map(|_| "Command completed".into()),
            }
        }
        .await;
        app.operations.finish(&id, &result)?;
        let detail = result.unwrap_or_else(|err| format!("Failed: {err}"));
        logger(&handle, &instance)("schedule", &format!("{} · {detail}", job.title));
        app.workspace.edit(|store| {
            if let Some(saved) = store.jobs.iter_mut().find(|saved| saved.id == job.id) {
                saved.last_result = detail;
            }
            Ok(())
        })?;
    }
    Ok(())
}

pub async fn automatic(
    handle: &AppHandle,
    profile: &Profile,
    title: &str,
    work: impl Future<Output = Result<String>>,
) -> Result<Option<String>> {
    let app = handle.state::<App>();
    let gate = app.operations.gate(&profile.id)?;
    let Ok(_guard) = gate.try_lock() else {
        return Ok(None);
    };
    let id = uuid::Uuid::new_v4().to_string();
    app.operations.db.lock().map_err(error)?.execute("INSERT INTO job_run(id,instance,title,due_at,started_at,status) VALUES(?1,?2,?3,?4,?4,'Running')",params![id,profile.id,title,now() as i64]).map_err(error)?;
    let result = work.await;
    app.operations.finish(&id, &result)?;
    result.map(Some)
}

#[tauri::command]
pub(crate) fn operation_history(app: State<'_, App>, id: String) -> Result<Vec<Run>> {
    app.workspace.profile(&id)?;
    let db = app.operations.db.lock().map_err(error)?;
    let mut stmt = db.prepare("SELECT id,schedule,title,due_at,started_at,finished_at,status,detail FROM job_run WHERE instance=?1 ORDER BY due_at DESC,rowid DESC LIMIT 100").map_err(error)?;
    let rows = stmt
        .query_map([id], |row| {
            Ok(Run {
                id: row.get(0)?,
                schedule: row.get(1)?,
                title: row.get(2)?,
                due_at: row.get(3)?,
                started_at: row.get(4)?,
                finished_at: row.get(5)?,
                status: row.get(6)?,
                detail: row.get(7)?,
            })
        })
        .map_err(error)?;
    rows.collect::<std::result::Result<_, _>>().map_err(error)
}

#[tauri::command]
pub(crate) fn decide_operation(
    app: State<'_, App>,
    id: String,
    run: String,
    approve: bool,
) -> Result<()> {
    app.workspace.profile(&id)?;
    let (status, detail, finished) = if approve {
        ("Queued", "Operator approved this run.", None)
    } else {
        (
            "Cancelled",
            "Operator cancelled this run.",
            Some(now() as i64),
        )
    };
    if app.operations.db.lock().map_err(error)?.execute("UPDATE job_run SET status=?3,detail=?4,finished_at=?5 WHERE instance=?1 AND id=?2 AND status='Approval required'",params![id,run,status,detail,finished]).map_err(error)? == 0 {
        return Err("This run no longer awaits approval.".into());
    }
    Ok(())
}
