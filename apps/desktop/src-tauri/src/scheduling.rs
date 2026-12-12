use crate::{
    operations, server,
    state::{logger, rcon, App},
};
use rustforge_core::{now, Profile};
use std::time::Duration;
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
        if snapshot
            .jobs
            .iter()
            .any(|job| job.next_at != 0 && job.next_at <= at)
        {
            let result = app.workspace.edit(|store| {
                for job in store
                    .jobs
                    .iter_mut()
                    .filter(|job| job.next_at != 0 && job.next_at <= at)
                {
                    app.operations.enqueue(job)?;
                    job.next_at = rustforge_scheduler::next_occurrence(job, at);
                }
                Ok(())
            });
            if let Err(err) = result {
                for profile in &snapshot.profiles {
                    logger(&handle, &profile.id)("schedule", &err);
                }
            }
        }
        if let Ok(instances) = app.operations.queued_instances() {
            for id in instances {
                let handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(err) = operations::run_queue(handle.clone(), id.clone()).await {
                        logger(&handle, &id)("schedule", &err);
                    }
                });
            }
        }
    }
}
fn recover(handle: &AppHandle, profile: &Profile, at: u64) {
    let app = handle.state::<App>();
    if !matches!(rustforge_storage::maintenance::pending(profile), Ok(None)) {
        return;
    }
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
    let profile = profile.clone();
    let handle = handle.clone();
    tauri::async_runtime::spawn(async move {
        let result = operations::automatic(&handle, &profile, "Automatic recovery", async {
            let app = handle.state::<App>();
            server::reserve(&app, &profile, "Recovering", true, None)?;
            let reachable =
                !cfg!(windows) && rcon(&handle, &profile, "serverinfo".into()).await.is_ok();
            let outcome = if reachable {
                let _ = server::set_intent(&app, &profile, false);
                Ok("An existing WebRCON service answered. Automatic start was skipped.".into())
            } else {
                server::start(&handle, &profile).map(|_| {
                    format!("Automatic recovery started this instance (attempt {attempt}/3).")
                })
            };
            server::finished(&app, &profile.id);
            outcome
        })
        .await;
        if let Ok(Some(message)) | Err(message) = result {
            logger(&handle, &profile.id)("recovery", &message);
        } else if let Ok(mut attempts) = handle.state::<App>().recovery.lock() {
            if let Some(entry) = attempts.get_mut(&profile.id).filter(|entry| entry.0 == at) {
                entry.1 = entry.1.saturating_sub(1);
            }
        }
    });
}
