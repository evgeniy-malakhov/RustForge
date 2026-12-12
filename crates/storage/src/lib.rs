pub mod files;
pub mod maintenance;

use rustforge_core::{error, Profile, Result};
use rustforge_scheduler::Schedule;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Store {
    pub profiles: Vec<Profile>,
    pub notes: HashMap<String, String>,
    pub jobs: Vec<Schedule>,
    pub running_intent: HashSet<String>,
}

pub struct Workspace {
    path: PathBuf,
    store: Mutex<Store>,
}

impl Workspace {
    pub fn open(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(&dir).map_err(error)?;
        let path = dir.join("workspace.json");
        let store = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(error)?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Store::default(),
            Err(err) => return Err(error(err)),
        };
        Ok(Self {
            path,
            store: Mutex::new(store),
        })
    }

    pub fn snapshot(&self) -> Result<Store> {
        Ok(self.store.lock().map_err(error)?.clone())
    }

    pub fn edit<T>(&self, edit: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
        let mut current = self.store.lock().map_err(error)?;
        let mut updated = current.clone();
        let result = edit(&mut updated)?;
        atomic_write(
            &self.path,
            &serde_json::to_vec_pretty(&updated).map_err(error)?,
        )?;
        *current = updated;
        Ok(result)
    }

    pub fn profile(&self, id: &str) -> Result<Profile> {
        self.store
            .lock()
            .map_err(error)?
            .profiles
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or("Instance not found.".into())
    }
}

pub fn credential(id: &str, kind: &str) -> Result<keyring::Entry> {
    keyring::Entry::new("RustForge", &format!("{id}-{kind}")).map_err(error)
}

pub fn secret(id: &str, kind: &str) -> Result<Option<String>> {
    match credential(id, kind)?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(error(err)),
    }
}

pub fn forget_secret(id: &str, kind: &str) -> Result<()> {
    match credential(id, kind)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(error(err)),
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or("Missing parent directory.")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(error)?;
    temp.write_all(bytes).map_err(error)?;
    temp.as_file().sync_all().map_err(error)?;
    temp.persist(path).map_err(error)?;
    Ok(())
}
