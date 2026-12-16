use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use emberdeck::storage::TERMS;

use super::files::{bundle_lists, entries};
use super::store::{prune, write_atomically};
use super::{failed, write_lines};
use crate::Outcome;

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
pub(crate) fn install(mode: emberdeck::install::Mode<'_>) -> Result<Outcome, String> {
    use emberdeck::install::Planned;
    let root = Path::new(".");
    let (snapshot, targets) = match snapshot(root)? {
        Inspected::Read(snapshot, targets) => (snapshot, targets),
        Inspected::Refused(refusal) => return Ok(Outcome::Refused(refusal)),
    };
    match emberdeck::install::plan(mode, &snapshot, emberdeck::install::RELEASED)? {
        Planned::Refused(refusal) => Ok(Outcome::Refused(refusal)),
        Planned::Unanswered(line) => {
            write_lines([line])?;
            Ok(Outcome::Fail)
        }
        Planned::Done(plan) => {
            let mut changes = plan.changes;
            if let Some(bundle) = plan.bundle.as_deref()
                && let Some(lists) = bundle_lists(root, bundle)
            {
                use emberdeck::install::Change;
                changes.extend(
                    lists
                        .written
                        .into_iter()
                        .map(|(place, bytes)| Change::Write(format!("{bundle}/{place}"), bytes)),
                );
                changes.extend(
                    lists
                        .removed
                        .into_iter()
                        .map(|place| Change::Remove(format!("{bundle}/{place}"))),
                );
                changes.push(Change::Prune(format!(
                    "{bundle}/{}",
                    TERMS.trim_end_matches('/')
                )));
            }
            apply(root, &targets, &changes)?;
            if snapshot.same
                && snapshot.linked.is_empty()
                && let (Some(source), Some(link)) = (
                    targets.get(emberdeck::install::OVERRIDE),
                    targets.get(emberdeck::install::AGENTS),
                )
            {
                relink(source, link)?;
            }
            write_lines(plan.lines)?;
            Ok(Outcome::Pass)
        }
    }
}

// @ed(c025ae98-c7c5-45f3-b1de-b208d9e6b04c)
pub(super) fn found(root: &Path) -> Result<emberdeck::install::Found, String> {
    match snapshot(root)? {
        Inspected::Read(snapshot, _) => emberdeck::install::found(&snapshot),
        Inspected::Refused(refusal) => Err(refusal),
    }
}

type Targets = BTreeMap<String, PathBuf>;

struct InstructionFile {
    target: PathBuf,
    bytes: Vec<u8>,
    linked: bool,
}

enum Inspected {
    Read(emberdeck::install::Snapshot, Targets),
    Refused(String),
}

enum Owned {
    Absent,
    Bytes(Vec<u8>),
    Refused(String),
}

