use crate::{atomic_write, files::scoped};
use rustforge_core::{error, now, Profile, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

const MANIFEST: &str = ".rustforge-backup.json";
const JOURNAL: &str = ".rustforge-operation.json";
const LIMIT: u64 = 16 * 1024 * 1024 * 1024;
const ENTRIES: usize = 25_000;
pub const RETAIN: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    World,
    Full,
}

impl Scope {
    fn name(self) -> &'static str {
        match self {
            Self::World => "world",
            Self::Full => "full",
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Manifest {
    version: u8,
    scope: Scope,
    identity: String,
    framework: String,
    branch: String,
    created: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Archive {
    pub name: String,
    pub scope: &'static str,
    pub bytes: u64,
}

fn roots(profile: &Profile, scope: Scope) -> Vec<String> {
    let mut roots = vec![format!("server/{}", profile.identity)];
    if scope == Scope::Full {
        roots.extend(
            [
                "oxide/config",
                "oxide/plugins",
                "oxide/data",
                "oxide/lang",
                "carbon/configs",
                "carbon/plugins",
                "carbon/data",
                "carbon/lang",
                "carbon/modules",
                "HarmonyMods",
                ".rustforge-plugin-sources",
                ".rustforge-plugin-rollback",
            ]
            .into_iter()
            .map(str::to_owned),
        );
    }
    roots
}

fn own_name(profile: &Profile, name: &str) -> bool {
    !name.contains(['/', '\\'])
        && name.starts_with(&format!("{}-", profile.identity))
        && name.ends_with(".zip")
}

pub fn archives(profile: &Profile) -> Result<Vec<Archive>> {
    if !profile.root.is_dir() {
        return Ok(Vec::new());
    }
    let root = scoped(&profile.root, ".rustforge-backups")?;
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(root).map_err(error)? {
        let entry = entry.map_err(error)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !own_name(profile, &name) || !entry.file_type().map_err(error)?.is_file() {
            continue;
        }
        let meta = entry.metadata().map_err(error)?;
        let scope = [Scope::World, Scope::Full]
            .iter()
            .find(|scope| name.starts_with(&format!("{}-{}-", profile.identity, scope.name())))
            .map_or("legacy", |scope| scope.name());
        entries.push((
            meta.modified().ok(),
            Archive {
                name,
                scope,
                bytes: meta.len(),
            },
        ));
    }
    entries.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(b.1.name.cmp(&a.1.name)));
    Ok(entries.into_iter().map(|(_, archive)| archive).collect())
}

pub fn backup(profile: &Profile, scope: Scope) -> Result<String> {
    profile.local()?;
    let root = profile.root.canonicalize().map_err(error)?;
    let world = scoped(&root, &format!("server/{}", profile.identity))?;
    if !world.is_dir() {
        return Err("The instance has no world directory to back up.".into());
    }
    let output = scoped(&root, ".rustforge-backups")?;
    fs::create_dir_all(&output).map_err(error)?;
    let created = now();
    let name = format!(
        "{}-{}-{created}-{}.zip",
        profile.identity,
        scope.name(),
        uuid::Uuid::new_v4()
    );
    let temp = tempfile::NamedTempFile::new_in(&output).map_err(error)?;
    let mut writer = ZipWriter::new(temp.reopen().map_err(error)?);
    let manifest = Manifest {
        version: 1,
        scope,
        identity: profile.identity.clone(),
        framework: profile.framework.clone(),
        branch: profile.branch.clone(),
        created,
    };
    writer
        .start_file(MANIFEST, SimpleFileOptions::default())
        .map_err(error)?;
    writer
        .write_all(&serde_json::to_vec(&manifest).map_err(error)?)
        .map_err(error)?;
    let mut budget = (ENTRIES - 1, LIMIT - 4096);
    for relative in roots(profile, scope) {
        let path = scoped(&root, &relative)?;
        if path.exists() {
            append(&root, &path, &mut writer, &mut budget)?;
        }
    }
    writer.finish().map_err(error)?.sync_all().map_err(error)?;
    inspect(profile, temp.path(), None)?;
    let path = output.join(&name);
    temp.persist(&path).map_err(error)?;
    let warning = prune(profile, scope, &name)
        .err()
        .map(|err| format!(" Retention cleanup failed: {err}"))
        .unwrap_or_default();
    Ok(format!(
        "Verified {} backup: {}.{warning}",
        scope.name(),
        path.display()
    ))
}

fn prune(profile: &Profile, scope: Scope, just_created: &str) -> Result<()> {
    let prefix = format!("{}-{}-", profile.identity, scope.name());
    let expired = archives(profile)?
        .into_iter()
        .filter(|archive| {
            archive.name != just_created
                && archive
                    .name
                    .strip_prefix(&prefix)
                    .and_then(|name| name.strip_suffix(".zip"))
                    .and_then(|name| name.split_once('-'))
                    .is_some_and(|(stamp, id)| {
                        stamp.parse::<u64>().is_ok() && uuid::Uuid::parse_str(id).is_ok()
                    })
        })
        .skip(RETAIN - 1);
    for archive in expired {
        fs::remove_file(scoped(
            &profile.root,
            &format!(".rustforge-backups/{}", archive.name),
        )?)
        .map_err(error)?;
    }
    Ok(())
}

fn append(
    root: &Path,
    path: &Path,
    archive: &mut ZipWriter<fs::File>,
    budget: &mut (usize, u64),
) -> Result<()> {
    budget.0 = budget
        .0
        .checked_sub(1)
        .ok_or("The backup has too many entries.")?;
    let name = path
        .strip_prefix(root)
        .map_err(error)?
        .to_str()
        .ok_or("Unsupported backup path.")?
        .replace('\\', "/");
    let path = scoped(root, &name)?;
    let options = SimpleFileOptions::default()
        .large_file(true)
        .compression_method(zip::CompressionMethod::Deflated);
    if path.is_dir() {
        archive.add_directory(name, options).map_err(error)?;
        for child in fs::read_dir(path).map_err(error)? {
            append(root, &child.map_err(error)?.path(), archive, budget)?;
        }
    } else if path.is_file() {
        archive.start_file(name, options).map_err(error)?;
        let count = std::io::copy(
            &mut fs::File::open(path).map_err(error)?.take(budget.1 + 1),
            archive,
        )
        .map_err(error)?;
        budget.1 = budget
            .1
            .checked_sub(count)
            .ok_or("The expanded backup exceeds 16 GiB.")?;
    } else {
        return Err("The backup contains an unsupported file type.".into());
    }
    Ok(())
}

fn archive_path(profile: &Profile, name: &str) -> Result<std::path::PathBuf> {
    if !own_name(profile, name) {
        return Err("Select a backup archive for this server.".into());
    }
    scoped(&profile.root, &format!(".rustforge-backups/{name}"))
}

pub fn verify(profile: &Profile, name: &str) -> Result<String> {
    let scope = inspect(profile, &archive_path(profile, name)?, None)?;
    Ok(format!("Archive verified for {} restore.", scope.name()))
}

fn inspect(profile: &Profile, path: &Path, stage: Option<&Path>) -> Result<Scope> {
    let mut zip = ZipArchive::new(fs::File::open(path).map_err(error)?).map_err(error)?;
    if zip.len() > ENTRIES {
        return Err("The backup has too many entries.".into());
    }
    let manifest = match zip.by_name(MANIFEST) {
        Ok(mut entry) => {
            if entry.size() > 4096 || entry.is_symlink() {
                return Err("Invalid backup manifest.".into());
            }
            let mut contents = Vec::new();
            entry.read_to_end(&mut contents).map_err(error)?;
            Some(serde_json::from_slice::<Manifest>(&contents).map_err(error)?)
        }
        Err(zip::result::ZipError::FileNotFound) => None,
        Err(err) => return Err(error(err)),
    };
    if manifest
        .as_ref()
        .is_some_and(|m| m.version != 1 || m.identity != profile.identity)
    {
        return Err("The archive belongs to another instance identity or version.".into());
    }
    let scope = manifest.as_ref().map_or(Scope::World, |m| m.scope);
    if manifest.as_ref().is_some_and(|m| {
        m.scope == Scope::Full && (m.framework != profile.framework || m.branch != profile.branch)
    }) {
        return Err(
            "Select the archive's framework and Steam branch before restoring full server data."
                .into(),
        );
    }
    let roots = roots(profile, scope);
    let mut total = 0_u64;
    let mut world = false;
    let mut seen = std::collections::HashMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(error)?;
        if entry.is_symlink() {
            return Err("The backup contains a symbolic link.".into());
        }
        let relative = entry
            .enclosed_name()
            .ok_or("The backup contains an unsafe path.")?;
        if !relative.components().all(|part| matches!(part,std::path::Component::Normal(name) if !name.to_string_lossy().contains(':')&&!name.to_string_lossy().ends_with(['.',' ']))) {
            return Err("The backup contains an unsafe path.".into());
        }
        let name = relative
            .to_str()
            .ok_or("Unsupported backup path.")?
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_owned();
        if seen
            .insert(name.to_ascii_lowercase(), entry.is_dir())
            .is_some()
        {
            return Err("The backup contains conflicting paths.".into());
        }
        if name == MANIFEST {
            continue;
        }
        total = total
            .checked_add(entry.size())
            .filter(|&size| size <= LIMIT)
            .ok_or("The expanded backup exceeds 16 GiB.")?;
        let inside = |prefix: &str| {
            name == prefix
                || name
                    .strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        };
        let allowed = roots.iter().any(|root| inside(root));
        if manifest.is_some() && !allowed {
            return Err("The backup contains a file outside its declared scope.".into());
        }
        world |= inside(&roots[0]);
        if let Some(stage) = stage.filter(|_| allowed) {
            let output = scoped(stage, &name)?;
            if entry.is_dir() {
                fs::create_dir_all(output).map_err(error)?;
            } else {
                let parent = output.parent().ok_or("Invalid backup entry.")?;
                fs::create_dir_all(parent).map_err(error)?;
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(output)
                    .map_err(error)?;
                std::io::copy(&mut entry, &mut file).map_err(error)?;
                file.sync_all().map_err(error)?;
            }
        } else if !entry.is_dir() {
            std::io::copy(&mut entry, &mut std::io::sink()).map_err(error)?;
        }
    }
    if !world {
        return Err("This archive does not contain the selected world.".into());
    }
    for name in seen.keys() {
        let mut parent = Path::new(name).parent();
        while let Some(path) = parent {
            if path.as_os_str().is_empty() {
                break;
            }
            if seen.get(path.to_str().unwrap_or_default()) == Some(&false) {
                return Err("The backup contains a file where a directory is required.".into());
            }
            parent = path.parent();
        }
    }
    Ok(scope)
}

#[derive(Clone, Deserialize, Serialize)]
struct Step {
    from: String,
    to: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    id: String,
    pub action: String,
    pub cursor: usize,
    steps: Vec<Step>,
    pub rolling_back: bool,
    pub backup: String,
}

pub fn pending(profile: &Profile) -> Result<Option<Plan>> {
    if !profile.root.is_dir() {
        return Ok(None);
    }
    match fs::read(scoped(&profile.root, JOURNAL)?) {
        Ok(bytes) => {
            let plan: Plan = serde_json::from_slice(&bytes).map_err(error)?;
            if plan.cursor > plan.steps.len() || uuid::Uuid::parse_str(&plan.id).is_err() {
                return Err(
                    "The maintenance plan is invalid. Keep the saved files for recovery.".into(),
                );
            }
            Ok(Some(plan))
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(error(err)),
    }
}

fn save(profile: &Profile, plan: &Plan) -> Result<()> {
    atomic_write(
        &scoped(&profile.root, JOURNAL)?,
        &serde_json::to_vec_pretty(plan).map_err(error)?,
    )
}

fn begin(
    profile: &Profile,
    id: String,
    action: &str,
    backup: String,
    steps: Vec<Step>,
) -> Result<String> {
    let plan = Plan {
        id,
        action: action.into(),
        cursor: 0,
        steps,
        rolling_back: false,
        backup,
    };
    save(profile, &plan)?;
    run(profile, plan)
}

fn locations(profile: &Profile, step: &Step) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    Ok((
        scoped(&profile.root, &step.from)?,
        scoped(&profile.root, &step.to)?,
    ))
}

fn step_done(profile: &Profile, step: &Step) -> Result<bool> {
    let (from, to) = locations(profile, step)?;
    match (from.exists(), to.exists()) {
        (true, false) => Ok(false),
        (false, true) => Ok(true),
        _ => Err(format!(
            "Conflicting files for {} → {}. The recovery plan was kept.",
            step.from, step.to
        )),
    }
}

fn move_path(profile: &Profile, step: &Step, reverse: bool) -> Result<()> {
    if step_done(profile, step)? != reverse {
        return Ok(());
    }
    let (mut from, mut to) = locations(profile, step)?;
    if reverse {
        std::mem::swap(&mut from, &mut to);
    }
    fs::create_dir_all(to.parent().ok_or("Missing transfer directory.")?).map_err(error)?;
    fs::rename(from, to).map_err(error)
}

fn run(profile: &Profile, mut plan: Plan) -> Result<String> {
    if plan.rolling_back {
        while plan.cursor > 0 {
            move_path(profile, &plan.steps[plan.cursor - 1], true)?;
            plan.cursor -= 1;
            save(profile, &plan)?;
        }
    } else {
        while plan.cursor < plan.steps.len() {
            move_path(profile, &plan.steps[plan.cursor], false)?;
            plan.cursor += 1;
            save(profile, &plan)?;
        }
    }
    fs::remove_file(scoped(&profile.root, JOURNAL)?).map_err(error)?;
    Ok(format!(
        "{} {}. {}",
        plan.action,
        if plan.rolling_back {
            "rolled back"
        } else {
            "completed"
        },
        plan.backup
    ))
}

pub fn recover(profile: &Profile, rollback: bool) -> Result<String> {
    let mut plan = pending(profile)?.ok_or("No interrupted maintenance operation.")?;
    if rollback && !plan.rolling_back {
        if let Some(step) = plan.steps.get(plan.cursor) {
            if step_done(profile, step)? {
                plan.cursor += 1;
            }
        }
        plan.rolling_back = true;
        save(profile, &plan)?;
    }
    run(profile, plan)
}

fn new_operation(profile: &Profile) -> Result<(String, String)> {
    if pending(profile)?.is_some() {
        return Err("Resolve interrupted maintenance before changing world files.".into());
    }
    let id = uuid::Uuid::new_v4().to_string();
    Ok((id.clone(), format!(".rustforge-trash/operations/{id}")))
}

pub fn wipe(profile: &Profile, blueprints: bool) -> Result<String> {
    let (id, work) = new_operation(profile)?;
    let world = format!("server/{}", profile.identity);
    let mut steps = Vec::new();
    for entry in fs::read_dir(scoped(&profile.root, &world)?).map_err(error)? {
        let entry = entry.map_err(error)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let map = name.contains(".sav")
            || name.ends_with(".map")
            || name.ends_with(".navmesh")
            || name.starts_with("proceduralmap.") && name.ends_with(".dat");
        if entry.file_type().map_err(error)?.is_file()
            && (map || blueprints && name.starts_with("player.blueprints."))
        {
            let from = format!("{world}/{name}");
            scoped(&profile.root, &from)?;
            steps.push(Step {
                from,
                to: format!("{work}/previous/{name}"),
            });
        }
    }
    if steps.is_empty() {
        return Err("No world or blueprint files matched the wipe.".into());
    }
    let backup = backup(profile, Scope::World)?;
    begin(profile, id, "Wipe", backup, steps)
}

pub fn restore(profile: &Profile, name: &str) -> Result<String> {
    let (id, work) = new_operation(profile)?;
    let temporary = tempfile::tempdir_in(&profile.root).map_err(error)?;
    let scope = inspect(
        profile,
        &archive_path(profile, name)?,
        Some(temporary.path()),
    )?;
    let backup = if scoped(&profile.root, &format!("server/{}", profile.identity))?.is_dir() {
        backup(profile, scope)?
    } else {
        String::new()
    };
    let parent = scoped(&profile.root, &work)?;
    fs::create_dir_all(&parent).map_err(error)?;
    fs::rename(temporary.path(), parent.join("incoming")).map_err(error)?;
    let mut steps = Vec::new();
    for root in roots(profile, scope) {
        let incoming = format!("{work}/incoming/{root}");
        if scoped(&profile.root, &root)?.exists() {
            steps.push(Step {
                from: root.clone(),
                to: format!("{work}/previous/{root}"),
            });
        }
        if scoped(&profile.root, &incoming)?.exists() {
            steps.push(Step {
                from: incoming,
                to: root,
            });
        }
    }
    begin(profile, id, "Restore", backup, steps)
}
