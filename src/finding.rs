use serde::{Deserialize, Serialize};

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
    TrustLink,
    TrustRecord,
    TrustStatus,
    TrustVerified,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub check: Check,
    pub message: String,
}