enum InstructionRead {
    Absent,
    Present(InstructionFile),
    Refused(String),
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
fn snapshot(root: &Path) -> Result<Inspected, String> {
    let mut snapshot = emberdeck::install::Snapshot::default();
    let mut targets = Targets::new();
    for path in emberdeck::install::owned_paths() {
        match owned_file(root, &path)? {
            Owned::Bytes(bytes) => {
                snapshot.files.insert(path, bytes);
            }
            Owned::Absent => {}
            Owned::Refused(refusal) => return Ok(Inspected::Refused(refusal)),
        }
    }
    let mut identities = Vec::new();
    for name in [emberdeck::install::AGENTS, emberdeck::install::OVERRIDE] {
        match instruction_file(root, name)? {
            InstructionRead::Present(file) => {
                identities.push(identity(&file.target)?);
                if file.linked {
                    snapshot.linked.insert(name.to_owned());
                }
                snapshot.files.insert(name.to_owned(), file.bytes);
                targets.insert(name.to_owned(), file.target);
            }
            InstructionRead::Absent => {}
            InstructionRead::Refused(refusal) => return Ok(Inspected::Refused(refusal)),
        }
    }
    snapshot.same = matches!(identities.as_slice(), [first, second] if first == second);
    for directory in emberdeck::install::SKILL_DIRECTORIES {
        snapshot.stale.extend(stale_skills(root, directory)?);
    }
    Ok(Inspected::Read(snapshot, targets))
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(e550d6f2-dc51-40b6-bea9-4b12071b916e)
fn owned_file(root: &Path, relative: &str) -> Result<Owned, String> {
    let mut current = root.to_path_buf();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        current.push(part);
        let Some(metadata) = stat(&current)? else {
            return Ok(Owned::Absent);
        };
        let shown = current
            .strip_prefix(root)
            .unwrap_or(&current)
            .display()
            .to_string();
        if metadata.is_symlink() {
            return Ok(Owned::Refused(emberdeck::install::linked(&shown)));
        }
        if parts.peek().is_none() {
            if !metadata.is_file() {
                return Ok(Owned::Refused(emberdeck::install::foreign(&shown)));
            }
            return fs::read(&current)
                .map(Owned::Bytes)
                .map_err(|error| failed(&current, error));
        }
    }
    Ok(Owned::Absent)
}

fn stat(path: &Path) -> Result<Option<fs::Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(failed(path, error)),
    }
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
fn instruction_file(root: &Path, name: &str) -> Result<InstructionRead, String> {
    let path = root.join(name);
    let Some(metadata) = stat(&path)? else {
        return Ok(InstructionRead::Absent);
    };
    let linked = metadata.is_symlink();
    let target = if linked {
        let base = fs::canonicalize(root).map_err(|error| failed(root, error))?;
        match fs::canonicalize(&path) {
            Ok(target) if target.starts_with(&base) && target.is_file() => target,
            _ => return Ok(InstructionRead::Refused(emberdeck::install::linked(name))),
        }
    } else {
        path
    };
    let bytes = fs::read(&target).map_err(|error| failed(&target, error))?;
    Ok(InstructionRead::Present(InstructionFile {
        target,
        bytes,
        linked,
    }))
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
fn relink(source: &Path, link: &Path) -> Result<(), String> {
    if identity(source)? == identity(link)? {
        return Ok(());
    }
    let directory = link.parent().unwrap_or(Path::new("."));
    let staging = tempfile::Builder::new()
        .prefix(".emberdeck")
        .tempdir_in(directory)
        .map_err(|error| failed(link, error))?;
    let staged = staging.path().join(emberdeck::install::AGENTS);
    fs::hard_link(source, &staged).map_err(|error| failed(link, error))?;
    fs::rename(&staged, link).map_err(|error| failed(link, error))
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
fn identity(path: &Path) -> Result<String, String> {
    let metadata = fs::metadata(path).map_err(|error| failed(path, error))?;
    #[cfg(unix)]
    let found = {
        use std::os::unix::fs::MetadataExt as _;
        format!("{}:{}", metadata.dev(), metadata.ino())
    };
    #[cfg(not(unix))]
    let found = {
        let _ = metadata;
        fs::canonicalize(path)
            .map_err(|error| failed(path, error))?
            .display()
            .to_string()
    };
    Ok(found)
}

// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
fn stale_skills(root: &Path, directory: &str) -> Result<Vec<String>, String> {
    let path = root.join(directory);
    if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_dir()) {
        return Ok(Vec::new());
    }
    let current: Vec<String> = emberdeck::instructions::Role::ALL
        .iter()
        .map(|role| format!("{}{}", emberdeck::install::SKILL_PREFIX, role.word()))
        .collect();
    let mut stale = Vec::new();
    for (entry, kind) in entries(&path)? {
        let Some(name) = entry
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if !kind.is_dir()
            || !name.starts_with(emberdeck::install::SKILL_PREFIX)
            || current.contains(&name)
        {
            continue;
        }
        let inside = entries(&entry)?;
        let skill = entry.join("SKILL.md");
        let alone = matches!(inside.as_slice(), [(only, kind)] if *only == skill && kind.is_file());
        if alone
            && fs::read(&skill).is_ok_and(|bytes| {
                emberdeck::install::marked(&format!("{directory}/{name}/SKILL.md"), &bytes)
            })
        {
            stale.push(format!("{directory}/{name}"));
        }
    }
    Ok(stale)
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
fn apply(
    root: &Path,
    targets: &Targets,
    changes: &[emberdeck::install::Change],
) -> Result<(), String> {
    use emberdeck::install::Change;
    let mut written: Vec<&str> = Vec::new();
    for change in changes {
        let (path, result) = match change {
            Change::Write(path, bytes) => (
                path,
                targets.get(path).map_or_else(
                    || write_owned(&root.join(path), bytes),
                    |target| write_owned(target, bytes),
                ),
            ),
            Change::Remove(path) => {
                let target = root.join(path);
                (
                    path,
                    fs::remove_file(&target).map_err(|error| failed(&target, error)),
                )
            }
            Change::Prune(path) => (path, prune(&root.join(path))),
        };
        if let Err(error) = result {
            let before = if written.is_empty() {
                "nothing was changed before it".to_owned()
            } else {
                format!("changed before it: {}", written.join(", "))
            };
            return Err(format!(
                "{error}; {before}; run the command again to complete it"
            ));
        }
        written.push(path);
    }
    Ok(())
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
fn write_owned(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let directory = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(directory).map_err(|error| failed(directory, error))?;
    write_atomically(directory, target, bytes)
}
