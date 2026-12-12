use std::path::Path;
use sysinfo::{Disk, Disks, Pid, ProcessesToUpdate, System};

pub struct Sampler(System);

impl Default for Sampler {
    fn default() -> Self {
        Self(System::new())
    }
}

impl Sampler {
    pub fn process(&mut self, pid: u32) -> (Option<f32>, Option<u64>, Option<u64>) {
        let pid = Pid::from_u32(pid);
        self.0
            .refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
        self.0
            .process(pid)
            .map(|process| {
                (
                    Some(process.cpu_usage()),
                    Some(process.memory()),
                    Some(process.run_time()),
                )
            })
            .unwrap_or_default()
    }
}

pub fn available_disk(root: &Path) -> Option<u64> {
    let root = root.canonicalize().ok()?;
    Disks::new_with_refreshed_list()
        .iter()
        .filter(|disk| {
            disk.mount_point()
                .canonicalize()
                .is_ok_and(|mount| root.starts_with(mount))
        })
        .max_by_key(|disk| disk.mount_point().as_os_str().len())
        .map(Disk::available_space)
}
