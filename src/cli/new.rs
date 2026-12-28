use std::fs;
use std::path::{Path, PathBuf};

use emberdeck::Contents;
use emberdeck::format::ItemKind;
use emberdeck::new::{Change, Place, Unusable};
use serde::Serialize;

use super::files::{absent, documents, inside};
use super::store::{lock, remove_file, write_atomically};
use super::{Answer, Outcome, Stop, failed, named, now, shown, write_lines};

// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
// @ed(a87f039f-7828-4168-afc0-51b161cd89db)
// @ed(5af0d1b7-a88b-44c7-9eed-08109d37a85d)
// @ed(5d8c8eae-3940-416e-a4db-0da1b763d36f)
// @ed(54e2491d-9a06-4a94-95c7-48b68357359e)
// @ed(90d66f08-e32f-4a71-8831-b3a88e153277)
// @ed(851613e7-c78a-4afa-aa84-1076a2c098c9)
pub(crate) fn document(bundle: &str, place: impl Fn(&Contents) -> Result<Place, String>) -> Answer {
    let directory = Path::new(bundle);
    let at = now()?;
    let date = at.split('T').next().unwrap_or_default();
    create(directory, &[], || {
        let contents = if absent(directory) {
            Contents {
                named: bundle.to_owned(),
                ..Contents::default()
            }
        } else {
            place(&Contents::default())?;
            documents(directory)?
        };
        let place = place(&contents)?;
        let reasons = emberdeck::new::refusal(&contents, &place);
        if !reasons.is_empty() {
            return Err(Stop::Refused(reasons.join("; ")));
        }
        emberdeck::new::document(&contents, &place, date).map_err(|file| unusable(directory, &file))
    })
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
pub(crate) fn item(bundle: &str, kind: ItemKind, document: &Path) -> Answer {
    let mut random = [0; 16];
    getrandom::fill(&mut random).map_err(|error| format!("no random bytes for an ID: {error}"))?;
    let id = emberdeck::new::id(random);
    let directory = Path::new(bundle);
    create(directory, std::slice::from_ref(&id), || {
        let change = match inside(directory, document) {
            Some(path) => emberdeck::new::item(&documents(directory)?, &path, kind, &id),
            None => None,
        }
        .ok_or_else(|| {
            format!(
                "`{}` is no Project, Domain or Feature document of the bundle `{bundle}`",
                named(document)
            )
        })?
        .map_err(|file| unusable(directory, &file))?;
        Ok(vec![change])
    })
}

// @ed(138ea4c0-8b7a-42d3-839b-b6e7f6437481)
fn unusable(bundle: &Path, file: &Unusable) -> Stop {
    match file {
        Unusable::NotUtf8(path) => Stop::Failed(format!("{}: is not UTF-8", shown(bundle, path))),
        Unusable::LeftOpen(path) => Stop::Refused(format!(
            "{}: ends in a code or HTML block left open, which would take in what is added; close it, then run again",
            shown(bundle, path)
        )),
    }
}

#[derive(Serialize)]
struct Created<'line> {
    paths: Vec<String>,
    ids: &'line [String],
}

type Undo<'change> = Box<dyn FnOnce() -> Result<(), String> + 'change>;

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
// @ed(0bcf4221-3d87-4608-a171-3da6867ee749)
fn create(bundle: &Path, ids: &[String], plan: impl Fn() -> Result<Vec<Change>, Stop>) -> Answer {
    let mut changes = plan()?;
    let _lock = if bundle.is_dir() {
        let lock = lock(bundle)?;
        changes = plan()?;
        Some(lock)
    } else {
        None
    };
    let created = Created {
        paths: changes
            .iter()
            .map(|change| shown(bundle, &change.path))
            .collect(),
        ids,
    };
    let mut undo = Vec::new();
    changes
        .iter()
        .try_for_each(|change| write(bundle, change, &mut undo))
        .and_then(|()| write_lines([created]))
        .map_err(|error| {
            undo.into_iter()
                .rev()
                .filter_map(|undo: Undo<'_>| undo().err())
                .fold(error, |errors, error| format!("{errors}; {error}"))
        })?;
    Ok(Outcome::Pass)
}

// @ed(ed5eed5e-b37b-44c3-8eb5-2e587ea97f7f)
fn write<'change>(
    bundle: &Path,
    change: &'change Change,
    undo: &mut Vec<Undo<'change>>,
) -> Result<(), String> {
    let target = bundle.join(&change.path);
    let mut directory = PathBuf::new();
    for part in target.parent().unwrap_or(bundle).components() {
        directory.push(part);
        if !directory.is_dir() {
            fs::create_dir(&directory).map_err(|error| failed(&directory, error))?;
            let made = directory.clone();
            undo.push(Box::new(move || {
                fs::remove_dir(&made).map_err(|error| failed(&made, error))
            }));
        }
    }
    if change.before.is_none() && target.symlink_metadata().is_ok() {
        return Err(failed(
            &target,
            "exists, but not as a file read from the bundle",
        ));
    }
    write_atomically(&directory, &target, change.after.as_bytes())?;
    undo.push(match &change.before {
        Some(before) => Box::new(move || write_atomically(&directory, &target, before)),
        None => Box::new(move || remove_file(&target)),
    });
    Ok(())
}
