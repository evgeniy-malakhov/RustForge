use rustforge_core::{error, now, Result};
use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{atomic::AtomicBool, Arc},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::{Child, Command},
};

mod journal;
pub use journal::Journal;

pub const CONSOLE_HISTORY: usize = 4000;

pub struct Operation {
    pub label: &'static str,
    pub cancel: Option<tokio::sync::oneshot::Sender<()>>,
}

#[derive(Default)]
pub struct Runtime {
    pub servers: HashMap<String, Child>,
    pub operations: HashMap<String, Operation>,
    pub startup: HashMap<String, Arc<AtomicBool>>,
    pub logs: HashMap<String, VecDeque<Log>>,
    pub sequence: u64,
    #[cfg(windows)]
    jobs: HashMap<String, std::os::windows::io::OwnedHandle>,
}

#[derive(Clone, Serialize)]
pub struct Log {
    pub sequence: u64,
    pub time: u64,
    pub source: String,
    pub text: String,
}

impl Runtime {
    pub fn pid(&mut self, id: &str) -> Result<Option<u32>> {
        if let Some(child) = self.servers.get_mut(id) {
            if child.try_wait().map_err(error)?.is_none() {
                return Ok(child.id());
            }
            self.servers.remove(id);
            self.startup.remove(id);
            #[cfg(windows)]
            self.jobs.remove(id);
        }
        Ok(None)
    }

    pub fn track(
        &mut self,
        id: String,
        mut child: Child,
        recover: bool,
        startup: Arc<AtomicBool>,
    ) -> Result<()> {
        #[cfg(windows)]
        if recover {
            match shutdown_job(&child) {
                Ok(job) => {
                    self.jobs.insert(id.clone(), job);
                }
                Err(err) => {
                    let _ = child.start_kill();
                    return Err(err);
                }
            }
        }
        #[cfg(not(windows))]
        let _ = (&mut child, recover);
        self.startup.insert(id.clone(), startup);
        self.servers.insert(id, child);
        Ok(())
    }
}

#[cfg(windows)]
fn shutdown_job(child: &Child) -> Result<std::os::windows::io::OwnedHandle> {
    use std::{
        mem::{size_of, zeroed},
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        ptr::null,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    let process = child
        .raw_handle()
        .ok_or("The server exited before it could be supervised.")?;
    // The unnamed job is owned by RustForge. Closing its last handle terminates this process tree.
    unsafe {
        let handle = CreateJobObjectW(null(), null());
        if handle.is_null() {
            return Err(error(std::io::Error::last_os_error()));
        }
        let job = OwnedHandle::from_raw_handle(handle);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const _,
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) == 0
            || AssignProcessToJobObject(job.as_raw_handle(), process) == 0
        {
            return Err(format!(
                "Windows could not supervise the game process: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(job)
    }
}

pub fn executable(root: &Path) -> PathBuf {
    root.join(if cfg!(windows) {
        "RustDedicated.exe"
    } else {
        "RustDedicated"
    })
}

pub fn command(path: &Path) -> Command {
    let mut cmd = Command::new(path);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    cmd
}

impl Runtime {
    pub fn log(&mut self, id: &str, source: &str, line: &str) {
        self.sequence += 1;
        let log = Log {
            sequence: self.sequence,
            time: now(),
            source: source.to_owned(),
            text: line.chars().take(4096).collect(),
        };
        let entries = self.logs.entry(id.to_owned()).or_default();
        if entries.len() >= CONSOLE_HISTORY {
            entries.pop_front();
        }
        entries.push_back(log);
    }
}

pub fn pipe(
    source: &'static str,
    reader: impl AsyncRead + Unpin + Send + 'static,
    redacted: Vec<String>,
    sink: impl Fn(&str, &str) + Send + Sync + 'static,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut reader = reader;
        let mut chunk = [0; 4096];
        let mut line = Vec::with_capacity(4096);
        let record = |bytes: &[u8]| {
            let mut text = String::from_utf8_lossy(bytes).trim().to_owned();
            if text.is_empty() {
                return;
            }
            for secret in &redacted {
                if !secret.is_empty() {
                    text = text.replace(secret, "[redacted]");
                }
            }
            sink(source, &text);
        };
        while let Ok(count) = reader.read(&mut chunk).await {
            if count == 0 {
                break;
            }
            for &byte in &chunk[..count] {
                if byte == b'\n' {
                    record(&line);
                    line.clear();
                } else if line.len() < 8192 {
                    line.push(byte);
                }
            }
        }
        record(&line);
    })
}
