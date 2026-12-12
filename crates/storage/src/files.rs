use crate::atomic_write;
use rustforge_core::{error, now, Profile, Result};
use serde::Serialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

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

pub fn backup(profile: &Profile) -> Result<String> {
    profile.local()?;
    let root = profile.root.canonicalize().map_err(error)?;
    let backups = scoped(&root, ".rustforge-backups")?;
    fs::create_dir_all(&backups).map_err(error)?;
    let filename = backups.join(format!(
        "{}-{}-{}.zip",
        profile.identity,
        now(),
        uuid::Uuid::new_v4()
    ));
    let temp = tempfile::NamedTempFile::new_in(&backups).map_err(error)?;
    let mut archive = ZipWriter::new(temp.reopen().map_err(error)?);
    let directories = [
        format!("server/{}", profile.identity),
        "oxide".into(),
        "carbon".into(),
        "HarmonyMods".into(),
    ];
    for path in directories {
        let full = scoped(&root, &path)?;
        if full.exists() {
            add_to_archive(&root, &full, &mut archive)?;
        }
    }
    archive.finish().map_err(error)?;
    temp.persist(&filename).map_err(error)?;
    Ok(filename.display().to_string())
}

pub fn restore_world(profile: &Profile, archive: &str) -> Result<String> {
    profile.local()?;
    if archive.contains(['/', '\\'])
        || !archive.starts_with(&format!("{}-", profile.identity))
        || !archive.ends_with(".zip")
    {
        return Err("Select a backup archive for this server.".into());
    }
    let root = profile.root.canonicalize().map_err(error)?;
    let snapshot = scoped(&root, &format!(".rustforge-backups/{archive}"))?;
    let staging = tempfile::tempdir_in(&root).map_err(error)?;
    extract(
        fs::File::open(snapshot).map_err(error)?,
        staging.path(),
        false,
    )?;
    let relative = format!("server/{}", profile.identity);
    let source = scoped(staging.path(), &relative)?;
    if !source.is_dir() {
        return Err("This archive does not contain the selected world.".into());
    }
    let destination = scoped(&root, &relative)?;
    let backup_path = backup(profile)?;
    fs::create_dir_all(destination.parent().ok_or("Missing world directory.")?).map_err(error)?;
    let trash = scoped(
        &root,
        &format!(".rustforge-trash/restore-{}", uuid::Uuid::new_v4()),
    )?;
    let had_world = destination.exists();
    if had_world {
        fs::create_dir_all(trash.parent().ok_or("Missing trash directory.")?).map_err(error)?;
        fs::rename(&destination, &trash).map_err(error)?;
    }
    if let Err(err) = fs::rename(&source, &destination) {
        if had_world {
            if let Err(rollback) = fs::rename(&trash, &destination) {
                return Err(format!("Restore failed: {err}. Rollback failed: {rollback}. Previous world: {}. Backup: {backup_path}", trash.display()));
            }
        }
        return Err(format!("Restore failed: {err}. Backup: {backup_path}"));
    }
    Ok(format!(
        "World restored. Previous world backup: {backup_path}"
    ))
}

fn add_to_archive(root: &Path, path: &Path, archive: &mut ZipWriter<fs::File>) -> Result<()> {
    let relative = path
        .strip_prefix(root)
        .map_err(error)?
        .to_string_lossy()
        .replace('\\', "/");
    scoped(root, &relative)?;
    let options = SimpleFileOptions::default()
        .large_file(true)
        .compression_method(zip::CompressionMethod::Deflated);
    if path.is_dir() {
        archive.add_directory(&relative, options).map_err(error)?;
        for child in fs::read_dir(path).map_err(error)? {
            add_to_archive(root, &child.map_err(error)?.path(), archive)?;
        }
    } else {
        archive.start_file(relative, options).map_err(error)?;
        std::io::copy(&mut fs::File::open(path).map_err(error)?, archive).map_err(error)?;
        archive.flush().map_err(error)?;
    }
    Ok(())
}

pub fn wipe(profile: &Profile, blueprints: bool) -> Result<String> {
    let backup = backup(profile)?;
    let identity = scoped(&profile.root, &format!("server/{}", profile.identity))?;
    let trash = scoped(
        &profile.root,
        &format!(".rustforge-trash/wipe-{}", uuid::Uuid::new_v4()),
    )?;
    fs::create_dir_all(&trash).map_err(error)?;
    let mut moved = Vec::new();
    for entry in fs::read_dir(&identity).map_err(error)? {
        let entry = entry.map_err(error)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let map = name.contains(".sav") || name.ends_with(".map");
        let blueprint = blueprints && name.starts_with("player.blueprints.");
        if (map || blueprint) && entry.file_type().map_err(error)?.is_file() {
            let original = scoped(
                &profile.root,
                &format!("server/{}/{name}", profile.identity),
            )?;
            let destination = trash.join(&name);
            if let Err(err) = fs::rename(&original, &destination) {
                for (original, destination) in moved.iter().rev() {
                    let _ = fs::rename(destination, original);
                }
                return Err(format!("Wipe interrupted: {err}. Backup: {backup}"));
            }
            moved.push((original, destination));
        }
    }
    Ok(format!(
        "Moved {} files to {}. Backup: {backup}",
        moved.len(),
        trash.display()
    ))
}
