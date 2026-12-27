#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use emberdeck::linkage::{CodeFile, Exclusions};
use emberdeck::storage::{BASELINES, CODE_RECORDS, CONFIG, DIRECTORY, PARTS, RECORDS, TERMS};
use emberdeck::{Code, Contents, File, Finding, Selection};
use serde::Serialize;

use super::store::{directory_present, entries, file_present, listed, storage};
use super::{failed, named, or_here, shown, unknown};

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
pub(super) fn inside(bundle: &Path, document: &Path) -> Option<String> {
    located(&fs::canonicalize(bundle).ok()?, document)
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
pub(super) fn selection(
    bundle: &Path,
    walked: &Path,
    contents: &Contents,
    path: &Path,
) -> Result<Selection, String> {
    recorded(bundle, walked, contents, path)
        .map(Selection::File)
        .or_else(|| inside(bundle, path).map(Selection::Document))
        .or_else(|| {
            located(walked, path)
                .filter(|file| !file.is_empty())
                .map(Selection::File)
        })
        .ok_or_else(|| unknown(path))
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn recorded(bundle: &Path, walked: &Path, contents: &Contents, path: &Path) -> Option<String> {
    let bundle = fs::canonicalize(bundle).ok()?;
    let above: Vec<&Path> = path.ancestors().skip(1).collect();
    above.into_iter().rev().find_map(|directory| {
        let rest = path.strip_prefix(directory).ok()?;
        let place = fs::canonicalize(or_here(directory)).ok()?.join(rest);
        if place.starts_with(&bundle) {
            return None;
        }
        let file = relative(walked, &place).ok()?;
        let record = format!("{CODE_RECORDS}{file}.json");
        contents
            .files
            .iter()
            .any(|stored| stored.path == record)
            .then_some(file)
    })
}

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
fn located(walked: &Path, path: &Path) -> Option<String> {
    relative(walked, &resolved(path)?).ok()
}

fn resolved(path: &Path) -> Option<PathBuf> {
    let Some((parent, name)) = path.parent().zip(path.file_name()) else {
        return fs::canonicalize(path).ok();
    };
    let directory = fs::canonicalize(or_here(parent))
        .ok()
        .or_else(|| resolved(parent))?;
    Some(directory.join(name))
}

// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
// @ed(54e2491d-9a06-4a94-95c7-48b68357359e)
pub(super) fn absent(path: &Path) -> bool {
    match fs::symlink_metadata(path.components().as_path()) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => path
            .parent()
            .is_some_and(|parent| or_here(parent).is_dir() || absent(parent)),
        _ => false,
    }
}

// @ed(138cf4a7-1fa9-455c-8286-0c62be5d86f2)
pub(super) fn unwritten(bundle: &Path) -> Result<Option<String>, String> {
    let place: PathBuf = bundle.components().collect();
    let absent = match fs::symlink_metadata(&place) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => error,
        _ => return Ok(None),
    };
    let (Some(Component::Normal(name)), Some(parent)) =
        (place.components().next_back(), place.parent())
    else {
        return Err(failed(bundle, absent));
    };
    let resolved = fs::canonicalize(or_here(parent))
        .map_err(|error| failed(bundle, error))?
        .join(name);
    match resolved.to_str() {
        Some(resolved) => Ok(Some(resolved.to_owned())),
        None => Err(not_utf8(&resolved)),
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(c4e9591e-1ca1-42eb-9561-110b228ca567)
pub(super) fn read_bundle(bundle: &Path) -> Result<Contents, String> {
    let mut contents = documents(bundle)?;
    if read_records(bundle, &mut contents)? {
        read_code_records(bundle, &storage(bundle, CODE_RECORDS), &mut contents.files)?;
    }
    Ok(contents)
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
// @ed(940b5a1c-a834-4ca6-a9b3-da46585ca334)
// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
fn read_documents(
    bundle: &Path,
    directory: &Path,
    contents: &mut Contents,
    unread: &mut Option<Vec<String>>,
) -> Result<(), String> {
    for (path, kind) in entries(directory)? {
        let name = below(bundle, &path)?;
        if name == Path::new(DIRECTORY) {
            continue;
        }
        let read = if kind.is_symlink() {
            utf8(name, &path).map(|name| contents.links.push(name))
        } else if kind.is_dir() {
            read_documents(bundle, &path, contents, unread)
        } else if kind.is_file() && File::is_read(&lossy(name)) {
            utf8(name, &path)
                .and_then(|name| read_file(&path, name))
                .map(|file| contents.files.push(file))
        } else {
            Ok(())
        };
        match (read, unread.as_mut()) {
            (Err(_), Some(unread)) => unread.push(lossy(name)),
            (read, _) => read?,
        }
    }
    Ok(())
}

pub(super) fn documents(bundle: &Path) -> Result<Contents, String> {
    let mut contents = Contents::default();
    read_documents(bundle, bundle, &mut contents, &mut None)?;
    Ok(contents)
}

fn read_file(path: &Path, name: String) -> Result<File, String> {
    fs::read(path)
        .map(|bytes| File { path: name, bytes })
        .map_err(|error| failed(path, error))
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn read_records(bundle: &Path, contents: &mut Contents) -> Result<bool, String> {
    if !directory_present(&bundle.join(DIRECTORY))? {
        return Ok(false);
    }
    let places: Vec<String> = contents
        .files
        .iter()
        .filter_map(|file| File::record_of(&file.path))
        .collect();
    for place in places {
        if stored(bundle, &place)? {
            contents.files.push(read_file(&bundle.join(&place), place)?);
        }
    }
    let baselines = storage(bundle, BASELINES);
    if directory_present(&baselines)? {
        for (path, _) in entries(&baselines)? {
            let name = lossy(below(bundle, &path)?);
            if File::is_read(&name) && file_present(&path)? {
                contents.files.push(read_file(&path, name)?);
            }
        }
    }
    for lists in [PARTS, TERMS] {
        contents.files.extend(read_lists(bundle, lists));
    }
    Ok(true)
}

// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn stored(bundle: &Path, place: &str) -> Result<bool, String> {
    let mut path = bundle.to_path_buf();
    let mut parts = Path::new(place).components().peekable();
    while let Some(part) = parts.next() {
        path.push(part);
        let present = if parts.peek().is_some() {
            directory_present(&path)?
        } else {
            file_present(&path)?
        };
        if !present {
            return Ok(false);
        }
    }
    Ok(true)
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn read_code_records(bundle: &Path, directory: &Path, files: &mut Vec<File>) -> Result<(), String> {
    let listed = while_present(|| directory_present(directory), || entries(directory))?;
    for (path, kind) in listed.into_iter().flatten() {
        let name = below(bundle, &path)?;
        if kind.is_dir() {
            read_code_records(bundle, &path, files)?;
        } else if kind.is_symlink() || File::is_read(&lossy(name)) {
            files.extend(while_present(
                || file_present(&path),
                || read_file(&path, utf8(name, &path)?),
            )?);
        }
    }
    Ok(())
}

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
fn while_present<T>(
    present: impl Fn() -> Result<bool, String>,
    read: impl FnOnce() -> Result<T, String>,
) -> Result<Option<T>, String> {
    if !present()? {
        return Ok(None);
    }
    match read() {
        Err(_) if !present()? => Ok(None),
        read => read.map(Some),
    }
}

// @ed(8b8a9682-4f0d-413f-a8a7-0210666c92dc)
// @ed(adb9a550-7e3e-4de8-b09e-39fcb2731e0a)
// @ed(b792c652-3f85-498e-9b9b-35d77dcf3767)
fn read_lists(bundle: &Path, lists: &str) -> Vec<File> {
    listed(&storage(bundle, lists))
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, kind)| kind.is_file())
        .filter_map(|(path, _)| {
            Some(File {
                path: lossy(below(bundle, &path).ok()?),
                bytes: fs::read(&path).unwrap_or_default(),
            })
        })
        .collect()
}

pub(super) struct Root {
    bundle: PathBuf,
    pub(super) walked: PathBuf,
    pub(super) shown: PathBuf,
}

// @ed(dc29ddad-2205-48d5-9abf-6e517b092bc8)
// @ed(cacea839-5109-4c43-b036-59d138029cee)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
pub(super) fn scan_root(bundle: &Path) -> Result<Root, String> {
    let resolved = fs::canonicalize(bundle).map_err(|error| failed(bundle, error))?;
    let walked = resolved
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| failed(bundle, "the bundle has no parent directory to scan"))?;
    let named = match bundle.components().next_back() {
        Some(Component::Normal(_)) => bundle.parent().map_or_else(PathBuf::new, Path::to_path_buf),
        _ => bundle.join(".."),
    };
    let shown = if fs::canonicalize(or_here(&named)).is_ok_and(|path| path == walked) {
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
    pub(super) code: Code,
    pub(super) left: Result<Vec<(PathBuf, Reason)>, Finding>,
}

// @ed(573c5e71-e694-4123-8212-1442d5d7fd3c)
fn read_source(path: &Path) -> io::Result<Option<Vec<u8>>> {
    emberdeck::linkage::read_text(fs::File::open(path)?)
}

// @ed(702912d0-30a0-4764-bb13-89ce8acd8554)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
fn read_exclusions(bundle: &Path) -> Result<Result<Exclusions, Finding>, String> {
    if !stored(bundle, CONFIG)? {
        return Ok(Ok(Exclusions::default()));
    }
    let config = bundle.join(CONFIG);
    fs::read(&config)
        .map(|bytes| emberdeck::linkage::exclusions(&bytes, &shown(bundle, CONFIG)))
        .map_err(|error| failed(&config, error))
}

struct Scanner<'scan> {
    root: &'scan Path,
    bundle: &'scan Path,
    exclusions: &'scan Exclusions,
    files: Vec<CodeFile>,
    left: Vec<(PathBuf, Reason)>,
}

impl Scanner<'_> {
    // @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
    // @ed(f10ddaf0-71a0-4b61-818c-1013d2dc7413)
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
        let entries = entries(directory)?;
        ignores.extend(gitignore(&entries)?.map(|ignore| (directory.to_path_buf(), ignore)));
        for (path, kind) in entries {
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
            .is_ok_and(|relative| self.exclusions.matched(relative, is_dir) == Some(true))
        {
            Some(Reason::Excluded)
        } else {
            None
        }
    }
}

