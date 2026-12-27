use std::collections::BTreeMap;
use std::fs;
use std::io::{self, IsTerminal as _};
use std::path::{Path, PathBuf};

use emberdeck::install::{
    AGENTS, Change, Mode, OVERRIDE, Planned, RELEASED, SKILL_DIRECTORIES, SKILL_PREFIX, Snapshot,
    marked, paths, plan, skill_name,
};
use emberdeck::instructions::Role;
use emberdeck::storage::TERMS;

use super::files::{bundle_lists, scan_root};
use super::store::{
    entries, prune, remove_file, remove_lists, storage, write_atomically, write_lists,
};
use super::{Answer, Outcome, Stop, ask, failed, named, or_here, warn, write_lines};

// @ed(c3c5f199-19f4-4d95-ac4f-7a969ed09014)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
pub(crate) fn install(mode: &Mode<'_>) -> Answer {
    let root = Path::new(".");
    let (snapshot, targets) = snapshot(root)?;
    match planned(mode, &snapshot)? {
        Planned::Refused(refusal) => Err(Stop::Refused(refusal)),
        Planned::Open(open) => {
            write_lines([open.line()])?;
            Ok(Outcome::Fail)
        }
        Planned::Done(plan) => {
            if let Some(bundle) = plan.bundle.as_deref() {
                refuse_links_into(&root.join(bundle), &snapshot, &targets)?;
            }
            apply(root, &targets, &plan.changes)?;
            if let Some(bundle) = plan.bundle.as_deref() {
                sync_lists(root, bundle);
            }
            write_lines(plan.lines)?;
            Ok(Outcome::Pass)
        }
    }
}

// @ed(ab2a130e-d698-4e97-8f6a-5ebd0e7a10ec)
// @ed(f677cf74-d3c0-4443-938c-db6723b1d703)
fn planned(mode: &Mode<'_>, snapshot: &Snapshot) -> Result<Planned, String> {
    let first = plan(mode, snapshot, RELEASED, scanned)?;
    let (Mode::Install(request), Planned::Open(open)) = (mode, &first) else {
        return Ok(first);
    };
    if !(io::stdin().is_terminal() && io::stderr().is_terminal()) {
        return Ok(first);
    }
    match ask::answered(open, request)? {
        Some(answered) => plan(&Mode::Install(answered), snapshot, RELEASED, scanned),
        None => Ok(first),
    }
}

