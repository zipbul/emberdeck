#[cfg(test)]
mod tests;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use saphyr::MarkedYaml;
use unicase::UniCase;

use super::frontmatter::{self, Frontmatter, Split};
use super::managed::{self, Managed};
use super::time::Timestamp;
use super::{Cite, Link, Problem, Report};
use crate::finding::Check;
use crate::markdown::{self, Block, Body, Code};

pub const ATTESTED_COMPUTATION: &str = "Attested Computation";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Concept {
    pub id: String,
    pub frontmatter: String,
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
    pub computation: Option<Computation>,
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
    pub usage_count: Option<u64>,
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Computation {
    pub runtime: String,
    pub parameters: Vec<Parameter>,
    pub definition: Definition,
    pub executor: Option<Executor>,
    pub attester: Option<Attester>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Definition {
    Inline(String),
    File(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub kind: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Executor {
    pub resource: Option<String>,
    pub receipt: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attester {
    pub resource: Option<String>,
}

pub(crate) struct Decoded {
    pub(crate) concept: Option<Concept>,
    pub(crate) managed: Managed,
    pub(crate) problems: Vec<Problem>,
}

pub(crate) fn parse(path: &str, text: &str) -> Decoded {
    let mut decoder = Decoder::default();
    let (concept, managed) = match decoder.frontmatter(text) {
        Some((split, frontmatter)) => (
            decoder.concept(path, &split, &frontmatter.root),
            managed::managed(text, &frontmatter),
        ),
        None => (None, Managed::default()),
    };
    let (concept, problems) = decoder.report.finish(concept);
    Decoded {
        concept,
        managed,
        problems,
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
    cite: Cite::Strict("§4.1"),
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
    cite: Cite::Strict("§5.1, §7"),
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
const CONTRACT: Rule = Rule {
    check: Check::OkfComputation,
    cite: Cite::Strict("§10.2"),
};
const COMPUTATION_BODY: Rule = Rule {
    check: Check::OkfComputation,
    cite: Cite::Okf("§10.3"),
};
const LEGACY: Rule = Rule {
    check: Check::OkfLegacy,
    cite: Cite::Strict("§13.1"),
};

#[derive(Default)]
struct Path(String);

impl Path {
    fn child(&self, key: &str) -> Self {
        if self.0.is_empty() {
            Self(key.to_owned())
        } else {
            Self(format!("{}.{key}", self.0))
        }
    }

    fn item(&self, index: usize) -> Self {
        Self(format!("{}[{index}]", self.0))
    }
}

impl fmt::Display for Path {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}`", self.0)
    }
}

enum Placement {
    Body,
    File(Option<String>),
}

#[derive(Default)]
struct Decoder<'text> {
    report: Report,
    source_labels: BTreeMap<UniCase<String>, String>,
    yaml: &'text str,
}

impl<'text> Decoder<'text> {
    // @ed(d616d956-8b61-4857-9954-1389d9fa3f71)
    fn frontmatter(&mut self, text: &'text str) -> Option<(Split<'text>, Frontmatter<'text>)> {
        let split = match frontmatter::split(text) {
            Ok(split) => split,
            Err(error) => {
                let (cite, text) = error.note();
                self.report.add(1, Check::OkfFrontmatter, cite, text);
                return None;
            }
        };
        self.yaml = split.yaml;
        let parsed = match frontmatter::parse(split.yaml) {
            Ok(parsed) => parsed,
            Err(error) => {
                let (cite, text) = error.note();
                self.report
                    .add(error.line(), Check::OkfFrontmatter, cite, text);
                return None;
            }
        };
        let Some(parsed) = parsed else {
            self.no_type();
            return None;
        };
        if parsed.root.data.as_mapping().is_none() {
            self.report.add(
                frontmatter::line(&parsed.root),
                Check::OkfFrontmatter,
                Cite::Okf("§4.1"),
                "the frontmatter is not a YAML mapping",
            );
            return None;
        }
        Some((split, parsed))
    }

    // @ed(bf369ba5-7d48-4988-be5e-791340b84bf6)
    // @ed(aa3b0baf-e7f3-408e-8aff-8340bf0dd125)
    // @ed(457f17e0-a032-4da8-8516-98636fc5b167)
    fn concept(&mut self, path: &str, split: &Split<'_>, root: &Node<'_>) -> Option<Concept> {
        let at = Path::default();
        let kind_line = field(root, "type").map_or(1, frontmatter::line);
        let kind = self.kind(root);
        let timestamp = field(root, "timestamp").and_then(|node| {
            self.flag(
                node,
                LEGACY,
                "`timestamp` is the OKF v0.1 field that `generated.at` supersedes",
            );
            node.data.as_str().map(str::to_owned)
        });
        let name =
            |decoder: &mut Self, node: &Node<'_>, path: &Path| decoder.name(node, NAME, path);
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
        let usage_window = self.optional(root, &at, "usage_window", Self::window);
        let generated = self.optional(root, &at, "generated", Self::generated);
        let verified = self
            .optional(root, &at, "verified", |decoder, node, path| {
                Some(decoder.verified(node, path))
            })
            .unwrap_or_default();
        let status = self
            .optional(root, &at, "status", Self::status)
            .unwrap_or(Status::Stable);
        let stale_after = self.optional(root, &at, "stale_after", |decoder, node, path| {
            decoder.timestamp(node, STALE, path)
        });
        let body = markdown::parse(split.body, split.body_line);
        self.footnotes(&body);
        self.citations(&body.blocks);
        let computation = if kind.as_deref() == Some(ATTESTED_COMPUTATION) {
            Some(self.computation(root, &body, split.body_line)?)
        } else {
            None
        };
        let links = body
            .links
            .iter()
            .cloned()
            .map(|found| Link::resolved(found, path))
            .collect();
        Some(Concept {
            id: path.strip_suffix(".md").unwrap_or(path).to_owned(),
            frontmatter: split.yaml.to_owned(),
            body,
            links,
            kind: kind?,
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
            computation,
            timestamp,
        })
    }

    // @ed(f52e0571-0e04-46c1-8b76-c71e5fdb00c0)
    fn kind(&mut self, root: &Node<'_>) -> Option<String> {
        let Some(node) = field(root, "type") else {
            self.no_type();
            return None;
        };
        let (cite, problem) = match node.data.as_str() {
            Some(kind) if !kind.trim().is_empty() => return Some(kind.to_owned()),
            None if !node.data.is_null() => (Cite::Okf("§4.1"), "`type` is not a string"),
            _ => (Cite::Okf("§11"), "`type` is empty"),
        };
        self.reject(
            node,
            Rule {
                check: Check::OkfType,
                cite,
            },
            problem,
        )
    }

    fn no_type(&mut self) {
        self.report.add(
            1,
            Check::OkfType,
            Cite::Okf("§4.1, §11"),
            "the frontmatter has no `type` field",
        );
    }

    // @ed(a578df9c-13ff-4592-ae94-59d28ba63775)
    fn source(&mut self, entry: &Node<'_>, path: &Path) -> Option<Source> {
        if !self.is_mapping(entry, SOURCES, path) {
            return None;
        }
        let id = self.optional(entry, path, "id", |decoder, node, path| {
            let id = decoder.name(node, SOURCES_STRICT, path)?;
            match decoder.source_labels.entry(markdown::footnote_label(&id)) {
                Entry::Vacant(entry) => {
                    entry.insert(id.clone());
                }
                Entry::Occupied(entry) => {
                    let first = entry.get();
                    let message = if *first == id {
                        format!("{path} repeats `{id}`; footnotes join on it")
                    } else {
                        format!(
                            "{path} `{id}` is `{first}` to Markdown, which matches footnote labels regardless of case and white space; footnotes join on it"
                        )
                    };
                    decoder.flag(node, SOURCES_STRICT, &message);
                }
            }
            Some(id)
        });
        let resource = self.required(entry, path, "resource", SOURCES, |decoder, node, path| {
            let resource = decoder.name(node, SOURCES, path)?;
            if resource.trim().is_empty() {
                return decoder.reject(node, SOURCES, &format!("{path} is empty"));
            }
            Some(resource)
        });
        let title = self.optional(entry, path, "title", |decoder, node, path| {
            decoder.name(node, SOURCES_STRICT, path)
        });
        let author = self.optional(entry, path, "author", Self::author);
        let usage_count = self.optional(entry, path, "usage_count", Self::count);
        let last_modified = self.optional(entry, path, "last_modified", |decoder, node, path| {
            decoder.timestamp(node, SOURCES, path)
        });
        let usage_window = self.optional(entry, path, "usage_window", Self::window);
        Some(Source {
            id,
            resource: resource?,
            title,
            author,
            usage_count,
            last_modified,
            usage_window,
        })
    }

    fn author(&mut self, node: &Node<'_>, path: &Path) -> Option<String> {
        let Some(value) = node.data.as_str() else {
            return self.name(node, AUTHOR, path);
        };
        let team = value.strip_prefix("team:").is_some_and(|id| !id.is_empty());
        if !is_actor(value) && !team {
            self.flag(
                node,
                AUTHOR,
                &format!(
                    "{path} is not an actor (`<producer>/<version>`, `human:<id>`, `process:<id>`) or `team:<id>`, the form of the specification's examples"
                ),
            );
        }
        Some(value.to_owned())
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
        let window = Window {
            from: from?,
            to: to?,
        };
        if window.from.instant > window.to.instant {
            self.flag(
                node,
                SOURCES_STRICT,
                &format!("{path} ends before it starts: `from` is later than `to`"),
            );
        }
        Some(window)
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
        self.each(node, TRUST, path, Self::verification)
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
                &format!("{path} is not `draft`, `stable` or `deprecated`"),
            ),
        }
    }

    // @ed(219afbf2-15ad-45f0-bec7-5b645efd83e4)
    fn computation(
        &mut self,
        root: &Node<'_>,
        body: &Body,
        body_line: usize,
    ) -> Option<Computation> {
        let at = Path::default();
        let text = |decoder: &mut Self, node: &Node<'_>, path: &Path| {
            decoder.non_empty(node, COMPUTATION, path)
        };
        let runtime = self.required(root, &at, "runtime", COMPUTATION, text);
        let parameters = self
            .optional(root, &at, "parameters", |decoder, node, path| {
                Some(decoder.parameters(node, path))
            })
            .unwrap_or_default();
        let placement = match field(root, "computation") {
            None => Placement::Body,
            Some(node) => {
                Placement::File(self.non_empty(node, COMPUTATION, &at.child("computation")))
            }
        };
        let executor = self.optional(root, &at, "executor", Self::executor);
        let attester = self.optional(root, &at, "attester", Self::attester);
        let definition = self.definition(placement, body, body_line);
        Some(Computation {
            runtime: runtime?,
            parameters,
            definition: definition?,
            executor,
            attester,
        })
    }

    fn definition(
        &mut self,
        placement: Placement,
        body: &Body,
        body_line: usize,
    ) -> Option<Definition> {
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
        let (line, problem) = match (placement, code.as_slice()) {
            (Placement::Body, [code]) => return Some(Definition::Inline(code.text.clone())),
            (Placement::File(file), []) => return file.map(Definition::File),
            (Placement::Body, _) => (
                sections.first().map_or(body_line, |section| section.start),
                "without `computation`, the body holds the computation as exactly one code block under `# Computation`",
            ),
            (Placement::File(_), [first, ..]) => (
                first.line,
                "`computation` names the file, so the body holds no code block under `# Computation`",
            ),
        };
        self.report
            .add(line, COMPUTATION_BODY.check, COMPUTATION_BODY.cite, problem);
        None
    }

    fn parameters(&mut self, node: &Node<'_>, path: &Path) -> Vec<Parameter> {
        let mut names = BTreeSet::new();
        self.each(node, COMPUTATION, path, |decoder, item, path| {
            let parameter = decoder.parameter(item, path)?;
            if !names.insert(parameter.name.clone()) {
                decoder.flag(
                    field(item, "name").unwrap_or(item),
                    CONTRACT,
                    &format!(
                        "{} repeats the parameter name `{}`",
                        path.child("name"),
                        parameter.name
                    ),
                );
            }
            Some(parameter)
        })
    }

    fn parameter(&mut self, node: &Node<'_>, path: &Path) -> Option<Parameter> {
        if !self.is_mapping(node, COMPUTATION, path) {
            return None;
        }
        let text = |decoder: &mut Self, value: &Node<'_>, path: &Path| {
            decoder.non_empty(value, COMPUTATION, path)
        };
        let name = self.required(node, path, "name", COMPUTATION, text);
        let kind = self.required(node, path, "type", COMPUTATION, text);
        let required = self.required(node, path, "required", COMPUTATION, Self::boolean);
        Some(Parameter {
            name: name?,
            kind: kind?,
            required: required?,
        })
    }

    fn executor(&mut self, node: &Node<'_>, path: &Path) -> Option<Executor> {
        if !self.is_mapping(node, COMPUTATION, path) {
            return None;
        }
        let resource = self.contract_resource(node, path);
        let receipt = self
            .optional(node, path, "receipt", |decoder, value, path| {
                Some(decoder.strings(value, COMPUTATION, path))
            })
            .unwrap_or_default();
        Some(Executor { resource, receipt })
    }

    fn attester(&mut self, node: &Node<'_>, path: &Path) -> Option<Attester> {
        if !self.is_mapping(node, COMPUTATION, path) {
            return None;
        }
        Some(Attester {
            resource: self.contract_resource(node, path),
        })
    }

    fn contract_resource(&mut self, node: &Node<'_>, path: &Path) -> Option<String> {
        self.required(node, path, "resource", CONTRACT, |decoder, value, path| {
            let resource = decoder.string(value, COMPUTATION, path)?;
            if resource.trim().is_empty() {
                decoder.flag(value, CONTRACT, &format!("{path} is empty"));
            }
            Some(resource)
        })
    }

    fn footnotes(&mut self, body: &Body) {
        for footnote in &body.footnotes {
            let problem = if !footnote.defined {
                "has no definition, so Markdown reads it as plain text"
            } else if self
                .source_labels
                .contains_key(&markdown::footnote_label(&footnote.label))
            {
                continue;
            } else {
                "names no `sources[].id`"
            };
            self.report.add(
                footnote.line,
                SOURCES_STRICT.check,
                SOURCES_STRICT.cite,
                format!("the footnote `[^{}]` {problem}", footnote.label),
            );
        }
    }

    // @ed(457f17e0-a032-4da8-8516-98636fc5b167)
    fn citations(&mut self, blocks: &[Block]) {
        for (start, block) in blocks.iter().enumerate() {
            if is_titled(block, "Citations")
                && section(blocks, start).any(|block| matches!(block, Block::List { .. }))
            {
                self.report.add(
                    block.line(),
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
            return self.reject(node, rule, &format!("{path} is missing; it is required"));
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
            self.flag(node, rule, &format!("{path} is not a list"));
            return Vec::new();
        };
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| read(self, item, &path.item(index)))
            .collect()
    }

    fn string(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> Option<String> {
        match node.data.as_str() {
            Some(value) => Some(value.to_owned()),
            None => self.reject(node, rule, &format!("{path} is not a string")),
        }
    }

    fn name(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> Option<String> {
        if let Some(value) = node.data.as_str() {
            return Some(value.to_owned());
        }
        if !frontmatter::is_other_scalar(node) {
            return self.reject(node, rule, &format!("{path} is not a string"));
        }
        let strict = Rule {
            cite: rule.cite.strict(),
            ..rule
        };
        self.flag(node, strict, &format!("{path} is not a string"));
        frontmatter::authored(self.yaml, node).map(str::to_owned)
    }

    fn non_empty(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> Option<String> {
        let value = self.string(node, rule, path)?;
        if value.trim().is_empty() {
            return self.reject(node, rule, &format!("{path} is empty"));
        }
        Some(value)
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
        self.report.add(
            frontmatter::line(node),
            rule.check,
            Cite::Okf("§5"),
            format!(
                "{path} is not an ISO 8601 datetime with a UTC offset, such as 2026-06-30T14:00:00Z"
            ),
        );
        None
    }

    fn actor(&mut self, node: &Node<'_>, path: &Path) -> Option<String> {
        let value = self.string(node, TRUST, path)?;
        if is_actor(&value) {
            return Some(value);
        }
        self.reject(
            node,
            ACTOR,
            &format!(
                "{path} is not an actor: `<producer>/<version>`, `human:<id>` or `process:<id>`"
            ),
        )
    }

    fn count(&mut self, node: &Node<'_>, path: &Path) -> Option<u64> {
        let count = match node.data.as_integer() {
            Some(integer) => u64::try_from(integer).ok().map(Ok),
            None if frontmatter::is_other_scalar(node)
                && frontmatter::is_alias(self.yaml, node) =>
            {
                return self.reject(
                    node,
                    SOURCES_STRICT,
                    &format!(
                        "{path} is an alias; emberdeck reads a number above {} only where it is written",
                        i64::MAX
                    ),
                );
            }
            None => frontmatter::written(self.yaml, node)
                .filter(|written| written.tag.is_none_or(|tag| tag == "!!int"))
                .and_then(|written| large_count(written.text)),
        };
        match count {
            Some(Ok(count)) => Some(count),
            Some(Err(TooLarge)) => self.reject(
                node,
                SOURCES_STRICT,
                &format!("{path} is above {}, emberdeck's limit", u64::MAX),
            ),
            None => self.reject(
                node,
                SOURCES,
                &format!("{path} is not a non-negative integer"),
            ),
        }
    }

    fn boolean(&mut self, node: &Node<'_>, path: &Path) -> Option<bool> {
        match node.data.as_bool() {
            Some(value) => Some(value),
            None => self.reject(node, COMPUTATION, &format!("{path} is not a boolean")),
        }
    }

    fn is_mapping(&mut self, node: &Node<'_>, rule: Rule, path: &Path) -> bool {
        let mapping = node.data.as_mapping().is_some();
        if !mapping {
            self.flag(node, rule, &format!("{path} is not a mapping"));
        }
        mapping
    }

    fn flag(&mut self, node: &Node<'_>, rule: Rule, problem: &str) {
        self.report
            .add(frontmatter::line(node), rule.check, rule.cite, problem);
    }

    fn reject<T>(&mut self, node: &Node<'_>, rule: Rule, problem: &str) -> Option<T> {
        self.flag(node, rule, problem);
        None
    }
}

fn field<'node, 'input>(node: &'node Node<'input>, key: &str) -> Option<&'node Node<'input>> {
    node.data.as_mapping_get(key)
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

pub(crate) fn is_actor(actor: &str) -> bool {
    let named = |prefix: &str| actor.strip_prefix(prefix).is_some_and(|id| !id.is_empty());
    named("human:")
        || named("process:")
        || actor
            .split_once('/')
            .is_some_and(|(producer, version)| !producer.is_empty() && !version.is_empty())
}

struct TooLarge;

fn large_count(text: &str) -> Option<Result<u64, TooLarge>> {
    let (digits, radix) = if let Some(hex) = text.strip_prefix("0x") {
        (hex, 16)
    } else if let Some(octal) = text.strip_prefix("0o") {
        (octal, 8)
    } else {
        (text.strip_prefix('+').unwrap_or(text), 10)
    };
    if digits.is_empty() || !digits.chars().all(|digit| digit.is_digit(radix)) {
        return None;
    }
    Some(u64::from_str_radix(digits, radix).map_err(|_| TooLarge))
}
