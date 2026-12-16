use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use emberdeck::linkage::Exclusions;
use emberdeck::storage::{CONFIG, DIRECTORY, PARTS, TERMS};
use emberdeck::{Code, File, Finding};
use serde::Serialize;

use super::store::{directory_present, file_present};
use super::{failed, named, or_here, unknown};

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
pub(super) fn inside(bundle: &Path, document: &Path) -> Option<String> {
    fs::canonicalize(bundle)
        .ok()
        .and_then(|base| located(&base, document))
        .filter(|path| !path.is_empty())
}

pub(super) fn scanned(walked: &Path, path: &Path) -> Result<String, String> {
    located(walked, path).ok_or_else(|| unknown(path))
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn located(walked: &Path, path: &Path) -> Option<String> {
    relative(walked, &resolved(path)?).ok()
}

fn resolved(path: &Path) -> Option<PathBuf> {
    let mut rest = Vec::new();
    let mut existing = path;
    let resolved = loop {
        let name = existing.file_name()?;
        rest.push(name);
        existing = existing.parent()?;
        let directory = or_here(existing);
        if let Ok(resolved) = fs::canonicalize(directory) {
            break resolved;
        }
    };
    Some(
        rest.iter()
            .rev()
            .fold(resolved, |resolved, name| resolved.join(name)),
    )
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
pub(super) fn read_bundle(bundle: &Path) -> Result<Vec<File>, String> {
    gathered(bundle, &mut None)
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
fn gathered(bundle: &Path, skipped: &mut Option<Vec<String>>) -> Result<Vec<File>, String> {
    utf8_bundle(bundle)?;
    let mut files = Vec::new();
    let mut records = Vec::new();
    read(bundle, bundle, &mut files, &mut records, skipped)?;
    let held = emberdeck::storage::RECORDS.trim_end_matches('/');
    if skipped.iter().flatten().any(|unread| {
        emberdeck::storage::is_within(held, unread) || emberdeck::storage::is_within(unread, held)
    }) {
        return Err(format!("{}: cannot be read", named(&bundle.join(held))));
    }
    let documents: BTreeSet<String> = files.iter().map(|file| file.path.clone()).collect();
    for (relative, path) in records {
        let Some(document) = File::record_of(&relative) else {
            continue;
        };
        if skipped
            .iter()
            .flatten()
            .any(|unread| emberdeck::storage::is_within(document, unread))
        {
            return Err(format!("{}: cannot be read", named(&bundle.join(document))));
        }
        if documents.contains(document) {
            files.push(File {
                bytes: fs::read(&path).map_err(|error| failed(&path, error))?,
                path: relative,
            });
        }
    }
    Ok(files)
}

// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
pub(super) fn utf8_bundle(bundle: &Path) -> Result<(), String> {
    match bundle.to_str() {
        Some(_) => Ok(()),
        None => Err(format!("{}: the path is not UTF-8", named(bundle))),
    }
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

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
fn read(
    root: &Path,
    directory: &Path,
    files: &mut Vec<File>,
    records: &mut Vec<(String, PathBuf)>,
    skipped: &mut Option<Vec<String>>,
) -> Result<(), String> {
    let found = match (entries(directory), skipped.as_mut()) {
        (Ok(found), _) => found,
        (Err(_), Some(unread)) => {
            unread.push(lossy(below(root, directory)?));
            return Ok(());
        }
        (Err(error), _) => return Err(error),
    };
    for (path, kind) in found {
        if kind.is_dir() {
            let listing = below(root, &path).is_ok_and(|name| {
                [PARTS, TERMS]
                    .iter()
                    .any(|lists| name == Path::new(lists.trim_end_matches('/')))
            });
            match read(root, &path, files, records, skipped) {
                Err(_) if listing => {}
                read => read?,
            }
        } else if kind.is_file() {
            let name = below(root, &path)?;
            let shown = lossy(name);
            if File::is_read(&shown) {
                let relative = match utf8(name, &path) {
                    Ok(relative) => relative,
                    Err(_) if shown.starts_with(emberdeck::storage::RECORDS) => continue,
                    Err(reason) => return Err(reason),
                };
                if relative.starts_with(emberdeck::storage::RECORDS) {
                    records.push((relative, path));
                } else {
                    let bytes = match fs::read(&path) {
                        Ok(bytes) => bytes,
                        Err(_) if File::is_list(&relative) => Vec::new(),
                        Err(error) => match skipped.as_mut() {
                            Some(unread) => {
                                unread.push(relative);
                                continue;
                            }
                            None => return Err(failed(&path, error)),
                        },
                    };
                    files.push(File {
                        path: relative,
                        bytes,
                    });
                }
            }
        }
    }
    Ok(())
}

struct Root {
    bundle: PathBuf,
    walked: PathBuf,
    shown: PathBuf,
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
fn scan_root(bundle: &Path, absent: bool) -> Result<Root, String> {
    let resolved = if absent {
        let missing = || {
            format!(
                "{}: neither the bundle nor the directory that holds it exists",
                bundle.display()
            )
        };
        let name = bundle.file_name().ok_or_else(missing)?;
        fs::canonicalize(or_here(bundle.parent().unwrap_or(Path::new(""))))
            .map_err(|_| missing())?
            .join(name)
    } else {
        fs::canonicalize(bundle).map_err(|error| failed(bundle, error))?
    };
    let walked = resolved.parent().map(Path::to_path_buf).ok_or_else(|| {
        format!(
            "{}: the bundle has no parent directory to scan",
            bundle.display()
        )
    })?;
    let named = match bundle.components().next_back() {
        Some(Component::Normal(_)) => bundle.parent().map_or_else(PathBuf::new, Path::to_path_buf),
        _ => bundle.join(".."),
    };
    let lexical = or_here(&named);
    let shown = if fs::canonicalize(lexical).is_ok_and(|path| path == walked) {
        named
    } else {
        walked.clone()
    };
    Ok(Root {
        bundle: resolved,
        walked,
        shown,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Reason {
    Ignored,
    Excluded,
    Binary,
    SymbolicLink,
    Repository,
    Other,
}

const REASONS: [Reason; 6] = [
    Reason::Ignored,
    Reason::Excluded,
    Reason::Binary,
    Reason::SymbolicLink,
    Reason::Repository,
    Reason::Other,
];

// @ed(8ffc24c8-369f-4d8d-89b1-5903d465038f)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
pub(super) fn left_out(
    left: Vec<(PathBuf, Reason)>,
    walked: &Path,
    root: &Path,
) -> Result<BTreeMap<Reason, Vec<String>>, String> {
    let mut out: BTreeMap<Reason, Vec<String>> = REASONS
        .into_iter()
        .map(|reason| (reason, Vec::new()))
        .collect();
    for (path, reason) in left {
        out.entry(reason)
            .or_default()
            .push(root.join(relative(walked, &path)?).display().to_string());
    }
    Ok(out)
}

pub(super) struct Scan {
    pub(super) walked: PathBuf,
    pub(super) shown: PathBuf,
    pub(super) bundle: String,
    pub(super) read: Result<Walked, Finding>,
}

pub(super) struct Walked {
    pub(super) code: Code,
    pub(super) left: Vec<(PathBuf, Reason)>,
}

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
fn read_source(path: &Path) -> io::Result<Option<Vec<u8>>> {
    emberdeck::linkage::read_text(fs::File::open(path)?)
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn read_exclusions(bundle: &Path) -> Result<Result<Exclusions, Finding>, String> {
    let config = bundle.join(CONFIG);
    if !directory_present(&bundle.join(DIRECTORY))? || !file_present(&config)? {
        return Ok(Ok(Exclusions::default()));
    }
    fs::read(&config)
        .map(|bytes| emberdeck::linkage::exclusions(&bytes))
        .map_err(|error| failed(&config, error))
}

struct Scanner<'scan> {
    root: &'scan Path,
    bundle: &'scan Path,
    exclusions: &'scan Exclusions,
    files: Vec<emberdeck::linkage::CodeFile>,
    left: Vec<(PathBuf, Reason)>,
}

impl Scanner<'_> {
    // @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
    // @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
    // @ed(3d87baab-f540-46dd-a63f-5dc64173706b)
    // @ed(0110e735-53a6-47a1-b799-16e07ffae954)
    // @ed(56a90265-ab87-4298-8980-213003e54a17)
    // @ed(0612ca43-08b1-4e74-b669-9bdcd08a3801)
    // @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
    fn enter(
        &mut self,
        directory: &Path,
        ignores: &mut Vec<(PathBuf, Exclusions)>,
    ) -> Result<(), String> {
        let depth = ignores.len();
        ignores.extend(gitignore(directory)?);
        for (path, kind) in entries(directory)? {
            let is_dir = kind.is_dir();
            if is_dir && (path == self.bundle || path.file_name() == Some(".git".as_ref())) {
                continue;
            }
            if let Some(reason) = self.reason(&path, is_dir, ignores) {
                self.left.push((path, reason));
            } else if is_dir {
                self.enter(&path, ignores)?;
            } else if kind.is_file() {
                match read_source(&path).map_err(|error| failed(&path, error))? {
                    Some(bytes) => self.files.push(emberdeck::linkage::scan(
                        relative(self.root, &path)?,
                        &bytes,
                    )),
                    None => self.left.push((path, Reason::Binary)),
                }
            } else if kind.is_symlink() {
                self.left.push((path, Reason::SymbolicLink));
            } else {
                self.left.push((path, Reason::Other));
            }
        }
        ignores.truncate(depth);
        Ok(())
    }

    fn reason(
        &self,
        path: &Path,
        is_dir: bool,
        ignores: &[(PathBuf, Exclusions)],
    ) -> Option<Reason> {
        let is_ignored = ignores.iter().rev().find_map(|(directory, ignore)| {
            path.strip_prefix(directory)
                .ok()
                .and_then(|relative| ignore.matched(relative, is_dir))
        }) == Some(true);
        if is_ignored {
            Some(Reason::Ignored)
        } else if is_dir && path.join(".git").symlink_metadata().is_ok() {
            Some(Reason::Repository)
        } else if path
            .strip_prefix(self.root)
            .is_ok_and(|relative| self.exclusions.excludes(relative, is_dir))
        {
            Some(Reason::Excluded)
        } else {
            None
        }
    }
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
fn gitignore(directory: &Path) -> Result<Option<(PathBuf, Exclusions)>, String> {
    let path = directory.join(".gitignore");
    if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
        return Ok(None);
    }
    let bytes = fs::read(&path).map_err(|error| failed(&path, error))?;
    Ok(Some((
        directory.to_path_buf(),
        Exclusions::gitignore(&bytes),
    )))
}

// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
pub(super) fn read_code(bundle: &Path, absent: bool) -> Result<Scan, String> {
    let Root {
        bundle: resolved,
        walked,
        shown,
    } = scan_root(bundle, absent)?;
    let inside = relative(&walked, &resolved)?;
    let read = match read_exclusions(bundle)? {
        Ok(exclusions) => Ok(walk(&walked, &resolved, &exclusions, &inside)?),
        Err(finding) => Err(finding),
    };
    Ok(Scan {
        walked,
        shown,
        bundle: inside,
        read,
    })
}

fn walk(
    walked: &Path,
    bundle: &Path,
    exclusions: &Exclusions,
    inside: &str,
) -> Result<Walked, String> {
    let mut scanner = Scanner {
        root: walked,
        bundle,
        exclusions,
        files: Vec::new(),
        left: Vec::new(),
    };
    scanner.enter(walked, &mut Vec::new())?;
    Ok(Walked {
        code: Code {
            files: scanner.files,
            bundle: inside.to_owned(),
        },
        left: scanner.left,
    })
}

fn relative(root: &Path, path: &Path) -> Result<String, String> {
    utf8(below(root, path)?, path)
}

fn below<'path>(root: &Path, path: &'path Path) -> Result<&'path Path, String> {
    path.strip_prefix(root).map_err(|_| {
        format!(
            "{}: the path is not inside {}",
            path.display(),
            root.display()
        )
    })
}

fn utf8(name: &Path, path: &Path) -> Result<String, String> {
    name.iter()
        .map(|part| part.to_str())
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
        .ok_or_else(|| format!("{}: the path is not UTF-8", named(path)))
}

fn lossy(name: &Path) -> String {
    name.iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub(super) fn bundle_lists(root: &Path, bundle: &str) -> Option<emberdeck::Sync> {
    let mut directory = root.to_path_buf();
    for part in Path::new(bundle).components() {
        directory.push(part);
        if !fs::symlink_metadata(&directory).is_ok_and(|metadata| metadata.is_dir()) {
            return None;
        }
    }
    for inside in [DIRECTORY, PARTS, TERMS] {
        directory_present(&directory.join(inside.trim_end_matches('/'))).ok()?;
    }
    let mut skipped = Some(Vec::new());
    let files = gathered(&directory, &mut skipped).ok()?;
    emberdeck::lists(&files, &skipped.unwrap_or_default())
}
