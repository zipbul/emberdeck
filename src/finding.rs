use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cite<'part> {
    Okf(&'part str),
    Strict(&'part str),
    Rule(&'part str),
    Format(&'part str),
    Trust(&'part str),
    Linkage(&'part str),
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
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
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
        text: impl fmt::Display,
    ) -> Self {
        Self {
            path: path.into(),
            line,
            check,
            message: format!("{text} {cite}"),
            origin: Origin::Bundle,
        }
    }
}
