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

const BUNDLES: [&str; 2] = ["docs", "spec/product"];

fn instructions(role: Role, bundle: &str) -> String {
    text(role, bundle).expect("the instructions")
}

fn procedure(role: Role, bundle: &str) -> String {
    let out = instructions(role, bundle);
    let approved = match role {
        Role::Writer => "\n# Format v18\n",
        Role::Confirmer => "\n## What a confirmation attests\n",
        Role::CodeReviewer => "\n## Code review\n",
        Role::Consumer | Role::Implementer => return out,
    };
    let (procedure, _) = out
        .split_once(approved)
        .expect("the approved texts follow the procedure");
    procedure.to_owned()
}

fn headings_after_the_procedure(role: Role, parsed: &Markdown) -> Vec<(HeadingLevel, String)> {
    let procedure = parse_markdown(role.procedure()).headings;
    let (first, approved) = parsed
        .headings
        .split_at_checked(procedure.len())
        .expect("the headings of the procedure");
    assert_eq!(first, procedure);
    let mut approved = approved.to_vec();
    approved.sort();
    approved
}

fn section(procedure: &str, heading: &str) -> String {
    procedure
        .split("\n## ")
        .find_map(|section| section.strip_prefix(heading)?.strip_prefix('\n'))
        .unwrap_or_else(|| panic!("no section {heading}: {procedure}"))
        .to_owned()
}

fn says(text: &str, expected: &[&str]) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let line = words.join(" ");
    for said in expected {
        assert!(line.contains(said), "{said}\n{text}");
    }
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
        .expect("format v18 from Rules to its end")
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
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
#[test]
fn the_writer_prints_format_v18_from_bundle_to_checks_and_every_template_unchanged() {
    let templates = templates();
    assert!(!templates.is_empty(), "the files of templates/");
    for bundle in BUNDLES {
        let out = instructions(Role::Writer, bundle);
        assert!(out.contains(FORMAT), "{bundle}: format v18");
        for template in &templates {
            assert!(
                out.contains(template),
                "{bundle}: {}",
                template.lines().next().unwrap_or_default()
            );
        }
    }
}

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_confirmer_prints_what_a_confirmation_attests_and_the_rules_and_checks_unchanged() {
    for bundle in BUNDLES {
        let out = instructions(Role::Confirmer, bundle);
        assert!(
            out.contains(CONFIRMATION),
            "{bundle}: what a confirmation attests"
        );
        assert!(
            out.contains(rules_and_checks()),
            "{bundle}: format v18's Rules and Checks"
        );
    }
}

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
#[test]
fn the_code_reviewer_prints_the_code_review_norm_unchanged() {
    for bundle in BUNDLES {
        assert!(
            instructions(Role::CodeReviewer, bundle).contains(CODE_REVIEW),
            "{bundle}: the code review norm"
        );
    }
}

// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
#[test]
fn the_writer_frames_format_v18_readme_and_each_copyable_template() {
    let out = instructions(Role::Writer, "docs");
    let parsed = parse_markdown(&out);

    let copyable = [
        "project.md",
        "domain.md",
        "feature.md",
        "index.md",
        "log.md",
    ];
    let mut expected = parse_markdown(FORMAT).headings;
    expected.push((HeadingLevel::H1, "Format v18".to_owned()));
    expected.push((HeadingLevel::H1, "Templates".to_owned()));
    for file in copyable {
        expected.push((HeadingLevel::H2, file.to_owned()));
    }
    expected.sort();
    assert_eq!(
        headings_after_the_procedure(Role::Writer, &parsed),
        expected
    );
    assert!(out.contains(&format!("\n# Format v18\n\n{FORMAT}")));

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
    let mut expected = parse_markdown(rules_and_checks()).headings;
    expected.push((HeadingLevel::H2, "What a confirmation attests".to_owned()));
    expected.push((HeadingLevel::H1, "Format v18".to_owned()));
    expected.sort();
    assert_eq!(
        headings_after_the_procedure(Role::Confirmer, &confirmer_md),
        expected
    );
    assert!(confirmer.contains(&format!("\n# Format v18\n\n{}", rules_and_checks())));
    for block in &confirmer_md.code_blocks {
        assert!(
            !block.contains(CONFIRMATION),
            "what a confirmation attests must not be fenced"
        );
        assert!(
            !block.contains(rules_and_checks()),
            "format v18 Rules and Checks must not be fenced"
        );
    }

    let reviewer = instructions(Role::CodeReviewer, "docs");
    let reviewer_md = parse_markdown(&reviewer);
    assert_eq!(
        headings_after_the_procedure(Role::CodeReviewer, &reviewer_md),
        [(HeadingLevel::H2, "Code review".to_owned())]
    );
    for block in &reviewer_md.code_blocks {
        assert!(
            !block.contains(CODE_REVIEW),
            "the code review norm must not be fenced"
        );
    }
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
#[test]
fn the_writer_names_what_its_statement_fixes() {
    let procedure = procedure(Role::Writer, "docs");
    says(
        &section(&procedure, "Before you write"),
        &[
            "has discussed with you what the product must do",
            "Where a record of the discussion exists, cite it",
            "A choice nobody made",
            "ask the person, and record the answer as a decision",
        ],
    );
    says(
        &section(&procedure, "A new document"),
        &[
            "`emberdeck new project --bundle docs`",
            "`emberdeck new domain <path> --bundle docs`",
            "`emberdeck new feature <domain> <name> --bundle docs`",
            "Add each rule, decision and requirement with `emberdeck new <kind> <document> --bundle docs`",
            "Fill every placeholder",
            "Run `emberdeck check --bundle docs` and correct the documents until it prints nothing",
        ],
    );
    says(
        &section(&procedure, "A change"),
        &[
            "Edit the document, adding each new rule, decision and requirement with `emberdeck new <kind> <document> --bundle docs`",
            "`emberdeck check --bundle docs`",
            "In every document that a `trust-status` or `trust-verified` finding names, and only there, write `status: draft` in place of the `verified` lines",
        ],
    );
    says(
        &section(&procedure, "A removal"),
        &[
            "the rule on removal of format v18",
            "A code finding of a declaration of the removed item is left until the documents are confirmed",
        ],
    );
    says(&section(&procedure, "Then"), &["over to the confirmer"]);
}

// @ed(25cfc8a3-0184-43d3-bda7-546cbdda3880)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_confirmer_names_what_its_statement_fixes() {
    let procedure = procedure(Role::Confirmer, "docs");
    says(
        &section(&procedure, "Confirm the documents"),
        &[
            "`emberdeck status --bundle docs`",
            "`emberdeck status <document> --bundle docs`",
            "Review every document awaiting confirmation on this one snapshot",
            "each part that `changes` lists as added or changed",
            "each part that uses a footnote or link reference definition that `changes` lists as changed",
            "the questions of the part itself and of its direct links",
            "each other part that `flags` names, an Open issues bullet's included: the questions of its direct links",
            "Every other judgment stands",
            "remove its `verified` lines and write `status: draft` in their place",
            "Collect the corrections of all documents and make them together",
            "Review on it every part that differs from the snapshot reviewed first and what those parts flag",
            "in one shell invocation under your own actor",
            "`emberdeck confirm --by <actor> <document> --if-match <token> --bundle docs` with the token kept",
            "only when it exits 0, replace the document's `status: draft` line with the three lines it printed",
            "After the last, run `emberdeck check --bundle docs` and `emberdeck status --bundle docs` once",
        ],
    );
    says(
        &section(&procedure, "Before a build or a merge"),
        &[
            "before a merge, not after each edit",
            "`token`, which you keep",
            "judge each part of `change_set` against every document of `scope`, and read every part `visits` lists",
            "`emberdeck confirm --by <actor> --baseline --if-match <token> --bundle docs`",
        ],
    );
    says(
        &section(&procedure, "A person's confirmation"),
        &[
            "Only when the person asks you to record their own review or baseline",
            "`emberdeck confirm --by-human <id> <path> --if-match <token> --bundle docs`",
            "one command for each document and one for the baseline",
            "In Codex, only in a new interactive session with `approval_policy = \"on-request\"` and `approvals_reviewer = \"user\"`, which the person sets",
            "In agy, only where the person added the prompt rule",
        ],
    );
}

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
#[test]
fn the_confirmer_names_each_refusal_with_its_next_step() {
    let refusals = section(
        &procedure(Role::Confirmer, "docs"),
        "When `confirm` refuses",
    );
    let bullets: Vec<&str> = refusals.split("\n- ").skip(1).collect();
    for (refusal, step) in [
        ("The token differs", "Start again at 1"),
        ("another baseline was recorded", "Start again at 1"),
        ("no document needs one", "Start again at 1"),
        ("placeholder", "start again at 1"),
        (
            "A finding other than `trust-record`, `trust-status`, `trust-verified` and the `code-` findings",
            "start again at 1",
        ),
        ("not an OKF actor", "use the forms above"),
        ("given with `--by`", "use the person's form above"),
        ("`--by-human=<id>`", "use the person's form above"),
        (
            "anywhere but directly after `confirm`",
            "use the person's form above",
        ),
        ("itself starts with `human:`", "use the person's form above"),
    ] {
        let bullet = bullets
            .iter()
            .find(|bullet| bullet.contains(refusal))
            .unwrap_or_else(|| panic!("{refusal}: {refusals}"));
        says(bullet, &[step]);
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

// @ed(3cf0cedc-1d5f-4440-9b6c-6bb4270fd51d)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
#[test]
fn the_implementer_names_what_its_statement_fixes() {
    let declaration = format!(
        "On the code that carries out a requirement, and on its test, write the code declaration `{}ed(<id>)`",
        '@'
    );
    says(
        &procedure(Role::Implementer, "docs"),
        &[
            "A change to what the product does edits and confirms the documents first",
            &declaration,
            "Declare requirements only",
            "Write no other comment: what explains the product's behaviour lives in the documents, a design reason worth keeping in a record outside them",
            "`emberdeck status <document> --bundle docs`. When its line says `\"needs_baseline\":true`, review and record the next baseline first",
            "Run `emberdeck check --bundle docs`",
            "is left out of the scan",
            "`docs/.emberdeck/config.json`",
            "The change is done when `emberdeck status <document> --bundle docs`, run for each document whose requirements the change adds or changes, shows",
            "a code declaration of every such requirement that code carries out",
            "Hand over to the code reviewer",
        ],
    );
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
#[test]
fn the_consumer_names_what_its_statement_fixes() {
    says(
        &procedure(Role::Consumer, "docs"),
        &[
            "Run `emberdeck status <document> --bundle docs`",
            "Build from the whole document and the documents it links to only when its line says `\"buildable\":true`",
            "When its line says `\"needs_baseline\":true`, review and record the next baseline first",
            "Have each document of its scope that is not confirmed",
            "correct each finding that blocks it",
            "or ask the person",
        ],
    );
}

// @ed(68bd3378-531b-4395-825b-d153c3522f72)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
// @ed(957b26be-1f27-48c0-9ae9-630aeb3366cf)
// @ed(e8179975-942f-4256-be16-dde2c0cffed8)
// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
#[test]
fn the_code_reviewer_names_what_its_statement_fixes() {
    let procedure = procedure(Role::CodeReviewer, "docs");
    says(
        &procedure,
        &[
            "Run `emberdeck status <file> --bundle docs`",
            "Review it against each requirement it declares",
            "and against each removed code link",
            "record the gap there through the writer",
            "Open issues bullet",
            "`emberdeck confirm --by <actor> <file> --if-match <token> --bundle docs`",
            "Read the receipt",
        ],
    );
    let refusals = section(&procedure, "When `confirm` refuses");
    let bullets: Vec<&str> = refusals.split("\n- ").skip(1).collect();
    for (refusal, step) in [
        ("The token differs", "Start again at 1"),
        ("`code-token`", "start again at 1"),
        ("`code-id`", "start again at 1"),
        ("`code-kind`", "start again at 1"),
        ("the ID of two items", "start again at 1"),
        ("not buildable", "start again at 1"),
        (
            "`docs/.emberdeck/config.json` is invalid",
            "start again at 1",
        ),
        ("The actor is refused", "use the forms above"),
    ] {
        let bullet = bullets
            .iter()
            .find(|bullet| bullet.contains(refusal))
            .unwrap_or_else(|| panic!("{refusal}: {refusals}"));
        says(bullet, &[step]);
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
                "`emberdeck confirm --by <actor> <document> --if-match <token> --bundle spec/product`",
                "`emberdeck confirm --by <actor> --baseline --if-match <token> --bundle spec/product`",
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
                "`emberdeck confirm --by <actor> <file> --if-match <token> --bundle spec/product`",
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

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn a_procedure_names_no_command_without_the_bundle_and_no_other_bundle() {
    for (word, role) in ROLES {
        let procedure = procedure(role, "spec/product");
        let commands: Vec<String> = Parser::new(&procedure)
            .filter_map(|event| match event {
                Event::Code(code) if code.starts_with("emberdeck ") => Some(code.into_string()),
                _ => None,
            })
            .collect();
        assert!(!commands.is_empty(), "{word}: {procedure}");
        for command in commands {
            assert!(
                command.ends_with(" --bundle spec/product"),
                "{word}: {command}"
            );
        }
        assert!(!procedure.contains("docs"), "{word}: {procedure}");
    }
}
