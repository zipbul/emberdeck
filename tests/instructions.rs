use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Parser, Tag, TagEnd};

const ROLES: [&str; 5] = [
    "writer",
    "confirmer",
    "consumer",
    "implementer",
    "code-reviewer",
];

fn run(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(directory)
        .args(args)
        .output()
        .expect("the binary runs")
}

fn instructions(role: &str) -> String {
    let root = tempfile::tempdir().expect("a temporary directory");
    let out = run(root.path(), &["instructions", role]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{role}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("UTF-8")
}

fn assert_holds(out: &str, expected: &[&str]) {
    for text in expected {
        assert!(out.contains(text), "{text}\n{out}");
    }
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

// @ed(abb41704-4a55-40a4-8d31-095138171480)
#[test]
fn each_role_exits_0_without_a_bundle() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for role in ROLES {
        let out = run(root.path(), &["instructions", role]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{role}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
#[test]
fn each_role_prints_the_version_as_its_first_line() {
    let version = format!("emberdeck {}", env!("CARGO_PKG_VERSION"));
    for role in ROLES {
        let out = instructions(role);
        assert_eq!(out.lines().next(), Some(version.as_str()), "{role}");
    }
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(d6bad2e4-4f4e-443c-ab4b-17c133d77fec)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_writer_names_the_draft_status_the_bundle_files_and_the_check() {
    let out = instructions("writer");
    let (procedure, _) = out
        .split_once("\n## Bundle\n")
        .expect("the Bundle section of the format follows the procedure");
    assert_holds(
        procedure,
        &[
            "`status: draft`",
            "`verified`",
            "`index.md`",
            "`log.md`",
            "`emberdeck check --bundle docs`",
        ],
    );
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_confirmer_names_the_baseline_command_and_the_codex_settings_of_a_persons_form() {
    assert_holds(
        &instructions("confirmer"),
        &[
            "`emberdeck confirm --baseline --if-match <token> --by <actor> --bundle docs`",
            "`approval_policy = \"on-request\"`",
            "`approvals_reviewer = \"user\"`",
        ],
    );
}

// @ed(f7d20c73-dfb1-45e3-b86d-b70c6c6466d2)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_confirmer_names_a_persons_form() {
    assert_holds(
        &instructions("confirmer"),
        &["`emberdeck confirm --by-human <id> <path> --if-match <token> --bundle docs`"],
    );
}

// @ed(6bcb2f39-161a-4417-a5e8-2b713d9826bf)
#[test]
fn the_confirmer_and_the_code_reviewer_confirm_under_their_own_actor() {
    for role in ["confirmer", "code-reviewer"] {
        let out = instructions(role);
        for actor in ["`claude-code/<model id>`", "`codex/<model>`"] {
            assert!(out.contains(actor), "{role}: {actor}\n{out}");
        }
    }
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(88351d55-02aa-440e-b3dd-daa124a480a5)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_consumer_names_the_status_command_and_the_buildable_line() {
    assert_holds(
        &instructions("consumer"),
        &[
            "`emberdeck status <document> --bundle docs`",
            "`\"buildable\":true`",
        ],
    );
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_implementer_names_the_declaration_the_check_and_the_configuration() {
    let declaration = format!("{}ed(<id>)", '@');
    assert_holds(
        &instructions("implementer"),
        &[
            declaration.as_str(),
            "`emberdeck check --bundle docs`",
            "`docs/.emberdeck/config.json`",
        ],
    );
}

// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
// @ed(71df46f2-3d68-4167-a5cc-9e337558e32c)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_code_reviewer_names_the_status_and_confirm_commands() {
    assert_holds(
        &instructions("code-reviewer"),
        &[
            "`emberdeck status <file> --bundle docs`",
            "`emberdeck confirm <file> --if-match <token> --by <actor> --bundle docs`",
        ],
    );
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_instructions_do_not_depend_on_the_bundle_state() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let clean = run(root.path(), &["instructions", "writer"]);
    assert_eq!(
        clean.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    let docs = root.path().join("docs");
    fs::create_dir_all(docs.join(".emberdeck")).expect("the directory");
    fs::write(docs.join("project.md"), "no frontmatter\n").expect("the file");
    fs::write(docs.join(".emberdeck/config.json"), "not json").expect("the file");
    let broken = run(root.path(), &["instructions", "writer"]);
    assert_eq!(
        broken.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&broken.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&broken.stdout),
        String::from_utf8_lossy(&clean.stdout),
        "the writer's instructions for a broken bundle and for none"
    );
}

// @ed(cbddbaef-4a50-4841-b617-dc88334848fa)
#[test]
fn an_unknown_role_exits_2_and_names_the_reinstall_with_its_bundle() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for role in ["auditor", "Writer", "reviewer", "code_reviewer", "writer "] {
        let out = run(root.path(), &["instructions", role, "--bundle", "spec"]);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{role:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let message = [out.stdout, out.stderr].concat();
        let message = String::from_utf8_lossy(&message);
        assert!(message.contains(role), "{role:?}: {message}");
        assert!(
            message.contains("emberdeck install --bundle spec"),
            "{role:?}: {message}"
        );
    }
}

// @ed(abb41704-4a55-40a4-8d31-095138171480)
#[cfg(target_os = "linux")]
#[test]
fn instructions_that_cannot_be_written_exit_2_naming_standard_output() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("Linux has /dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_emberdeck"))
        .current_dir(root.path())
        .args(["instructions", "writer"])
        .stdout(std::process::Stdio::from(full))
        .output()
        .expect("the binary runs");
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("standard output"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// @ed(62e10520-4e79-4c6a-8a9b-9bf10c28005c)
#[test]
fn a_bundle_path_install_refuses_exits_2_naming_it() {
    let root = tempfile::tempdir().expect("a temporary directory");
    for given in ["my docs", "../docs", "/docs", "./.", "문서"] {
        let out = run(root.path(), &["instructions", "writer", "--bundle", given]);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{given}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(given),
            "{given}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

// @ed(d95aeb2f-72da-48de-934e-42516de16f1b)
#[test]
fn a_role_that_carries_an_approved_text_runs_its_commands_with_the_options_and_the_bundle() {
    for role in ["writer", "confirmer", "code-reviewer"] {
        let out = instructions(role);
        let rule = out
            .split("\n\n")
            .find(|paragraph| paragraph.contains("approved"))
            .unwrap_or_else(|| panic!("{role}: no paragraph on the approved texts: {out}"));
        for said in ["run", "options", "bundle"] {
            assert!(rule.contains(said), "{role}: {said} in {rule}");
        }
    }
}

// @ed(8d83b0c1-abc1-4963-8977-b4f94610f137)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
#[test]
fn the_cli_frames_approved_texts_and_copyable_templates() {
    let writer = instructions("writer");
    let writer_md = parse_markdown(&writer);
    let format_pos = writer_md
        .headings
        .iter()
        .position(|heading| *heading == (HeadingLevel::H1, "Format v17".to_owned()))
        .expect("# Format v17 heading in writer");
    assert_eq!(
        writer_md.headings.get(format_pos.saturating_add(1)),
        Some(&(HeadingLevel::H2, "Bundle".to_owned()))
    );
    let copyable = [
        "project.md",
        "domain.md",
        "feature.md",
        "index.md",
        "log.md",
    ];
    let mut expected_tail = vec![
        (HeadingLevel::H2, "Checks".to_owned()),
        (HeadingLevel::H1, "Templates".to_owned()),
    ];
    for file in copyable {
        expected_tail.push((HeadingLevel::H2, file.to_owned()));
    }
    assert!(
        writer_md.headings.ends_with(&expected_tail),
        "{:?}",
        writer_md.headings
    );

    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/templates");
    let readme = fs::read_to_string(format!("{dir}/README.md")).expect("README.md");
    assert!(writer.contains(&readme));
    for block in &writer_md.code_blocks {
        assert!(!block.contains(&readme));
        assert!(!block.contains("## Bundle"));
    }
    for file in copyable {
        let body = fs::read_to_string(format!("{dir}/{file}")).expect("a template");
        let matching: Vec<&FencedBlock> = writer_md
            .fenced
            .iter()
            .filter(|block| block.heading == Some((HeadingLevel::H2, file.to_owned())))
            .collect();
        assert_eq!(matching.len(), 1, "{file}");
        let block = matching[0];
        assert_eq!(block.info.trim(), "markdown", "{file}");
        let open = block.raw.lines().next().unwrap_or_default().trim();
        let open_ticks = open.bytes().take_while(|byte| *byte == b'`').count();
        assert_eq!(open_ticks, 4, "{file}: {open}");
        let close = block.raw.lines().last().unwrap_or_default().trim();
        assert_eq!(close, "````", "{file}: {close}");
        assert_eq!(block.body, body, "{file}");
    }

    let confirmer = instructions("confirmer");
    let confirmer_md = parse_markdown(&confirmer);
    assert!(
        confirmer_md.headings.ends_with(&[
            (HeadingLevel::H2, "What a confirmation attests".to_owned()),
            (HeadingLevel::H1, "Format v17".to_owned()),
            (HeadingLevel::H2, "Rules".to_owned()),
            (HeadingLevel::H2, "Checks".to_owned()),
        ]),
        "{:?}",
        confirmer_md.headings
    );
    for block in &confirmer_md.code_blocks {
        assert!(!block.contains("## What a confirmation attests"));
        assert!(!block.contains("## Rules"));
    }

    let reviewer = instructions("code-reviewer");
    let reviewer_md = parse_markdown(&reviewer);
    assert!(
        reviewer_md
            .headings
            .ends_with(&[(HeadingLevel::H2, "Code review".to_owned())]),
        "{:?}",
        reviewer_md.headings
    );
    for block in &reviewer_md.code_blocks {
        assert!(!block.contains("## Code review"));
    }
}
