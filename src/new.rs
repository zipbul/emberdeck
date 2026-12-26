#[cfg(test)]
mod tests;

use std::path::{Component, Path};

use crate::Contents;
use crate::format::{self, ItemKind, Kind};
use crate::markdown::{self, Block, Body};
use crate::okf;
use crate::storage;
use crate::text;

const PROJECT: &str = "project.md";
const INDEX: &str = "index.md";
const LOG: &str = "log.md";

const PROJECT_TEMPLATE: &str = include_str!("../templates/project.md");
const DOMAIN_TEMPLATE: &str = include_str!("../templates/domain.md");
const FEATURE_TEMPLATE: &str = include_str!("../templates/feature.md");
const INDEX_TEMPLATE: &str = include_str!("../templates/index.md");
const LOG_TEMPLATE: &str = include_str!("../templates/log.md");

const SOURCE: [&str; 3] = ["{{source-id}}", "{{URL}}", "{{source title}}"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    kind: Kind,
    path: String,
}

impl Place {
    // @ed(89d22e48-e132-4232-8018-5606362d4ee2)
    #[must_use]
    pub fn project() -> Self {
        Self {
            kind: Kind::Project,
            path: PROJECT.to_owned(),
        }
    }

    // @ed(a87f039f-7828-4168-afc0-51b161cd89db)
    // @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
    pub fn domain(contents: &Contents, path: &str) -> Result<Self, String> {
        let directory = directory(contents, path)?;
        Self::named(Kind::Domain, &directory, last(&directory), path)
    }

    // @ed(5af0d1b7-a88b-44c7-9eed-08109d37a85d)
    // @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
    pub fn feature(contents: &Contents, domain: &str, name: &str) -> Result<Self, String> {
        let directory = directory(contents, domain)?;
        if Path::new(name).file_name() != Some(name.as_ref()) {
            return Err(format!("`{name}` is not one path segment"));
        }
        if name == last(&directory) {
            return Err(format!(
                "`{name}` is the last segment of `{domain}`, which names the Domain document"
            ));
        }
        Self::named(Kind::Feature, &directory, name, name)
    }

    // @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
    fn named(kind: Kind, directory: &str, name: &str, argument: &str) -> Result<Self, String> {
        let path = format!("{directory}/{name}.md");
        if okf::reserved(&path).is_some() {
            return Err(format!(
                "`{argument}` names `{path}`, a reserved file and no document"
            ));
        }
        Ok(Self { kind, path })
    }

