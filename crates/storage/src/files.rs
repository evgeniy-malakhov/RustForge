use crate::atomic_write;
use rustforge_core::{error, Profile, Result};
use serde::Serialize;
use std::{
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};
use zip::ZipArchive;

const TEXT_LIMIT: u64 = 2 * 1024 * 1024;

pub fn scoped(root: &Path, relative: &str) -> Result<PathBuf> {
    let mut location = root.canonicalize().map_err(error)?;
    let base = location.clone();
    for part in Path::new(relative).components() {
        let Component::Normal(name) = part else {
            return Err("Use a relative path inside the instance.".into());
        };
        let name_text = name.to_string_lossy();
        if name_text.contains(':') || name_text.ends_with(['.', ' ']) {
            return Err("Unsupported file name.".into());
        }
        location.push(name);
        match fs::symlink_metadata(&location) {
            Ok(metadata) => {
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if metadata.file_attributes() & 0x400 != 0 {
                        return Err(
                            "Linked files and folders are outside the file editor scope.".into(),
                        );
                    }
                }
                if metadata.is_symlink()
                    || !location.canonicalize().map_err(error)?.starts_with(&base)
                {
                    return Err(
                        "Linked files and folders are outside the file editor scope.".into(),
                    );
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(error(err)),
        }
    }
    Ok(location)
}

#[derive(Serialize)]
pub struct Entry {
    name: String,
    directory: bool,
    bytes: u64,
}

pub fn list(profile: &Profile, path: &str) -> Result<Vec<Entry>> {
    profile.local()?;
    let mut entries = Vec::new();
    for child in fs::read_dir(scoped(&profile.root, path)?).map_err(error)? {
        let child = child.map_err(error)?;
        let kind = child.file_type().map_err(error)?;
        entries.push(Entry {
            name: child.file_name().to_string_lossy().into_owned(),
            directory: kind.is_dir(),
            bytes: child.metadata().map_err(error)?.len(),
        });
        if entries.len() >= 10_000 {
            break;
        }
    }
    entries.sort_by(|a, b| {
        b.directory
            .cmp(&a.directory)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

fn text(path: &Path) -> Result<String> {
    let mut result = String::new();
    fs::File::open(path)
        .map_err(error)?
        .take(TEXT_LIMIT + 1)
        .read_to_string(&mut result)
        .map_err(error)?;
    if result.len() as u64 > TEXT_LIMIT || result.contains('\0') {
        return Err("The editor accepts UTF-8 text files up to 2 MiB.".into());
    }
    Ok(result)
}

pub fn read(profile: &Profile, path: &str) -> Result<String> {
    profile.local()?;
    text(&scoped(&profile.root, path)?)
}

pub fn write(profile: &Profile, path: &str, previous: Option<String>, content: &str) -> Result<()> {
    profile.local()?;
    let location = scoped(&profile.root, path)?;
    if content.len() as u64 > TEXT_LIMIT || content.contains('\0') {
        return Err("The editor accepts UTF-8 text files up to 2 MiB.".into());
    }
    if location
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        serde_json::from_str::<serde_json::Value>(content).map_err(error)?;
    }
    match previous {
        Some(previous) if text(&location)? != previous => {
            return Err("This file changed after it was opened. Reload it before editing.".into())
        }
        None if location.exists() => {
            return Err("This file already exists. Open it before replacing it.".into())
        }
        _ => {}
    }
    atomic_write(&location, content.as_bytes())
}

pub fn file_action(
    profile: &Profile,
    action: &str,
    path: &str,
    target: &str,
    bytes: &[u8],
) -> Result<()> {
    profile.local()?;
    if path.is_empty() {
        return Err("Choose a file or folder inside the instance.".into());
    }
    let location = scoped(&profile.root, path)?;
    match action {
        "mkdir" => fs::create_dir(&location).map_err(error),
        "upload" if !location.exists() && bytes.len() <= 32 * 1024 * 1024 => {
            atomic_write(&location, bytes)
        }
        "copy" | "move" => {
            let target = scoped(&profile.root, target)?;
            if target.exists() || target.starts_with(&location) {
                return Err("Choose a new destination outside the original path.".into());
            }
            if action == "move" {
                fs::rename(location, target).map_err(error)
            } else {
                copy_tree(&profile.root, &location, &target)
            }
        }
        "trash" => {
            let trash = scoped(&profile.root, ".rustforge-trash")?;
            fs::create_dir_all(&trash).map_err(error)?;
            if location == trash || location.starts_with(&trash) {
                return Err("Move items out of the trash to restore them.".into());
            }
            let name = location
                .file_name()
                .ok_or("Choose an item inside the instance.")?
                .to_string_lossy();
            fs::rename(
                &location,
                trash.join(format!("{}-{name}", uuid::Uuid::new_v4())),
            )
            .map_err(error)
        }
        "extract" => {
            let destination = scoped(&profile.root, target)?;
            require_new_folder(&destination)?;
            extract(
                fs::File::open(&location).map_err(error)?,
                &destination,
                false,
            )
            .map(|_| ())
        }
        _ => Err("Unsupported file operation or destination already exists.".into()),
    }
}

fn require_new_folder(path: &Path) -> Result<()> {
    fs::create_dir(path).map_err(error)
}

fn copy_tree(root: &Path, from: &Path, to: &Path) -> Result<()> {
    if from.is_dir() {
        require_new_folder(to)?;
        for child in fs::read_dir(from).map_err(error)? {
            let child = child.map_err(error)?;
            let from = child.path();
            let relative = from
                .strip_prefix(root.canonicalize().map_err(error)?)
                .map_err(error)?;
            scoped(root, &relative.to_string_lossy())?;
            copy_tree(root, &from, &to.join(child.file_name()))?;
        }
    } else {
        fs::copy(from, to).map_err(error)?;
    }
    Ok(())
}

pub fn extract(
    input: impl Read + std::io::Seek,
    root: &Path,
    overlay: bool,
) -> Result<Vec<String>> {
    let mut zip = ZipArchive::new(input).map_err(error)?;
    let mut files = Vec::new();
    let mut total = 0_u64;
    if zip.len() > 25_000 {
        return Err("Archive has too many entries.".into());
    }
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(error)?;
        if entry.is_symlink() {
            return Err("Archive contains a symbolic link.".into());
        }
        let name = entry
            .enclosed_name()
            .ok_or("Archive contains a path outside the destination.")?;
        let relative = name.to_string_lossy();
        let target = scoped(root, &relative)?;
        total = total.saturating_add(entry.size());
        if total > 2 * 1024 * 1024 * 1024 {
            return Err("Expanded archive exceeds 2 GiB.".into());
        }
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(error)?;
        } else {
            if target.exists() && (!overlay || preserve_framework_data(&name)) {
                if overlay {
                    continue;
                }
                return Err("Archive contains conflicting file names.".into());
            }
            let parent = target.parent().ok_or("Invalid archive path.")?;
            fs::create_dir_all(parent).map_err(error)?;
            let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(error)?;
            std::io::copy(&mut entry, &mut temp).map_err(error)?;
            temp.persist(target).map_err(error)?;
            files.push(relative.into_owned());
        }
    }
    Ok(files)
}

pub fn preserve_framework_data(path: &Path) -> bool {
    let normalized = path.to_string_lossy().replace('\\', "/").to_lowercase();
    [
        "oxide/config/",
        "oxide/data/",
        "oxide/plugins/",
        "oxide/lang/",
        "carbon/config",
        "carbon/data/",
        "carbon/plugins/",
        "carbon/lang/",
        "carbon/modules/",
    ]
    .iter()
    .any(|prefix| normalized.starts_with(prefix))
}
