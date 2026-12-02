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

// @ed(bf70ea66-5ce2-43f0-826c-aadc52212bf2)
impl fmt::Display for NotFound {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Document(path) | Self::File(path)) = self;
        write!(
            formatter,
            "`{path}` is neither a concept document of the bundle nor a file with code declarations or a code record"
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Actor(String),
    Checks(String),
    Token(String),
    Declarations(String),
    Unbuildable(Vec<String>),
    FileToken(String),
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
            Self::Refused(refusal) => Self::Refused(refusal.map_paths(document, file)),
        }
    }
}

impl Refusal {
    fn map_paths(self, document: impl Fn(&str) -> String, file: impl Fn(&str) -> String) -> Self {
        match self {
            Self::Actor(actor) => Self::Actor(actor),
            Self::Checks(path) => Self::Checks(document(&path)),
            Self::Token(path) => Self::Token(document(&path)),
            Self::Declarations(path) => Self::Declarations(file(&path)),
            Self::FileToken(path) => Self::FileToken(file(&path)),
            Self::Unbuildable(paths) => {
                Self::Unbuildable(paths.iter().map(|path| document(path)).collect())
            }
        }
    }
}

// @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
// @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Actor(actor) => write!(formatter, "`{actor}` is not {}", okf::WRITABLE_ACTOR),
            Self::Checks(document) => write!(
                formatter,
                "`{document}` cannot be confirmed while `emberdeck check` reports findings that block every document; fix them first"
            ),
            Self::Token(path) | Self::FileToken(path) => write!(
                formatter,
                "the token of `--if-match` is not the current token of `{path}`; review again from `emberdeck status`"
            ),
            Self::Declarations(path) => write!(
                formatter,
                "`emberdeck check` reports the code declarations of `{path}`; fix them first"
            ),
            Self::Unbuildable(documents) => write!(
                formatter,
                "the file's code links name requirements of documents that are not buildable: {}; confirm them first",
                quoted(documents)
            ),
        }
    }
}
