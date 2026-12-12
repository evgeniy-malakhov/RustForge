use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub command: String,
    pub minutes: u64,
    pub next_at: u64,
    pub last_result: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub countdown: u64,
}

pub fn claim_due(jobs: &mut [Schedule], now: u64) -> Vec<Schedule> {
    jobs.iter_mut()
        .filter(|job| job.next_at != 0 && job.next_at <= now)
        .map(|job| {
            job.next_at = if job.minutes == 0 {
                0
            } else {
                now.saturating_add(job.minutes.saturating_mul(60))
            };
            job.last_result = "Dispatched".into();
            job.clone()
        })
        .collect()
}