    // @ed(90d66f08-e32f-4a71-8831-b3a88e153277)
    fn parents(&self) -> impl Iterator<Item = String> {
        format::structure::domains(&self.path).filter(|document| *document != self.path)
    }
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
fn directory(contents: &Contents, argument: &str) -> Result<String, String> {
    let mut parts = Vec::new();
    for component in Path::new(argument).components() {
        let inside = match component {
            Component::CurDir => true,
            Component::Normal(part) => {
                parts.extend(part.to_str());
                true
            }
            Component::ParentDir => parts.pop().is_some(),
            Component::RootDir | Component::Prefix(_) => false,
        };
        if !inside {
            return Err(format!(
                "`{argument}` is no path inside the bundle, relative to its root"
            ));
        }
    }
    let directory = parts.join("/");
    let reason = if directory.is_empty() {
        "names the bundle's root, no domain's directory"
    } else if storage::is_within(&directory, storage::DIRECTORY) {
        "is in `.emberdeck`, which holds no document"
    } else if contents
        .links
        .iter()
        .any(|link| storage::is_within(&directory, link))
    {
        "leads through a symbolic link, and emberdeck follows none in a bundle"
    } else {
        return Ok(directory);
    };
    Err(format!("`{argument}` {reason}"))
}

fn last(directory: &str) -> &str {
    directory.rsplit('/').next().unwrap_or_default()
}

// @ed(5d8c8eae-3940-416e-a4db-0da1b763d36f)
// @ed(54e2491d-9a06-4a94-95c7-48b68357359e)
// @ed(90d66f08-e32f-4a71-8831-b3a88e153277)
#[must_use]
pub fn refusal(contents: &Contents, place: &Place, bundle: &str) -> Vec<String> {
    let shown = |path: &str| Path::new(bundle).join(path).display().to_string();
    let (read, _) = crate::read(contents);
    let mut reasons = Vec::new();
    if read.paths.contains(&place.path) || contents.links.contains(&place.path) {
        reasons.push(format!("`{}` exists", shown(&place.path)));
    }
    if place.kind == Kind::Project {
        return reasons;
    }
    for file in [PROJECT, INDEX, LOG] {
        if !read.paths.contains(file) {
            reasons.push(format!("`{}` is missing", shown(file)));
        }
    }
    if !read.paths.contains(PROJECT) {
        reasons.push(format!(
            "start the bundle with `emberdeck new project --bundle {bundle}`"
        ));
    }
    for parent in place.parents() {
        if !read
            .documents
            .iter()
            .any(|document| document.kind == Kind::Domain && document.path == parent)
        {
            reasons.push(format!(
                "`{}` is missing or no Domain document",
                shown(&parent)
            ));
        }
    }
    reasons
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub before: Option<Vec<u8>>,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unusable {
    pub path: String,
    pub reason: &'static str,
}

impl Unusable {
    fn left_open(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            reason: "ends in a code or HTML block left open, which would take in what is added; close it, then run again",
        }
    }
}

// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
// @ed(a87f039f-7828-4168-afc0-51b161cd89db)
// @ed(5af0d1b7-a88b-44c7-9eed-08109d37a85d)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
pub fn document(contents: &Contents, place: &Place, date: &str) -> Result<Vec<Change>, Unusable> {
    let entered = |path: &str,
                   enter: &dyn Fn(&Page<'_>) -> Option<String>|
     -> Result<Change, Unusable> {
        let before = contents
            .files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.bytes.clone());
        let text =
            std::str::from_utf8(before.as_deref().unwrap_or_default()).map_err(|_| Unusable {
                path: path.to_owned(),
                reason: "is not UTF-8",
            })?;
        Ok(Change {
            path: path.to_owned(),
            after: enter(&Page::read(text)).ok_or_else(|| Unusable::left_open(path))?,
            before,
        })
    };
    Ok(vec![
        Change {
            path: place.path.clone(),
            before: None,
            after: skeleton(place.kind),
        },
        entered(INDEX, &|index| indexed(index, &place.path))?,
        entered(LOG, &|log| logged(log, date, &place.path))?,
    ])
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[must_use]
pub fn item(
    contents: &Contents,
    document: &str,
    kind: ItemKind,
    id: &str,
) -> Option<Result<Change, Unusable>> {
    let (read, _) = crate::read(contents);
    read.documents.iter().find(|known| known.path == document)?;
    let file = contents.files.iter().find(|file| file.path == document)?;
    let page = Page::read(std::str::from_utf8(&file.bytes).ok()?);
    let slot = format::slot(&page.body, kind);
    let skeleton = item_skeleton(slot.section, kind, id);
    let block = if slot.exists {
        skeleton
    } else {
        format!("# {}\n\n{skeleton}", slot.section)
    };
    let change = page
        .with(slot.before, &block)
        .map(|after| Change {
            path: document.to_owned(),
            before: Some(file.bytes.clone()),
            after,
        })
        .ok_or_else(|| Unusable::left_open(document));
    Some(change)
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
#[must_use]
pub fn id(random: [u8; 16]) -> String {
    let bits = u128::from_be_bytes(random);
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        bits >> 96,
        (bits >> 80) & 0xffff,
        (bits >> 64) & 0x0fff,
        (bits >> 48) & 0x3fff | 0x8000,
        bits & 0xffff_ffff_ffff
    )
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
fn skeleton(kind: Kind) -> String {
    let template = match kind {
        Kind::Project => PROJECT_TEMPLATE,
        Kind::Domain => DOMAIN_TEMPLATE,
        Kind::Feature => FEATURE_TEMPLATE,
    };
    let (opening, sections) = template.split_once("# Terms\n").unwrap_or_default();
    let notes = sections.lines().filter(|line| line.starts_with("[^"));
    let skeleton: String = opening
        .lines()
        .chain(notes)
        .filter(|line| !SOURCE.iter().any(|placeholder| line.contains(placeholder)))
        .flat_map(|line| [line, "\n"])
        .collect();
    let skeleton = skeleton.replace("sources:\nstatus:", "status:");
    format!("{}\n", skeleton.trim_end())
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
fn item_skeleton(section: &str, kind: ItemKind, id: &str) -> String {
    let (_, rest) = FEATURE_TEMPLATE
        .split_once(&format!("\n# {section}\n\n"))
        .unwrap_or_default();
    let (item, _) = rest.split_once("\n\n# ").unwrap_or_default();
    let optional = format!("- {}:", kind.optional());
    let skeleton: String = item
        .lines()
        .filter(|line| !line.starts_with(&optional))
        .flat_map(|line| [line, "\n"])
        .collect();
    skeleton.replace("{{uuid}}", id)
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
fn indexed(index: &Page<'_>, path: &str) -> Option<String> {
    let section = INDEX_TEMPLATE.replace("{{relative path}}", &okf::destination(INDEX, path));
    let (_, entry) = section.split_once("\n\n").unwrap_or_default();
    index.with(
        None,
        if index.headings().next().is_some() {
            entry
        } else {
            &section
        },
    )
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
fn logged(log: &Page<'_>, date: &str, path: &str) -> Option<String> {
    let (opening, _) = LOG_TEMPLATE.split_once("* **Update**").unwrap_or_default();
    let started = opening.replace("{{YYYY-MM-DD}}", date).replace(
        "{{what was created}}",
        &format!("`{}`", okf::destination(LOG, path)),
    );
    let (_, group) = started.split_once("\n\n").unwrap_or_default();
    let (_, entry) = group.split_once('\n').unwrap_or_default();
    let mut dated = log
        .headings()
        .skip_while(|(_, heading)| !okf::is_date(heading) || *heading > date);
    match dated.next() {
        Some((_, heading)) if heading == date => {
            log.with(dated.next().map(|(line, _)| line), entry)
        }
        Some((line, _)) => log.with(Some(line), group),
        None if log.headings().next().is_some() => log.with(None, group),
        None => log.with(None, &started),
    }
}

struct Page<'text> {
    text: &'text str,
    body: Body,
}

impl<'text> Page<'text> {
    fn read(text: &'text str) -> Self {
        Self {
            text,
            body: markdown::parse(okf::body(text), okf::body_line(text)),
        }
    }

    fn headings(&self) -> impl Iterator<Item = (usize, &str)> {
        self.body.blocks.iter().filter_map(|block| match block {
            Block::Heading { line, text, .. } => Some((*line, text.trim())),
            Block::List { .. } | Block::Definition { .. } | Block::Other { .. } => None,
        })
    }

    fn starts(&self, line: usize) -> bool {
        self.body.blocks.iter().any(|block| match block {
            Block::Heading { line: start, .. } => *start == line,
            Block::List { items, .. } => items.iter().any(|item| item.line == line),
            Block::Definition { .. } | Block::Other { .. } => false,
        })
    }

    // @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
    // @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
    fn with(&self, before: Option<usize>, block: &str) -> Option<String> {
        let is_content = |number: usize| {
            before.is_none_or(|before| number < before) && !self.body.defined.contains(&number)
        };
        let at = text::lines(self.text)
            .into_iter()
            .zip(1..)
            .filter(|((line, _), number)| is_content(*number) && !line.trim().is_empty())
            .last()
            .map_or(0, |((_, next), _)| next);
        let in_list = block.starts_with("* ")
            && self
                .body
                .blocks
                .iter()
                .rfind(|block| is_content(block.line()))
                .is_some_and(|block| matches!(block, Block::List { .. }));
        let (kept, rest) = self.text.split_at_checked(at).unwrap_or((self.text, ""));
        let mut written = kept.to_owned();
        if !(kept.is_empty() || kept.ends_with(['\n', '\r'])) {
            written.push('\n');
        }
        if !(kept.is_empty() || in_list) {
            written.push('\n');
        }
        let line = text::lines(&written).len().saturating_add(1);
        written.push_str(block);
        if !(rest.is_empty() || rest.starts_with(['\n', '\r'])) {
            written.push('\n');
        }
        written.push_str(rest);
        Page::read(&written).starts(line).then_some(written)
    }
}
