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

pub fn next_occurrence(job: &Schedule, now: u64) -> u64 {
    if job.minutes == 0 {
        return 0;
    }
    let period = job.minutes.saturating_mul(60);
    let elapsed = now.saturating_sub(job.next_at) / period;
    job.next_at
        .saturating_add(elapsed.saturating_add(1).saturating_mul(period))
}
