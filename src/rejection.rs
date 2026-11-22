use std::fmt;

use crate::okf;
use crate::text::quoted;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    NotFound(NotFound),
    Refused(Refusal),
}

impl From<Refusal> for Rejection {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotFound {
    Document(String),
    File(String),
}

impl fmt::Display for NotFound {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document(document) => write!(
                formatter,
                "`{document}` is not a concept document of the bundle"
            ),
            Self::File(path) => write!(
                formatter,
                "`{path}` is neither a concept document of the bundle nor a file with code declarations or a code record"
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Actor(String),
    Checks(usize),
    Token,
    Declarations(usize),
    Unbuildable(Vec<String>),
    FileToken,
}

impl NotFound {
    #[must_use]
    pub fn map_paths(
        self,
        document: impl Fn(&str) -> String,
        file: impl Fn(&str) -> String,
    ) -> Self {
        match self {
            Self::Document(path) => Self::Document(document(&path)),
            Self::File(path) => Self::File(file(&path)),
        }
    }
}

impl Rejection {
    #[must_use]
    pub fn map_paths(
        self,
        document: impl Fn(&str) -> String,
        file: impl Fn(&str) -> String,
    ) -> Self {
        match self {
            Self::NotFound(missing) => Self::NotFound(missing.map_paths(document, file)),
            Self::Refused(refusal) => Self::Refused(refusal.map_paths(document)),
        }
    }
}

impl Refusal {
    fn map_paths(self, document: impl Fn(&str) -> String) -> Self {
        match self {
            Self::Unbuildable(paths) => {
                Self::Unbuildable(paths.iter().map(|path| document(path)).collect())
            }
            other => other,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Actor(actor) => write!(formatter, "`{actor}` is not {}", okf::WRITABLE_ACTOR),
            Self::Checks(count) => write!(
                formatter,
                "`emberdeck check` reports {count} finding(s) that block every document; fix them first"
            ),
            Self::Token => write!(
                formatter,
                "the document, a document it depends on or the term set changed since the token was given; review again from `emberdeck status`"
            ),
            Self::Declarations(count) => write!(
                formatter,
                "`emberdeck check` reports {count} finding(s) on the file's code declarations; fix them first"
            ),
            Self::Unbuildable(documents) => write!(
                formatter,
                "the file's code links name requirements of documents that are not buildable: {}; confirm them first",
                quoted(documents)
            ),
            Self::FileToken => write!(
                formatter,
                "the file, an item context of its code links or its code record changed since the token was given; review again from `emberdeck status`"
            ),
        }
    }
}
