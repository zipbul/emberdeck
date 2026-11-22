use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use emberdeck::Check;
use serde::Deserialize as _;
use serde::de::value::{Error, U32Deserializer};

const FIXTURES: &str = "tests/fixtures/checks";

fn every_check() -> Vec<Check> {
    (0..)
        .map_while(|index| Check::deserialize(U32Deserializer::<Error>::new(index)).ok())
        .collect()
}

fn name(check: Check) -> &'static str {
    match check {
        Check::OkfFrontmatter => "okf-frontmatter",
        Check::OkfType => "okf-type",
        Check::OkfField => "okf-field",
        Check::OkfSources => "okf-sources",
        Check::OkfTrust => "okf-trust",
        Check::OkfLifecycle => "okf-lifecycle",
        Check::OkfComputation => "okf-computation",
        Check::OkfLegacy => "okf-legacy",
        Check::OkfIndex => "okf-index",
        Check::OkfLog => "okf-log",
        Check::FormatSections => "format-sections",
        Check::FormatFields => "format-fields",
        Check::FormatId => "format-id",
        Check::FormatReference => "format-reference",
        Check::FormatParents => "format-parents",
        Check::FormatFootnotes => "format-footnotes",
        Check::FormatCitation => "format-citation",
        Check::FormatTerms => "format-terms",
        Check::FormatKeywords => "format-keywords",
        Check::FormatBundle => "format-bundle",
        Check::TrustLink => "trust-link",
        Check::TrustRecord => "trust-record",
        Check::TrustStatus => "trust-status",
        Check::TrustVerified => "trust-verified",
        Check::CodeToken => "code-token",
        Check::CodeId => "code-id",
        Check::CodeKind => "code-kind",
        Check::CodeConfig => "code-config",
        Check::CodeRecord => "code-record",
    }
}

fn run(bundle: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", bundle])
        .output()
        .expect("the binary runs")
}

#[test]
fn the_fixtures_are_one_directory_per_check_named_as_the_output_names_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURES);
    let mut directories: Vec<String> = fs::read_dir(root)
        .expect("the fixture directory")
        .map(|entry| {
            let entry = entry.expect("a directory entry");
            entry.file_name().into_string().expect("a UTF-8 name")
        })
        .collect();
    directories.sort();
    let mut names: Vec<String> = every_check()
        .into_iter()
        .map(|check| name(check).to_owned())
        .collect();
    names.sort();
    assert_eq!(directories, names);
    for check in every_check() {
        assert_eq!(serde_json::to_value(check).expect("a check"), name(check));
    }
}

#[test]
fn every_passing_fixture_has_no_findings() {
    for check in every_check() {
        let out = run(&format!("{FIXTURES}/{}/pass/docs", name(check)));
        assert_eq!(out.stdout, b"", "{}", name(check));
        assert_eq!(out.stderr, b"", "{}", name(check));
        assert_eq!(out.status.code(), Some(0), "{}", name(check));
    }
}

// @ed(ed5b76ec-e8ad-4f3c-847d-fd5d8bcdd860)
#[test]
fn every_failing_fixture_reports_only_its_check() {
    let mut report = String::new();
    for check in every_check() {
        let out = run(&format!("{FIXTURES}/{}/fail/docs", name(check)));
        assert_eq!(out.stderr, b"", "{}", name(check));
        assert_eq!(out.status.code(), Some(1), "{}", name(check));
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            assert_eq!(finding["check"], name(check), "{line}");
            writeln!(report, "{line}").expect("a string accepts text");
        }
    }
    insta::assert_snapshot!(report);
}
