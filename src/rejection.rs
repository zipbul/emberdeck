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
    Placeholders(String, Vec<usize>),
    BaselineChecks,
    BaselineToken,
}

// @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
pub(crate) fn actor(by: &str) -> Result<(), Refusal> {
    if okf::is_writable_actor(by) {
        Ok(())
    } else {
        Err(Refusal::Actor(by.to_owned()))
    }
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
            Self::Placeholders(path, lines) => Self::Placeholders(document(&path), lines),
            Self::BaselineChecks => Self::BaselineChecks,
            Self::BaselineToken => Self::BaselineToken,
        }
    }

    // @ed(105b6ba6-c1a5-4b66-960e-1988006cdc9d)
    // @ed(23831160-ef49-43d1-9129-e6d0a4e33236)
    // @ed(f20621a0-fda3-49cd-a5da-14077c34049e)
    // @ed(fc352ad3-cb1a-4bfa-aabe-735532c2d06e)
    // @ed(1a67f4ab-314a-4cb7-9e23-a27073e9d167)
    #[must_use]
    pub fn reason(&self, bundle: &str) -> String {
        match self {
            Self::Actor(actor) => format!("`{actor}` is not {}", okf::WRITABLE_ACTOR),
            Self::Checks(document) => format!(
                "`{document}` cannot be confirmed while findings block it; fix what `emberdeck check --bundle {bundle}` reports first"
            ),
            Self::Token(path) | Self::FileToken(path) => format!(
                "the token of `--if-match` is not the current token of `{path}`; review again from `emberdeck status {path} --bundle {bundle}`"
            ),
            Self::Declarations(path) => format!(
                "the code declarations of `{path}` have findings; fix what `emberdeck check --bundle {bundle}` reports first"
            ),
            Self::Unbuildable(documents) => format!(
                "the documents that hold what the file declares are not buildable: {}; `emberdeck status --bundle {bundle}` names what each fails",
                quoted(documents)
            ),
            Self::Placeholders(document, lines) => format!(
                "`{document}` cannot be confirmed while it holds placeholders on the lines {}; write the content in their place first",
                lines
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::BaselineChecks => format!(
                "the baseline cannot be recorded while findings of no concept document block it; fix what `emberdeck check --bundle {bundle}` reports first"
            ),
            Self::BaselineToken => format!(
                "the token of `--if-match` is not the current token of the next baseline; review the change set again from `emberdeck status --bundle {bundle}`"
            ),
        }
    }
}
