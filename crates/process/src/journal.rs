use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const FILE_LIMIT: u64 = 8 * 1024 * 1024;

pub struct Journal {
    path: PathBuf,
    file: Option<File>,
    length: u64,
}

impl Journal {
    pub fn start(path: PathBuf) -> io::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut journal = Self {
            path,
            file: None,
            length: 0,
        };
        journal.rotate()?;
        Ok(journal)
    }

    fn rotate(&mut self) -> io::Result<()> {
        self.file.take();
        if self.path.is_file() {
            let previous = self.path.with_extension("previous.log");
            if let Err(error) = fs::remove_file(&previous) {
                if error.kind() != io::ErrorKind::NotFound {
                    return Err(error);
                }
            }
            fs::rename(&self.path, previous)?;
        }
        self.file = Some(
            OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&self.path)?,
        );
        self.length = 0;
        Ok(())
    }

    pub fn record(&mut self, source: &str, line: &str) -> io::Result<()> {
        let record = format!("[{source}] {line}\n");
        if self.length + record.len() as u64 > FILE_LIMIT {
            self.rotate()?;
        }
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("Server log is closed"))?;
        file.write_all(record.as_bytes())?;
        self.length += record.len() as u64;
        Ok(())
    }

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        for log in [&path.with_extension("previous.log"), path] {
            match File::open(log) {
                Ok(file) => {
                    file.take(FILE_LIMIT).read_to_end(&mut bytes)?;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(error) => return Err(error),
            }
        }
        Ok(bytes)
    }
}
