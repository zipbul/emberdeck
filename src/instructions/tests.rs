use super::{Role, text};

const WORDS: [&str; 5] = [
    "writer",
    "confirmer",
    "consumer",
    "implementer",
    "code-reviewer",
];

const FORMAT: &str = include_str!("norm/format.md");
const CONFIRMATION: &str = include_str!("norm/confirmation.md");
const CODE_REVIEW: &str = include_str!("norm/code-review.md");

fn instructions(word: &str, bundle: &str) -> String {
    text(Role::parse(word).expect(word), bundle).expect("the instructions")
}

fn headings(text: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    let mut offset = 0usize;
    let mut fenced = false;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        if bare.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            let level = bare
                .chars()
                .take_while(|character| *character == '#')
                .count();
            if level > 0 && bare.chars().nth(level) == Some(' ') {
                found.push((offset, level, bare));
            }
        }
        offset = offset.saturating_add(line.len());
    }
    found
}

fn sections(text: &'static str, first: &str, last: &str) -> &'static str {
    let headings = headings(text);
    let (start, _, _) = headings
        .iter()
        .find(|(_, _, line)| line.starts_with(first))
        .expect(first);
    let (last_start, last_level, _) = headings
        .iter()
        .find(|(offset, _, line)| offset >= start && line.starts_with(last))
        .expect(last);
    let end = headings
        .iter()
        .find(|(offset, level, _)| offset > last_start && level <= last_level)
        .map_or(text.len(), |(offset, _, _)| *offset);
    text.get(*start..end).expect("a section")
}

fn section(text: &'static str, heading: &str) -> &'static str {
    sections(text, heading, heading)
}

fn templates() -> Vec<String> {
    let mut texts: Vec<String> =
        std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/templates"))
            .expect("the templates")
            .map(|entry| {
                std::fs::read_to_string(entry.expect("an entry").path()).expect("a template")
            })
            .collect();
    texts.sort();
    texts
}

fn approved(word: &str) -> Vec<String> {
    match word {
        "writer" => {
            let mut texts = vec![sections(FORMAT, "## Bundle", "## Checks").to_owned()];
            texts.extend(templates());
            texts
        }
        "confirmer" => [
            section(CONFIRMATION, "## What a confirmation attests"),
            section(FORMAT, "## Rules"),
            section(FORMAT, "## Checks"),
        ]
        .map(str::to_owned)
        .to_vec(),
        "code-reviewer" => vec![section(CODE_REVIEW, "## Code review").to_owned()],
        _ => Vec::new(),
    }
}

fn procedure(word: &str, bundle: &str) -> String {
    approved(word)
        .iter()
        .fold(instructions(word, bundle), |rest, approved| {
            rest.replacen(approved.as_str(), "", 1)
        })
}

fn spans(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

// @ed(0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b)
// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
#[test]
fn the_five_role_words_parse_and_nothing_else_does() {
    for word in WORDS {
        assert!(Role::parse(word).is_some(), "{word}");
    }
    for word in ["", "Writer", "reviewer", "code_reviewer", "writer "] {
        assert_eq!(Role::parse(word), None, "{word}");
    }
}

// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn every_role_prints_the_version_first_and_its_approved_texts_whole() {
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for word in WORDS {
        let out = instructions(word, "docs");
        assert_eq!(out.lines().next(), Some(version.as_str()), "{word}");
        for approved in approved(word) {
            assert!(
                out.contains(&approved),
                "{word}: {}",
                approved.lines().next().unwrap_or_default()
            );
        }
    }
}

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_confirmer_reviews_one_snapshot_whole() {
    let out = instructions("confirmer", "docs")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for said in [
        "Review every document awaiting confirmation on one snapshot of the bundle, collect the corrections and have them made together, then review the final snapshot and record it document by document, in any order.",
        "point the review at the change and do not narrow it",
    ] {
        assert!(out.contains(said), "{said}");
    }
    assert!(!out.contains("dependencies before"));
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_bundle_is_written_into_every_command_of_a_procedure_and_changes_nothing_else() {
    for word in WORDS {
        let docs = instructions(word, "docs");
        let other = instructions(word, "spec/product");
        assert_eq!(other.replace("spec/product", "docs"), docs, "{word}");
        let procedure = procedure(word, "spec/product");
        let commands: Vec<&str> = spans(&procedure)
            .filter(|span| span.starts_with("emberdeck "))
            .collect();
        assert!(!commands.is_empty(), "{word}");
        for command in commands {
            assert!(command.contains("spec/product"), "{word}: {command}");
        }
    }
}

// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
#[test]
fn the_implementer_prints_the_code_declaration() {
    let declaration = format!("{}ed(<id>)", '@');
    assert!(instructions("implementer", "docs").contains(&declaration));
}
