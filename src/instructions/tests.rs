use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Parser, Tag, TagEnd};

use super::{Role, text};

const FORMAT: &str = include_str!("norm/format.md");
const CONFIRMATION: &str = include_str!("norm/confirmation.md");
const CODE_REVIEW: &str = include_str!("norm/code-review.md");

const ROLES: [(&str, Role); 5] = [
    ("writer", Role::Writer),
    ("confirmer", Role::Confirmer),
    ("consumer", Role::Consumer),
    ("implementer", Role::Implementer),
    ("code-reviewer", Role::CodeReviewer),
];

fn instructions(role: Role, bundle: &str) -> String {
    text(role, bundle).expect("the instructions")
}

fn templates() -> Vec<String> {
    std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/templates"))
        .expect("the templates")
        .map(|entry| std::fs::read_to_string(entry.expect("an entry").path()).expect("a template"))
        .collect()
}

fn rules_and_checks() -> &'static str {
    FORMAT
        .get(
            FORMAT
                .find("\n## Rules\n")
                .expect("the Rules section")
                .saturating_add(1)..,
        )
        .expect("format v17 from Rules to its end")
}

struct FencedBlock {
    heading: Option<(HeadingLevel, String)>,
    info: String,
    raw: String,
    body: String,
}

struct Markdown {
    headings: Vec<(HeadingLevel, String)>,
    fenced: Vec<FencedBlock>,
    code_blocks: Vec<String>,
}

fn parse_markdown(source: &str) -> Markdown {
    let mut headings: Vec<(HeadingLevel, String)> = Vec::new();
    let mut fenced: Vec<FencedBlock> = Vec::new();
    let mut code_blocks: Vec<String> = Vec::new();
    let mut active_heading: Option<(HeadingLevel, String)> = None;
    let mut active_code: Option<(Option<String>, usize, String)> = None;

    for (event, range) in Parser::new(source).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                active_heading = Some((level, String::new()));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(heading) = active_heading.take() {
                    headings.push(heading);
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let info = match kind {
                    CodeBlockKind::Fenced(info) => Some(info.into_string()),
                    CodeBlockKind::Indented => None,
                };
                active_code = Some((info, range.start, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((info, start, body)) = active_code.take() {
                    code_blocks.push(body.clone());
                    if let Some(info) = info {
                        let raw = source
                            .get(start..range.end)
                            .expect("code block byte range")
                            .to_owned();
                        fenced.push(FencedBlock {
                            heading: headings.last().cloned(),
                            info,
                            raw,
                            body,
                        });
                    }
                }
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, heading)) = active_heading.as_mut() {
                    heading.push_str(&text);
                } else if let Some((_, _, body)) = active_code.as_mut() {
                    body.push_str(&text);
                }
            }
            _ => {}
        }
    }

    Markdown {
        headings,
        fenced,
        code_blocks,
    }
}

fn assert_four_backtick_markdown_fence(block: &FencedBlock, expected_body: &str, label: &str) {
    assert_eq!(block.info.trim(), "markdown", "{label}");
    let open = block.raw.lines().next().unwrap_or_default().trim();
    let open_ticks = open.bytes().take_while(|byte| *byte == b'`').count();
    assert_eq!(open_ticks, 4, "{label}: {open}");
    let close = block.raw.lines().last().unwrap_or_default().trim();
    assert_eq!(close, "````", "{label}: {close}");
    assert_eq!(block.body, expected_body, "{label}");
}

// @ed(0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b)
#[test]
fn the_five_role_words_parse_to_their_roles() {
    for (word, role) in ROLES {
        assert_eq!(Role::parse(word), Some(role), "{word}");
    }
}

// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
#[test]
fn every_role_prints_the_version_first() {
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for (word, role) in ROLES {
        assert_eq!(
            instructions(role, "docs").lines().next(),
            Some(version.as_str()),
            "{word}"
        );
    }
}

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
#[test]
fn the_writer_prints_format_v17_from_bundle_to_checks_and_every_template_unchanged() {
    let out = instructions(Role::Writer, "docs");
    assert!(out.contains(FORMAT), "format v17 from Bundle to Checks");
    let templates = templates();
    assert!(!templates.is_empty(), "the files of templates/");
    for template in templates {
        assert!(
            out.contains(&template),
            "{}",
            template.lines().next().unwrap_or_default()
        );
    }
}

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_confirmer_prints_what_a_confirmation_attests_and_the_rules_and_checks_unchanged() {
    let out = instructions(Role::Confirmer, "docs");
    assert!(out.contains(CONFIRMATION), "what a confirmation attests");
    assert!(
        out.contains(rules_and_checks()),
        "format v17's Rules and Checks"
    );
}

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
#[test]
fn the_code_reviewer_prints_the_code_review_norm_unchanged() {
    assert!(
        instructions(Role::CodeReviewer, "docs").contains(CODE_REVIEW),
        "the code review norm"
    );
}

// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
#[test]
fn the_writer_frames_format_v17_readme_and_each_copyable_template() {
    let out = instructions(Role::Writer, "docs");
    let parsed = parse_markdown(&out);
    let proc_headings = parse_markdown(Role::Writer.procedure()).headings;
    let format_headings = parse_markdown(FORMAT).headings;

    let copyable = [
        "project.md",
        "domain.md",
        "feature.md",
        "index.md",
        "log.md",
    ];
    let mut expected_headings = proc_headings;
    expected_headings.push((HeadingLevel::H1, "Format v17".to_owned()));
    expected_headings.extend(format_headings);
    expected_headings.push((HeadingLevel::H1, "Templates".to_owned()));
    for file in copyable {
        expected_headings.push((HeadingLevel::H2, file.to_owned()));
    }
    assert_eq!(parsed.headings, expected_headings);

    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/templates");
    let readme = std::fs::read_to_string(format!("{dir}/README.md")).expect("README.md");
    assert!(out.contains(&readme), "templates/README.md");
    for block in &parsed.code_blocks {
        assert!(!block.contains(FORMAT), "FORMAT must not be fenced");
        assert!(
            !block.contains(&readme),
            "templates/README.md must not be fenced"
        );
    }

    for file in copyable {
        let body = std::fs::read_to_string(format!("{dir}/{file}")).expect("a template");
        let matching: Vec<&FencedBlock> = parsed
            .fenced
            .iter()
            .filter(|block| block.heading == Some((HeadingLevel::H2, file.to_owned())))
            .collect();
        assert_eq!(matching.len(), 1, "{file}");
        assert_four_backtick_markdown_fence(matching[0], &body, file);
    }
}

// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
#[test]
fn the_confirmer_and_code_reviewer_frame_their_approved_texts() {
    let confirmer = instructions(Role::Confirmer, "docs");
    let confirmer_md = parse_markdown(&confirmer);
    let mut expected_confirmer = parse_markdown(Role::Confirmer.procedure()).headings;
    expected_confirmer.push((HeadingLevel::H2, "What a confirmation attests".to_owned()));
    expected_confirmer.push((HeadingLevel::H1, "Format v17".to_owned()));
    expected_confirmer.extend(parse_markdown(rules_and_checks()).headings);
    assert_eq!(confirmer_md.headings, expected_confirmer);
    for block in &confirmer_md.code_blocks {
        assert!(
            !block.contains(CONFIRMATION),
            "what a confirmation attests must not be fenced"
        );
        assert!(
            !block.contains(rules_and_checks()),
            "format v17 Rules and Checks must not be fenced"
        );
    }

    let reviewer = instructions(Role::CodeReviewer, "docs");
    let reviewer_md = parse_markdown(&reviewer);
    let mut expected_reviewer = parse_markdown(Role::CodeReviewer.procedure()).headings;
    expected_reviewer.push((HeadingLevel::H2, "Code review".to_owned()));
    assert_eq!(reviewer_md.headings, expected_reviewer);
    for block in &reviewer_md.code_blocks {
        assert!(
            !block.contains(CODE_REVIEW),
            "the code review norm must not be fenced"
        );
    }
}

// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
#[test]
fn the_writer_names_what_its_statement_fixes() {
    let out = instructions(Role::Writer, "docs");
    let (procedure, _) = out
        .split_once("\n## Bundle\n")
        .expect("the Bundle section of the format follows the procedure");
    for said in [
        "fenced block",
        "`status: draft`",
        "`verified`",
        "`index.md`",
        "`log.md`",
        "`emberdeck check --bundle docs`",
        "format v17 rule 12",
        "confirmer",
    ] {
        assert!(procedure.contains(said), "{said}");
    }
}

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_confirmer_names_what_its_statement_fixes() {
    let out = instructions(Role::Confirmer, "docs");
    for said in [
        "format v17 rule 15",
        "`emberdeck status --bundle docs`",
        "`emberdeck status <document> --bundle docs`",
        "`emberdeck confirm <document> --if-match <token> --by <actor> --bundle docs`",
        "`emberdeck confirm --baseline --if-match <token> --by <actor> --bundle docs`",
        "`emberdeck check --bundle docs`",
        "`approval_policy = \"on-request\"`",
        "`approvals_reviewer = \"user\"`",
        "`verified`",
    ] {
        assert!(out.contains(said), "{said}");
    }
}

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_persons_form_takes_baseline_in_the_place_of_the_path() {
    let out = instructions(Role::Confirmer, "docs");
    let form = "`emberdeck confirm --by-human <id> <path> --if-match <token> --bundle docs`";
    let paragraph = out
        .split("\n\n")
        .find(|paragraph| paragraph.contains(form))
        .expect("the person's form");
    assert!(paragraph.contains("`--baseline`"), "{paragraph}");
    assert!(paragraph.contains("`<path>`"), "{paragraph}");
}

// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
#[test]
fn the_implementer_names_what_its_statement_fixes() {
    let out = instructions(Role::Implementer, "docs");
    for said in [
        format!("`{}ed(<id>)`", '@'),
        "`emberdeck check --bundle docs`".to_owned(),
        "`docs/.emberdeck/config.json`".to_owned(),
    ] {
        assert!(out.contains(&said), "{said}");
    }
}

// @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
#[test]
fn the_consumer_names_what_its_statement_fixes() {
    let out = instructions(Role::Consumer, "docs");
    for said in [
        "`emberdeck status <document> --bundle docs`",
        "`\"buildable\":true`",
    ] {
        assert!(out.contains(said), "{said}");
    }
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_bundle_changes_nothing_of_the_output_but_its_name() {
    for (word, role) in ROLES {
        assert_eq!(
            instructions(role, "spec/product").replace("spec/product", "docs"),
            instructions(role, "docs"),
            "{word}"
        );
    }
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
// @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
#[test]
fn every_command_of_a_procedure_names_the_bundle_in_full() {
    for (role, commands) in [
        (
            Role::Writer,
            &["`emberdeck check --bundle spec/product`"][..],
        ),
        (
            Role::Confirmer,
            &[
                "`emberdeck status --bundle spec/product`",
                "`emberdeck status <document> --bundle spec/product`",
                "`emberdeck confirm <document> --if-match <token> --by <actor> --bundle spec/product`",
                "`emberdeck confirm --baseline --if-match <token> --by <actor> --bundle spec/product`",
                "`emberdeck confirm --by-human <id> <path> --if-match <token> --bundle spec/product`",
                "`emberdeck check --bundle spec/product`",
            ][..],
        ),
        (
            Role::Consumer,
            &["`emberdeck status <document> --bundle spec/product`"][..],
        ),
        (
            Role::Implementer,
            &["`emberdeck check --bundle spec/product`"][..],
        ),
        (
            Role::CodeReviewer,
            &[
                "`emberdeck status <file> --bundle spec/product`",
                "`emberdeck confirm <file> --if-match <token> --by <actor> --bundle spec/product`",
            ][..],
        ),
    ] {
        let out = instructions(role, "spec/product");
        for command in commands {
            assert!(out.contains(command), "{role:?}: {command}");
        }
        assert!(!out.contains("--bundle docs"), "{role:?}");
    }
}
