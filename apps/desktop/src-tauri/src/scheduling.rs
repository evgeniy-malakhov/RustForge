use crate::{
    server,
    state::{logger, rcon, App},
};
use rustforge_core::{now, Profile};
use rustforge_scheduler::Schedule;
use std::{collections::HashMap, time::Duration};
use tauri::{AppHandle, Manager};

pub async fn run(handle: AppHandle) {
    let mut timer = tokio::time::interval(Duration::from_secs(5));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        timer.tick().await;
        let app = handle.state::<App>();
        let at = now();
        let Ok(snapshot) = app.workspace.snapshot() else {
            continue;
        };
        for profile in snapshot.profiles.iter().filter(|p| {
            p.mode == "local" && p.recover_after_crash && snapshot.running_intent.contains(&p.id)
        }) {
            recover(&handle, profile, at);
        }
        if !snapshot
            .jobs
            .iter()
            .any(|job| job.next_at != 0 && job.next_at <= at)
        {
            continue;
        }
        let Ok(due) = app
            .workspace
            .edit(|store| Ok(rustforge_scheduler::claim_due(&mut store.jobs, at)))
        else {
            continue;
        };
        let mut grouped = HashMap::<String, Vec<Schedule>>::new();
        for job in due {
            grouped.entry(job.profile_id.clone()).or_default().push(job);
        }
        for jobs in grouped.into_values() {
            tauri::async_runtime::spawn(run_jobs(handle.clone(), jobs));
        }
    }
}

async fn run_jobs(handle: AppHandle, jobs: Vec<Schedule>) {
    let app = handle.state::<App>();
    for job in jobs {
        let Ok(profile) = app.workspace.profile(&job.profile_id) else {
            continue;
        };
        let result = match job.action.as_str() {
            "restart" | "backup" => {
                server::maintenance(&handle, &profile, &job.action, job.countdown).await
            }
            "wipe" | "wipe-blueprints" => {
                server::scheduled_wipe(
                    &handle,
                    &profile,
                    job.action == "wipe-blueprints",
                    job.countdown,
                )
                .await
            }
            _ => rcon(&handle, &profile, job.command)
                .await
                .map(|_| "Command completed".into()),
        };
        let outcome = result.unwrap_or_else(|err| format!("Failed: {err}"));
        logger(&handle, &profile.id)("schedule", &format!("{} · {outcome}", job.title));
        let _ = app.workspace.edit(|store| {
            if let Some(saved) = store.jobs.iter_mut().find(|saved| saved.id == job.id) {
                saved.last_result = outcome;
            }
            Ok(())
        });
    }
}

fn recover(handle: &AppHandle, profile: &Profile, at: u64) {
    let app = handle.state::<App>();
    let stopped = app.runtime.lock().ok().is_some_and(|mut runtime| {
        !runtime.operations.contains_key(&profile.id)
            && matches!(runtime.pid(&profile.id), Ok(None))
    });
    if !stopped {
        return;
    }
    let attempt = {
        let Ok(mut attempts) = app.recovery.lock() else {
            return;
        };
        let entry = attempts.entry(profile.id.clone()).or_insert((at, 0));
        let delay = [10, 20, 40, 60][usize::from(entry.1.min(3))];
        if at.saturating_sub(entry.0) < delay {
            return;
        }
        if at.saturating_sub(entry.0) > 600 {
            entry.1 = 0;
        }
        entry.0 = at;
        entry.1 += 1;
        entry.1
    };
    if attempt > 3 {
        let _ = server::set_intent(&app, profile, false);
        logger(handle, &profile.id)("recovery", "Automatic recovery paused after three attempts. Inspect the history before starting again.");
        return;
    }
    if server::reserve(&app, profile, "Recovering", true, None).is_err() {
        return;
    }
    let profile = profile.clone();
    let handle = handle.clone();
    tauri::async_runtime::spawn(async move {
        let app = handle.state::<App>();
        let reachable =
            !cfg!(windows) && rcon(&handle, &profile, "serverinfo".into()).await.is_ok();
        if reachable {
            let _ = server::set_intent(&app, &profile, false);
            logger(&handle, &profile.id)(
                "recovery",
                "An existing WebRCON service answered. Automatic start was skipped.",
            );
        } else {
            let outcome = server::start(&handle, &profile);
            let message = match outcome {
                Ok(()) => {
                    format!("Automatic recovery started this instance (attempt {attempt}/3).")
                }
                Err(err) => format!("Automatic recovery attempt {attempt}/3 failed: {err}"),
            };
            logger(&handle, &profile.id)("recovery", &message);
        }
        server::finished(&app, &profile.id);
    });
}
