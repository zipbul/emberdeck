use std::fmt;

use serde::Serialize;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cite<'part> {
    Okf(&'part str),
    Strict(&'part str),
    Rule(&'part str),
    Format(&'part str),
    Trust(&'part str),
    Linkage(&'part str),
    NoLink,
}

impl Cite<'_> {
    pub(crate) fn strict(self) -> Self {
        match self {
            Self::Okf(section) => Self::Strict(section),
            other => other,
        }
    }
}

impl fmt::Display for Cite<'_> {
    // @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Okf(section) => write!(formatter, "(OKF {section})"),
            Self::Strict(section) => write!(formatter, "(emberdeck reads OKF {section} strictly)"),
            Self::Rule(number) => write!(formatter, "(emberdeck format, rule {number})"),
            Self::Format(part) => write!(formatter, "(emberdeck format, {part})"),
            Self::Trust(part) => write!(formatter, "(emberdeck trust state, {part})"),
            Self::Linkage(part) => write!(formatter, "(emberdeck code linkage, {part})"),
            Self::NoLink => formatter.write_str("(emberdeck follows no symbolic link in a bundle)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Check {
    OkfFrontmatter,
    OkfType,
    OkfField,
    OkfSources,
    OkfTrust,
    OkfLifecycle,
    OkfComputation,
    OkfLegacy,
    OkfIndex,
    OkfLog,
    FormatSections,
    FormatFields,
    FormatId,
    FormatReference,
    FormatParents,
    FormatFootnotes,
    FormatCitation,
    FormatTerms,
    FormatKeywords,
    FormatBundle,
    BundleSymlink,
    TrustLink,
    TrustRecord,
    TrustStatus,
    TrustVerified,
    CodeToken,
    CodeId,
    CodeKind,
    CodeConfig,
    CodeRecord,
}

// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Subject(String);

impl Subject {
    pub(crate) fn code(what: &str, name: impl fmt::Display) -> Self {
        Self(format!("{what} `{name}`"))
    }

    pub(crate) fn text(what: &str, name: impl fmt::Display) -> Self {
        Self(format!("{what} \"{name}\""))
    }

    pub(crate) fn of(self, owner: &Self) -> Self {
        Self(format!("{} of {}", self.0, owner.0))
    }

    pub(crate) fn fails(self, how: impl fmt::Display) -> Fault {
        Fault {
            message: format!("{} {how}", self.0),
            help: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fault {
    pub(crate) message: String,
    pub(crate) help: Option<String>,
}

impl Fault {
    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    pub(crate) fn help(self, correction: impl fmt::Display) -> Self {
        self.helped(Some(correction.to_string()))
    }

    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    pub(crate) fn helped(self, correction: Option<String>) -> Self {
        Self {
            help: correction,
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Origin {
    Bundle,
    Scan,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub check: Check,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    #[serde(skip)]
    pub(crate) origin: Origin,
}

impl Finding {
    #[must_use]
    pub fn map_paths(
        self,
        document: impl Fn(&str) -> String,
        file: impl Fn(&str) -> String,
    ) -> Self {
        let path = match self.origin {
            Origin::Bundle => document(&self.path),
            Origin::Scan => file(&self.path),
        };
        Self { path, ..self }
    }

    pub(crate) fn in_scan(self) -> Self {
        Self {
            origin: Origin::Scan,
            ..self
        }
    }

    pub(crate) fn new(
        path: impl Into<String>,
        line: usize,
        check: Check,
        cite: Cite<'_>,
        fault: Fault,
    ) -> Self {
        Self {
            path: path.into(),
            line,
            check,
            message: format!("{} {cite}", fault.message),
            help: fault.help,
            origin: Origin::Bundle,
        }
    }
}