// @ed(f0d06884-b6fb-479f-ab51-32f1182012d5)
fn scanned(bundle: &str) -> Option<String> {
    let root = scan_root(Path::new(bundle)).ok()?;
    Some(or_here(&root.shown).display().to_string())
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
fn refuse_links_into(bundle: &Path, snapshot: &Snapshot, targets: &Targets) -> Result<(), String> {
    let Ok(bundle) = fs::canonicalize(bundle) else {
        return Ok(());
    };
    for name in &snapshot.linked {
        if targets
            .get(name)
            .is_some_and(|target| target.starts_with(&bundle))
        {
            return Err(refused(Path::new(name)));
        }
    }
    Ok(())
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
fn sync_lists(root: &Path, bundle: &str) {
    match bundle_lists(root, bundle) {
        Ok(Some(lists)) => {
            let bundle = root.join(bundle);
            write_lists(&bundle, &lists.written);
            remove_lists(&bundle, &lists.removed);
            let terms = storage(&bundle, TERMS);
            if let Err(error) = prune(&terms) {
                warn(&error);
            }
        }
        Ok(None) => {}
        Err(error) => warn(&format!("every part list is skipped: {error}")),
    }
}

type Targets = BTreeMap<String, PathBuf>;

struct InstructionFile {
    target: PathBuf,
    bytes: Vec<u8>,
    linked: bool,
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
// @ed(938c51b0-f1ec-456e-b19d-f5ed171048e9)
fn snapshot(root: &Path) -> Result<(Snapshot, Targets), String> {
    let mut snapshot = Snapshot::default();
    let mut targets = Targets::new();
    for path in paths() {
        if let Some(bytes) = owned_file(root, &path)? {
            snapshot.files.insert(path, bytes);
        }
    }
    let mut identities = Vec::new();
    for name in [AGENTS, OVERRIDE] {
        if let Some(file) = instruction_file(root, name)? {
            identities.push(identity(&file.target)?);
            if file.linked {
                snapshot.linked.insert(name.to_owned());
            }
            snapshot.files.insert(name.to_owned(), file.bytes);
            targets.insert(name.to_owned(), file.target);
        }
    }
    snapshot.same = matches!(identities.as_slice(), [first, second] if first == second);
    for directory in SKILL_DIRECTORIES {
        snapshot.stale.extend(stale_skills(root, directory)?);
    }
    Ok((snapshot, targets))
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn refused(path: &Path) -> String {
    format!(
        "{}: is a symbolic link or not of the kind emberdeck install writes there; replace it, then run again",
        named(path)
    )
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn owned_file(root: &Path, relative: &str) -> Result<Option<Vec<u8>>, String> {
    let target = root.join(relative);
    let mut current = root.to_path_buf();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        current.push(part);
        let Some(metadata) = stat(&current).map_err(|error| failed(&target, error))? else {
            return Ok(None);
        };
        let expected = if parts.peek().is_some() {
            metadata.is_dir()
        } else {
            metadata.is_file()
        };
        if !expected {
            return Err(refused(current.strip_prefix(root).unwrap_or(&current)));
        }
    }
    fs::read(&target)
        .map(Some)
        .map_err(|error| failed(&target, error))
}

fn stat(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

// @ed(3e0f1ab9-02c3-4c2d-b1a4-389142c0642d)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn instruction_file(root: &Path, name: &str) -> Result<Option<InstructionFile>, String> {
    let path = root.join(name);
    let Some(metadata) = stat(&path).map_err(|error| failed(&path, error))? else {
        return Ok(None);
    };
    let linked = metadata.is_symlink();
    let target = if linked {
        let base = fs::canonicalize(root).map_err(|error| failed(root, error))?;
        fs::canonicalize(&path)
            .ok()
            .filter(|target| target.starts_with(&base))
    } else {
        Some(path)
    }
    .filter(|target| target.is_file())
    .ok_or_else(|| refused(Path::new(name)))?;
    let bytes = fs::read(&target).map_err(|error| failed(&target, error))?;
    Ok(Some(InstructionFile {
        target,
        bytes,
        linked,
    }))
}

// @ed(66e54080-4a2e-4069-ad59-081ef9193c4c)
fn relink(source: &Path, link: &Path) -> Result<(), String> {
    let directory = link.parent().unwrap_or(Path::new("."));
    let staging = tempfile::Builder::new()
        .prefix(".emberdeck")
        .tempdir_in(directory)
        .map_err(|error| failed(link, error))?;
    let staged = staging.path().join(AGENTS);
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
    let current = Role::ALL.map(skill_name);
    let mut stale = Vec::new();
    for (entry, kind) in entries(&path)? {
        let Some(name) = entry
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
        else {
            continue;
        };
        if !kind.is_dir() || !name.starts_with(SKILL_PREFIX) || current.contains(&name) {
            continue;
        }
        let inside = entries(&entry)?;
        let skill = entry.join("SKILL.md");
        if !matches!(inside.as_slice(), [(only, kind)] if *only == skill && kind.is_file()) {
            continue;
        }
        let bytes = fs::read(&skill).map_err(|error| failed(&skill, error))?;
        let name = format!("{directory}/{name}");
        if marked(&format!("{name}/SKILL.md"), &bytes) {
            stale.push(name);
        }
    }
    Ok(stale)
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
fn apply(root: &Path, targets: &Targets, changes: &[Change]) -> Result<(), String> {
    let mut before: Vec<&str> = Vec::new();
    for change in changes {
        let (path, result) = match change {
            Change::Write(path, bytes) => {
                let own = root.join(path);
                let target = targets.get(path).unwrap_or(&own);
                (path, write_owned(target, bytes).map(|()| true))
            }
            Change::Link { path, source } => {
                let result = relink(&root.join(source), &root.join(path));
                (path, result.map(|()| true))
            }
            Change::Remove(path) => (path, remove_file(&root.join(path)).map(|()| true)),
            Change::Prune(path) => (path, prune(&root.join(path))),
        };
        match result {
            Ok(true) => before.push(path),
            Ok(false) => {}
            Err(error) => {
                let before = if before.is_empty() {
                    "nothing was changed before it".to_owned()
                } else {
                    format!("changed before it: {}", before.join(", "))
                };
                return Err(format!(
                    "{error}; {before}; run the command again to complete it"
                ));
            }
        }
    }
    Ok(())
}

// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
fn write_owned(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let directory = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(directory).map_err(|error| failed(target, error))?;
    write_atomically(directory, target, bytes)
}
