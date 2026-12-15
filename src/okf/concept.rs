#[cfg(test)]
mod tests;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use saphyr::MarkedYaml;
use unicase::UniCase;

use super::frontmatter::{self, Count, Frontmatter, Split};
use super::managed::{self, Managed};
use super::time::Timestamp;
use super::{Cite, Link, Problem, Report};
use crate::finding::Check;
use crate::markdown::{self, Block, Body, Code};

const NO_TYPE: &str = "the frontmatter has no non-empty string `type`";

pub const ATTESTED_COMPUTATION: &str = "Attested Computation";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FrontmatterScalar {
    pub(crate) line: usize,
    pub(crate) text: String,
    pub(crate) written: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Concept {
    pub id: String,
    pub(crate) scalars: Vec<FrontmatterScalar>,
    pub(crate) sources_read: bool,
    pub(crate) body: markdown::Body,
    pub links: Vec<Link>,
    pub kind: String,
    pub(crate) kind_line: usize,
    pub title: Option<String>,
    pub description: Option<String>,
    pub resource: Option<String>,
    pub tags: Vec<String>,
    pub sources: Vec<Source>,
    pub usage_window: Option<Window>,
    pub generated: Option<Generated>,
    pub verified: Vec<Verification>,
    pub status: Status,
    pub stale_after: Option<Timestamp>,
    pub timestamp: Option<String>,
}

impl Concept {
    #[must_use]
    pub fn path(&self) -> String {
        format!("{}.md", self.id)
    }

    pub(crate) fn source(&self, label: &str) -> Option<&Source> {
        let label = markdown::footnote_label(label);
        self.sources.iter().find(|source| {
            source
                .id
                .as_deref()
                .is_some_and(|id| markdown::footnote_label(id) == label)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: Option<String>,
    pub resource: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub last_modified: Option<Timestamp>,
    pub usage_window: Option<Window>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub from: Timestamp,
    pub to: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    pub by: String,
    pub at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verification {
    pub by: String,
    pub at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    Stable,
    Deprecated,
    Other,
}

pub(crate) struct Decoded {
    pub(crate) concept: Option<Concept>,
    pub(crate) managed: Managed,
    pub(crate) problems: Vec<Problem>,
}

pub(crate) fn parse(path: &str, text: &str) -> Decoded {
    let mut report = Report::default();
    let (concept, managed) = match read(text, &mut report) {
        Some((split, frontmatter)) => {
            let mut decoder = Decoder {
                report: &mut report,
                frontmatter: &frontmatter,
                source_labels: BTreeMap::new(),
                unread: BTreeSet::new(),
            };
            (
                decoder.concept(path, &split),
                managed::managed(text, &frontmatter),
            )
        }
        None => (None, Managed::default()),
    };
    Decoded {
        concept,
        managed,
        problems: report.problems,
    }
}

type Node<'input> = MarkedYaml<'input>;

#[derive(Clone, Copy)]
struct Rule {
    check: Check,
    cite: Cite<'static>,
}

const NAME: Rule = Rule {
    check: Check::OkfField,
    cite: Cite::Okf("§4.1"),
};
const TAGS: Rule = Rule {
    check: Check::OkfField,
    cite: Cite::Okf("§4.1"),
};
const SOURCES: Rule = Rule {
    check: Check::OkfSources,
    cite: Cite::Okf("§5.1"),
};
const SOURCES_STRICT: Rule = Rule {
    check: Check::OkfSources,
    cite: Cite::Strict("§5.1"),
};
const AUTHOR: Rule = Rule {
    check: Check::OkfSources,
    cite: Cite::Okf("§5.1, §7"),
};
const TRUST: Rule = Rule {
    check: Check::OkfTrust,
    cite: Cite::Okf("§5.2"),
};
const ACTOR: Rule = Rule {
    check: Check::OkfTrust,
    cite: Cite::Okf("§7"),
};
const STATUS: Rule = Rule {
    check: Check::OkfLifecycle,
    cite: Cite::Okf("§5.4"),
};
const STALE: Rule = Rule {
    check: Check::OkfLifecycle,
    cite: Cite::Okf("§5.5"),
};
const COMPUTATION: Rule = Rule {
    check: Check::OkfComputation,
    cite: Cite::Okf("§10.2"),
};
const COMPUTATION_BODY: Rule = Rule {
    check: Check::OkfComputation,
    cite: Cite::Okf("§10.3"),
};
const LEGACY: Rule = Rule {
    check: Check::OkfLegacy,
    cite: Cite::Strict("§13.1"),
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    Key(String),
    Index(usize),
}

// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Path(Vec<Step>);

impl Path {
    pub(crate) fn child(&self, key: &str) -> Self {
        self.then(Step::Key(key.to_owned()))
    }

    pub(crate) fn item(&self, index: usize) -> Self {
        self.then(Step::Index(index))
    }

    fn then(&self, step: Step) -> Self {
        let mut steps = self.0.clone();
        steps.push(step);
        Self(steps)
    }
}

impl fmt::Display for Path {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("`")?;
        for (position, step) in self.0.iter().enumerate() {
            match step {
                Step::Key(key) if position == 0 => formatter.write_str(key)?,
                Step::Key(key) => write!(formatter, ".{key}")?,
                Step::Index(index) => write!(formatter, "[{index}]")?,
            }
        }
        formatter.write_str("`")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Presence {
    Optional,
    Required,
}

// @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
fn read<'text>(
    text: &'text str,
    report: &mut Report,
) -> Option<(Split<'text>, Frontmatter<'text>)> {
    let Some(split) = frontmatter::split(text) else {
        report.add(
            1,
            Check::OkfFrontmatter,
            Cite::Okf("§4"),
            frontmatter::MISSING,
        );
        return None;
    };
    let parsed = match frontmatter::parse(split.yaml) {
        Ok(parsed) => parsed,
        Err(error) => {
            let (cite, text) = error.note();
            report.add(error.line(), Check::OkfFrontmatter, cite, text);
            return None;
        }
    };
    match parsed {
        Some(parsed) if parsed.root.data.as_mapping().is_some() => Some((split, parsed)),
        other => {
            report.add(
                other
                    .as_ref()
                    .map_or(1, |parsed| frontmatter::line(&parsed.root)),
                Check::OkfFrontmatter,
                Cite::Okf("§4.1"),
                frontmatter::NOT_ONE_MAPPING,
            );
            None
        }
    }
}

// @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
fn no_type(report: &mut Report, line: usize) {
    report.add(line, Check::OkfType, Cite::Okf("§4.1, §11"), NO_TYPE);
}

struct Decoder<'decoder, 'yaml> {
    report: &'decoder mut Report,
    frontmatter: &'decoder Frontmatter<'yaml>,
    source_labels: BTreeMap<UniCase<String>, String>,
    unread: BTreeSet<Path>,
}

impl Decoder<'_, '_> {
    // @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
    // @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
    // @ed(457f17e0-a032-4da8-8516-98636fc5b167)
    fn concept(&mut self, path: &str, split: &Split<'_>) -> Option<Concept> {
        let frontmatter = self.frontmatter;
        let root = &frontmatter.root;
        let at = Path::default();
        let kind = self.kind(root);
        let timestamp = key(root, "timestamp").and_then(|key| {
            self.flag(
                key,
                LEGACY,
                &at.child("timestamp"),
                "`timestamp` is the OKF v0.1 field that `generated.at` supersedes",
            );
            field(root, "timestamp")?.data.as_str().map(str::to_owned)
        });
        let name = |decoder: &mut Self, node: &Node<'_>, path: &Path| {
            decoder.name(node, NAME, path, Presence::Optional)
        };
        let title = self.optional(root, &at, "title", name);
        let description = self.optional(root, &at, "description", name);
        let resource = self.optional(root, &at, "resource", name);
        let tags = self
            .optional(root, &at, "tags", |decoder, node, path| {
                Some(decoder.strings(node, TAGS, path))
            })
            .unwrap_or_default();
        let sources = self
            .optional(root, &at, "sources", |decoder, node, path| {
                Some(decoder.each(node, SOURCES, path, Self::source))
            })
            .unwrap_or_default();
        let sources_read = field(root, "sources").is_none_or(|node| {
            node.data
                .as_vec()
                .is_some_and(|entries| entries.len() == sources.len())
        });
        let usage_window = self.optional(root, &at, "usage_window", Self::window);
        let generated = self.optional(root, &at, "generated", Self::generated);
        let verified = self
            .optional(root, &at, "verified", |decoder, node, path| {
                Some(decoder.verified(node, path))
            })
            .unwrap_or_default();
        let status = match field(root, "status") {
            None => Status::Stable,
            Some(node) => self
                .status(node, &at.child("status"))
                .unwrap_or(Status::Other),
        };
        let stale_after = self.optional(root, &at, "stale_after", |decoder, node, path| {
            decoder.timestamp(node, STALE, path)
        });
        let body = markdown::parse(split.body, split.body_line);
        self.citations(&body.blocks);
        if kind
            .as_ref()
            .is_some_and(|(kind, _)| kind == ATTESTED_COMPUTATION)
        {
            self.computation(root, &body, split.body_line);
        }
        let links = body
            .links
            .iter()
            .cloned()
            .map(|found| Link::resolved(found, path))
            .collect();
        let (kind, kind_line) = kind?;
        let scalars = frontmatter_scalars(root, split.yaml, &self.unread);
        Some(Concept {
            id: path.strip_suffix(".md").unwrap_or(path).to_owned(),
            scalars,
            sources_read,
            body,
            links,
            kind,
            kind_line,
            title,
            description,
            resource,
            tags,
            sources,
            usage_window,
            generated,
            verified,
            status,
            stale_after,
            timestamp,
        })
    }

    // @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
    fn kind(&mut self, root: &Node<'_>) -> Option<(String, usize)> {
        let node = field(root, "type");
        if let Some(node) = node
            && let Some(kind) = self.frontmatter.string(node)
            && !kind.is_empty()
        {
            return Some((kind.to_owned(), frontmatter::line(node)));
        }
        no_type(self.report, frontmatter::line(node.unwrap_or(root)));
        None
    }

    // @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
    fn source(&mut self, entry: &Node<'_>, path: &Path) -> Option<Source> {
        if !self.is_mapping(entry, SOURCES, path) {
            return None;
        }
        let id = self.optional(entry, path, "id", |decoder, node, path| {
            let id = decoder.name(node, SOURCES, path, Presence::Optional)?;
            match decoder.source_labels.entry(markdown::footnote_label(&id)) {
                Entry::Vacant(entry) => {
                    entry.insert(id.clone());
                }
                Entry::Occupied(entry) => {
                    let message = format!(
                        "{path} `{id}` is the earlier `{}` to Markdown's footnote matching, which ignores case and collapses white space",
                        entry.get()
                    );
                    decoder.flag(node, SOURCES_STRICT, path, &message);
                }
            }
            Some(id)
        });
        let resource = self.required(entry, path, "resource", SOURCES, |decoder, node, path| {
            let resource = decoder.name(node, SOURCES, path, Presence::Required)?;
            if resource.trim().is_empty() {
                return decoder.reject(node, SOURCES, path, &format!("{path} is empty"));
            }
            Some(resource)
        });
        let title = self.optional(entry, path, "title", |decoder, node, path| {
            decoder.name(node, SOURCES, path, Presence::Optional)
        });
        let author = self.optional(entry, path, "author", Self::author);
        self.optional(entry, path, "usage_count", Self::count);
        let last_modified = self.optional(entry, path, "last_modified", |decoder, node, path| {
            decoder.timestamp(node, SOURCES, path)
        });
        let usage_window = self.optional(entry, path, "usage_window", Self::window);
        Some(Source {
            id,
            resource: resource?,
            title,
            author,
            last_modified,
            usage_window,
        })
    }

    // @ed(105515af-eed0-4fa8-b6b2-277ef86a68f6)
    fn author(&mut self, node: &Node<'_>, path: &Path) -> Option<String> {
        let value = self.frontmatter.string(node);
        let team = value
            .and_then(|value| value.strip_prefix("team:"))
            .is_some_and(|id| !id.is_empty());
        if !value.is_some_and(is_actor) && !team {
            return self.reject(
                node,
                AUTHOR,
                path,
                &format!(
                    "{path} is not an actor (`<producer>/<version>`, `human:<id>`, `process:<id>`) or `team:<id>`, the form of the specification's examples"
                ),
            );
        }
        value.map(str::to_owned)
    }

    // @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
    fn window(&mut self, node: &Node<'_>, path: &Path) -> Option<Window> {
        if !self.is_mapping(node, SOURCES, path) {
            return None;
        }
        let instant = |decoder: &mut Self, value: &Node<'_>, path: &Path| {
            decoder.timestamp(value, SOURCES, path)
        };
        let from = self.required(node, path, "from", SOURCES, instant);
        let to = self.required(node, path, "to", SOURCES, instant);
        Some(Window {
            from: from?,
            to: to?,
        })
    }

    // @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
    fn generated(&mut self, node: &Node<'_>, path: &Path) -> Option<Generated> {
        if !self.is_mapping(node, TRUST, path) {
            return None;
        }
        let by = self.required(node, path, "by", TRUST, Self::actor);
        let at = self.optional(node, path, "at", |decoder, value, path| {
            decoder.timestamp(value, TRUST, path)
        });
        Some(Generated { by: by?, at })
    }

    // @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
    // @ed(033c1273-3d27-44ed-8b72-f5c31517a5d7)
    fn verified(&mut self, node: &Node<'_>, path: &Path) -> Vec<Verification> {
        if node.data.as_mapping().is_some() {
            return self.verification(node, path).into_iter().collect();
        }
        let events = self.each(node, TRUST, path, Self::verification);
        let written = node.data.as_vec().map_or(0, Vec::len);
        if events.len() == written {
            events
        } else {
            Vec::new()
        }
    }

    // @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
    fn verification(&mut self, node: &Node<'_>, path: &Path) -> Option<Verification> {
        if !self.is_mapping(node, TRUST, path) {
            return None;
        }
        let by = self.required(node, path, "by", TRUST, Self::actor);
        let at = self.required(node, path, "at", TRUST, |decoder, value, path| {
            decoder.timestamp(value, TRUST, path)
        });
        Some(Verification { by: by?, at: at? })
    }

    // @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
    // @ed(1f7ccd71-ee31-4432-83ae-6544a3a754a5)
    fn status(&mut self, node: &Node<'_>, path: &Path) -> Option<Status> {
        match self.string(node, STATUS, path)?.as_str() {
            "draft" => Some(Status::Draft),
            "stable" => Some(Status::Stable),
            "deprecated" => {
                self.report.add(
                    frontmatter::line(node),
                    STATUS.check,
                    STATUS.cite.strict(),
                    format!(
                        "{path} is `deprecated`; emberdeck keeps no withdrawn document: delete it and record the removal in log.md"
                    ),
                );
                Some(Status::Deprecated)
            }
            _ => self.reject(
                node,
                STATUS,
                path,
                &format!("{path} is not `draft`, `stable` or `deprecated`"),
            ),
        }
    }

    // @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
    fn computation(&mut self, root: &Node<'_>, body: &Body, body_line: usize) {
        let at = Path::default();
        self.required(root, &at, "runtime", COMPUTATION, |_, _, _| Some(()));
        self.optional(root, &at, "parameters", |decoder, node, path| {
            decoder.each(node, COMPUTATION, path, |decoder, parameter, path| {
                decoder.parameter(parameter, path);
                None::<()>
            });
            Some(())
        });
        for key in ["executor", "attester"] {
            self.optional(root, &at, key, |decoder, node, path| {
                decoder.is_mapping(node, COMPUTATION, path).then_some(())
            });
        }
        self.definition(field(root, "computation").is_some(), body, body_line);
    }

    fn definition(&mut self, file: bool, body: &Body, body_line: usize) {
        let sections: Vec<std::ops::Range<usize>> = body
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| is_titled(block, "Computation"))
            .map(|(index, block)| {
                let end = body
                    .blocks
                    .get(index.saturating_add(1)..)
                    .unwrap_or_default()
                    .iter()
                    .find(|block| matches!(block, Block::Heading { level: 1, .. }))
                    .map_or(usize::MAX, Block::line);
                block.line()..end
            })
            .collect();
        let code: Vec<&Code> = body
            .code
            .iter()
            .filter(|code| sections.iter().any(|section| section.contains(&code.line)))
            .collect();
        let (line, problem) = match (file, code.as_slice()) {
            (false, [_]) | (true, []) => return,
            (false, _) => (
                sections.first().map_or(body_line, |section| section.start),
                "without `computation`, the body holds the computation as exactly one code block under `# Computation`",
            ),
            (true, [first, ..]) => (
                first.line,
                "`computation` names the file, so the body holds no code block under `# Computation`",
            ),
        };
        self.report
            .add(line, COMPUTATION_BODY.check, COMPUTATION_BODY.cite, problem);
    }

    fn parameter(&mut self, node: &Node<'_>, path: &Path) {
        if self.is_mapping(node, COMPUTATION, path) {
            for key in ["name", "type", "required"] {
                self.required(node, path, key, COMPUTATION, |_, _, _| Some(()));
            }
        }
    }

    // @ed(457f17e0-a032-4da8-8516-98636fc5b167)
    fn citations(&mut self, blocks: &[Block]) {
        for (start, block) in blocks.iter().enumerate() {
            if is_titled(block, "Citations")
                && let Some(list) =
                    section(blocks, start).find(|block| matches!(block, Block::List { .. }))
            {
                self.report.add(
                    list.line(),
                    LEGACY.check,
                    LEGACY.cite,
                    "the `# Citations` list is the OKF v0.1 form that `sources` supersedes",
                );
            }
        }
    }

    fn optional<'node, 'input, T>(
        &mut self,
        node: &'node Node<'input>,
        parent: &Path,
        key: &str,
        read: impl FnOnce(&mut Self, &'node Node<'input>, &Path) -> Option<T>,
    ) -> Option<T> {
        let value = field(node, key)?;
        read(self, value, &parent.child(key))
    }

    fn required<'node, 'input, T>(
        &mut self,
        node: &'node Node<'input>,
        parent: &Path,
        key: &str,
        rule: Rule,
        read: impl FnOnce(&mut Self, &'node Node<'input>, &Path) -> Option<T>,
    ) -> Option<T> {
        let path = parent.child(key);
        let Some(value) = field(node, key) else {
            return self.reject(
                node,
                rule,
                &path,
                &format!("{path} is missing; it is required"),
            );
        };
        read(self, value, &path)
    }

    fn each<'node, 'input, T>(
        &mut self,
        node: &'node Node<'input>,
        rule: Rule,
        path: &Path,
        mut read: impl FnMut(&mut Self, &'node Node<'input>, &Path) -> Option<T>,
    ) -> Vec<T> {
        let Some(items) = node.data.as_vec() else {
            self.flag(node, rule, path, &format!("{path} is not a list"));
            return Vec::new();
        };
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| read(self, item, &path.item(index)))
            .collect()
    }

    fn string(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> Option<String> {
        match self.frontmatter.string(node) {
            Some(value) => Some(value.to_owned()),
            None => self.reject(node, rule, path, &format!("{path} is not a string")),
        }
    }

    fn name(
        &mut self,
        node: &Node<'_>,
        rule: Rule,
        path: &Path,
        presence: Presence,
    ) -> Option<String> {
        let scalar = self.frontmatter.text(node).is_some()
            && (presence == Presence::Optional || !self.frontmatter.is_null(node));
        let rule = if scalar {
            Rule {
                cite: rule.cite.strict(),
                ..rule
            }
        } else {
            rule
        };
        self.string(node, rule, path)
    }

    fn strings(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> Vec<String> {
        self.each(node, rule, path, |decoder, item, path| {
            decoder.string(item, rule, path)
        })
    }

    fn timestamp(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> Option<Timestamp> {
        let value = self.string(node, rule, path)?;
        if let Some(timestamp) = Timestamp::parse(&value) {
            return Some(timestamp);
        }
        self.reject(
            node,
            rule,
            path,
            &format!(
                "{path} is not an ISO 8601 datetime with a UTC offset, such as 2026-06-30T14:00:00Z"
            ),
        )
    }

    fn actor(&mut self, node: &Node<'_>, path: &Path) -> Option<String> {
        let value = self.string(node, TRUST, path)?;
        if is_actor(&value) {
            return Some(value);
        }
        self.reject(
            node,
            ACTOR,
            path,
            &format!(
                "{path} is not an actor: `<producer>/<version>`, `human:<id>` or `process:<id>`"
            ),
        )
    }

    // @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
    fn count(&mut self, node: &Node<'_>, path: &Path) -> Option<()> {
        let rule = match self.frontmatter.count(node) {
            Count::Integer => return Some(()),
            Count::Stricter => SOURCES_STRICT,
            Count::Other => SOURCES,
        };
        self.reject(
            node,
            rule,
            path,
            &format!("{path} is not a non-negative integer"),
        )
    }

    fn is_mapping(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> bool {
        let mapping = node.data.as_mapping().is_some();
        if !mapping {
            self.flag(node, rule, path, &format!("{path} is not a mapping"));
        }
        mapping
    }

    fn flag(&mut self, node: &Node<'_>, rule: Rule, path: &Path, problem: &str) {
        if !matches!(rule.cite, Cite::Strict(_)) {
            self.unread.insert(path.clone());
        }
        self.report
            .add(frontmatter::line(node), rule.check, rule.cite, problem);
    }

    fn reject<T>(&mut self, node: &Node<'_>, rule: Rule, path: &Path, problem: &str) -> Option<T> {
        self.flag(node, rule, path, problem);
        None
    }
}

fn field<'node, 'input>(node: &'node Node<'input>, key: &str) -> Option<&'node Node<'input>> {
    node.data.as_mapping_get(key)
}

fn key<'node, 'input>(node: &'node Node<'input>, name: &str) -> Option<&'node Node<'input>> {
    node.data
        .as_mapping()?
        .keys()
        .find(|key| key.data.as_str() == Some(name))
}

fn section(blocks: &[Block], heading: usize) -> impl Iterator<Item = &Block> {
    blocks
        .get(heading.saturating_add(1)..)
        .unwrap_or_default()
        .iter()
        .take_while(|block| !matches!(block, Block::Heading { level: 1, .. }))
}

fn is_titled(block: &Block, title: &str) -> bool {
    matches!(block, Block::Heading { level: 1, text, .. } if text.trim() == title)
}

// @ed(ff184bab-dac8-498d-a3ef-ffbcacd1704b)
fn frontmatter_scalars(
    root: &Node<'_>,
    yaml: &str,
    unread: &BTreeSet<Path>,
) -> Vec<FrontmatterScalar> {
    let mut values = Vec::new();
    for (key, value) in root.data.as_mapping().into_iter().flatten() {
        let path = Path::default().child(key.data.as_str().unwrap_or_default());
        match value.data.as_vec() {
            Some(sources) if key.data.as_str() == Some("sources") => {
                for (index, source) in sources.iter().enumerate() {
                    let at = path.item(index);
                    collect_scalars(source, &at, &["title", "resource"], unread, &mut values);
                }
            }
            _ => collect_scalars(value, &path, &[], unread, &mut values),
        }
    }
    let mut offsets: BTreeMap<usize, usize> = values
        .iter()
        .filter(|value| value.data.as_str().is_some())
        .flat_map(|value| [value.span.start.index(), value.span.end.index()])
        .map(|index| (index, yaml.len()))
        .collect();
    for (count, (byte, _)) in yaml.char_indices().enumerate() {
        if let Some(offset) = offsets.get_mut(&count) {
            *offset = byte;
        }
    }
    values
        .into_iter()
        .filter_map(|value| {
            let text = value.data.as_str()?.to_owned();
            let start = offsets
                .get(&value.span.start.index())
                .copied()
                .unwrap_or(yaml.len());
            let end = offsets
                .get(&value.span.end.index())
                .copied()
                .unwrap_or(yaml.len());
            let written = yaml.get(start..end).unwrap_or_default().to_owned();
            Some(FrontmatterScalar {
                line: value.span.start.line().saturating_add(1),
                text,
                written,
            })
        })
        .collect()
}

fn collect_scalars<'node, 'input>(
    node: &'node Node<'input>,
    path: &Path,
    aside: &[&str],
    unread: &BTreeSet<Path>,
    found: &mut Vec<&'node Node<'input>>,
) {
    if unread.contains(path) {
        return;
    }
    if let Some(entries) = node.data.as_mapping() {
        for (key, value) in entries {
            let name = key.data.as_str();
            if !name.is_some_and(|key| aside.contains(&key)) {
                let child = path.child(name.unwrap_or_default());
                collect_scalars(value, &child, &[], unread, found);
            }
        }
    } else if let Some(items) = node.data.as_vec() {
        for (index, item) in items.iter().enumerate() {
            collect_scalars(item, &path.item(index), &[], unread, found);
        }
    } else {
        found.push(node);
    }
}

pub(crate) fn is_actor(actor: &str) -> bool {
    let named = |prefix: &str| actor.strip_prefix(prefix).is_some_and(|id| !id.is_empty());
    named("human:")
        || named("process:")
        || actor
            .split_once('/')
            .is_some_and(|(producer, version)| !producer.is_empty() && !version.is_empty())
}