// @ed(143e7404-1cfd-4e18-abc6-991e77e13f6c)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
fn gitignore(entries: &[(PathBuf, fs::FileType)]) -> Result<Option<Exclusions>, String> {
    entries
        .iter()
        .find(|(path, kind)| kind.is_file() && path.ends_with(".gitignore"))
        .map(|(path, _)| fs::read(path).map_err(|error| failed(path, error)))
        .transpose()
        .map(|bytes| bytes.map(|bytes| Exclusions::gitignore(&bytes)))
}

// @ed(cef27c49-6f62-4ddc-9ef8-0c6615ee3be9)
// @ed(dd46ac72-361a-4b1a-b5e0-959af7039cec)
// @ed(f92ca092-8772-4254-bdd8-3334f97e9fbf)
pub(super) fn read_code(bundle: &Path, root: Root) -> Result<Scan, String> {
    let Root {
        bundle: resolved,
        walked,
        shown,
    } = root;
    if shown.to_str().is_none() {
        return Err(not_utf8(&shown));
    }
    let (files, left) = match read_exclusions(bundle)? {
        Ok(exclusions) => {
            let mut scanner = Scanner {
                root: &walked,
                bundle: &resolved,
                exclusions: &exclusions,
                files: Vec::new(),
                left: Vec::new(),
            };
            scanner.enter(&walked, &mut Vec::new())?;
            (scanner.files, Ok(scanner.left))
        }
        Err(finding) => (Vec::new(), Err(finding)),
    };
    for place in files.iter().filter_map(CodeFile::record) {
        stored(bundle, &place)?;
    }
    Ok(Scan {
        code: Code {
            files,
            bundle: relative(&walked, &resolved)?,
            named: bundle.display().to_string(),
        },
        walked,
        shown,
        left,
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
        .ok_or_else(|| not_utf8(path))
}

// @ed(87496f59-108b-461f-9010-aca5a5ca9ad9)
fn not_utf8(path: &Path) -> String {
    format!("{}: the path is not UTF-8", named(path))
}

fn lossy(name: &Path) -> String {
    name.iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

// @ed(20098c69-d0d7-4bb9-9ad7-7f64a2d07ee6)
pub(super) fn bundle_lists(root: &Path, bundle: &str) -> Result<Option<emberdeck::Sync>, String> {
    let mut directory = root.to_path_buf();
    for part in Path::new(bundle).components() {
        directory.push(part);
        if !directory_present(&directory)? {
            return Ok(None);
        }
    }
    directory_present(&directory.join(DIRECTORY))?;
    for lists in [PARTS, TERMS] {
        listed(&storage(&directory, lists))?;
    }
    let mut contents = Contents::default();
    let mut unread = Some(Vec::new());
    read_documents(&directory, &directory, &mut contents, &mut unread)?;
    read_records(&directory, &mut contents)?;
    let unread = unread.unwrap_or_default();
    let recorded = unread.iter().find(|name| {
        File::record_of(name)
            .into_iter()
            .chain([format!("{RECORDS}{name}")])
            .any(|place| directory.join(place).symlink_metadata().is_ok())
    });
    let lists = match recorded {
        Some(name) => Err(name.clone()),
        None => emberdeck::lists(&contents, &unread),
    };
    lists
        .map(Some)
        .map_err(|name| format!("{}: cannot be read", named(&directory.join(name))))
}
