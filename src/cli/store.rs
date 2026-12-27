use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use emberdeck::storage::{CODE_RECORDS, DIRECTORY, LOCK, PARTS};

use super::{failed, named, warn};

pub(super) fn storage(bundle: &Path, directory: &str) -> PathBuf {
    bundle.join(directory.trim_end_matches('/'))
}

pub(super) fn file_present(path: &Path) -> Result<bool, String> {
    present(path, "a regular file", fs::Metadata::is_file)
}

pub(super) fn directory_present(path: &Path) -> Result<bool, String> {
    present(path, "a directory", fs::Metadata::is_dir)
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn present(path: &Path, wanted: &str, is: fn(&fs::Metadata) -> bool) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if is(&metadata) => Ok(true),
        Ok(_) => Err(format!(
            "{}: must be {wanted} of the bundle, not a symbolic link or anything else",
            named(path)
        )),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::InvalidFilename
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(failed(path, error)),
    }
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
pub(super) fn lock(bundle: &Path) -> Result<fs::File, String> {
    directory(bundle, Path::new(DIRECTORY))?;
    let lock = bundle.join(LOCK);
    file_present(&lock)?;
    let file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lock)
        .map_err(|error| failed(&lock, error))?;
    file.lock().map_err(|error| failed(&lock, error))?;
    Ok(file)
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
fn directory(bundle: &Path, inside: &Path) -> Result<PathBuf, String> {
    let mut directory = bundle.to_path_buf();
    for part in inside.components() {
        directory.push(part);
        match fs::create_dir(&directory) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                return Err(failed(&directory, error));
            }
            _ => {}
        }
        directory_present(&directory)?;
    }
    Ok(directory)
}

// @ed(1c584e50-31bd-455b-ad4a-386fe1a990d1)
pub(super) fn entries(directory: &Path) -> Result<Vec<(PathBuf, fs::FileType)>, String> {
    let mut entries = fs::read_dir(directory)
        .and_then(|entries| {
            entries
                .map(|entry| entry.and_then(|entry| Ok((entry.path(), entry.file_type()?))))
                .collect::<io::Result<Vec<_>>>()
        })
        .map_err(|error| failed(directory, error))?;
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    Ok(entries)
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub(super) fn listed(directory: &Path) -> Result<Vec<(PathBuf, fs::FileType)>, String> {
    if directory_present(directory)? {
        entries(directory)
    } else {
        Ok(Vec::new())
    }
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub(super) fn write_lists(bundle: &Path, lists: &[(String, Vec<u8>)]) {
    if let Err(error) = listed(&storage(bundle, PARTS)) {
        warn(&format!("every part list is skipped: {error}"));
        return;
    }
    for (place, bytes) in lists {
        skip(bundle, place, write_record(bundle, place, bytes));
    }
}

// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub(super) fn remove_lists(bundle: &Path, places: &[String]) {
    for place in places {
        skip(bundle, place, remove_file(&bundle.join(place)));
    }
}

fn skip(bundle: &Path, place: &str, result: Result<(), String>) {
    if let Err(error) = result {
        warn(&format!(
            "the list {} is skipped: {error}",
            named(&bundle.join(place))
        ));
    }
}

pub(super) fn remove_file(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|error| failed(path, error))
}

// @ed(f6f565d5-2a74-4546-b1d5-971f8720782f)
pub(super) fn remove_files(bundle: &Path, places: &[String]) -> Result<(), String> {
    let failures: Vec<String> = places
        .iter()
        .filter_map(|place| remove_file(&bundle.join(place)).err())
        .collect();
    if failures.is_empty() {
        return Ok(());
    }
    Err(failures.join("; "))
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
pub(super) fn write_record(bundle: &Path, place: &str, bytes: &[u8]) -> Result<(), String> {
    let place = Path::new(place);
    let target = bundle.join(place);
    let directory = directory(bundle, place.parent().unwrap_or(Path::new("")))?;
    write_atomically(&directory, &target, bytes)
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
pub(super) fn remove_record(bundle: &Path, place: &str) -> Result<(), String> {
    let place = Path::new(place);
    let target = bundle.join(place);
    directory(bundle, place.parent().unwrap_or(Path::new("")))?;
    remove_file(&target)?;
    for emptied in place
        .ancestors()
        .skip(1)
        .take_while(|ancestor| *ancestor != Path::new(CODE_RECORDS))
    {
        prune(&bundle.join(emptied))?;
    }
    Ok(())
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(dae96543-45a9-42bf-91ba-faea62812b41)
// @ed(7833cc72-20da-4a6c-81c4-fd532030f594)
// @ed(1cffc6ad-0e87-4ffe-8489-eef4febb1a89)
// @ed(9d793b8e-d43a-4489-899e-6b3df0e3c695)
pub(super) fn write_atomically(
    directory: &Path,
    target: &Path,
    bytes: &[u8],
) -> Result<(), String> {
    let existing = fs::metadata(target)
        .ok()
        .map(|metadata| metadata.permissions());
    let mut builder = tempfile::Builder::new();
    builder.prefix(".").suffix(".tmp");
    #[cfg(unix)]
    builder.permissions(
        existing
            .clone()
            .unwrap_or_else(|| std::os::unix::fs::PermissionsExt::from_mode(0o666)),
    );
    let mut file = builder
        .tempfile_in(directory)
        .map_err(|error| failed(target, error))?;
    file.write_all(bytes)
        .and_then(|()| file.as_file().sync_all())
        .map_err(|error| failed(target, error))?;
    if let Some(permissions) = existing {
        file.as_file()
            .set_permissions(permissions)
            .map_err(|error| failed(target, error))?;
    }
    file.persist(target)
        .map_err(|error| failed(target, error.error))?;
    Ok(())
}

pub(super) fn prune(directory: &Path) -> Result<bool, String> {
    let Err(error) = fs::remove_dir(directory) else {
        return Ok(true);
    };
    match fs::read_dir(directory).map(|mut entries| entries.next().is_none()) {
        Ok(true) => Err(failed(directory, error)),
        _ => Ok(false),
    }
}
