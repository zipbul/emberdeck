use super::{Approved, OPEN, Role, excerpt, text};

fn approved_texts() -> Vec<&'static Approved> {
    Role::ALL.iter().flat_map(|role| role.approved()).collect()
}

// @ed(0f04b7bf-e7fd-463e-96f5-1f0f1b09a15b)
// @ed(cfbbea59-c3a4-4e79-a8c8-29923124d526)
#[test]
fn the_five_role_words_parse_and_nothing_else_does() {
    let words: Vec<&str> = Role::ALL.iter().map(|role| role.word()).collect();
    assert_eq!(
        words,
        [
            "writer",
            "confirmer",
            "consumer",
            "implementer",
            "code-reviewer"
        ]
    );
    for role in Role::ALL {
        assert_eq!(Role::parse(role.word()), Some(role));
    }
    for word in ["", "Writer", "reviewer", "code_reviewer", "writer "] {
        assert_eq!(Role::parse(word), None, "{word}");
    }
}

#[test]
fn an_excerpt_runs_from_its_marker_to_the_next_one() {
    assert_eq!(
        excerpt("a\n## B\nb\n## C\nc", "## B\n", Some("## C")),
        Some("## B\nb\n")
    );
    assert_eq!(excerpt("abc", "", None), Some("abc"));
    assert_eq!(excerpt("abc", "x", None), None);
    assert_eq!(excerpt("abc", "b", Some("x")), None);
}

// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
#[test]
fn each_approved_text_is_cut_at_markers_that_occur_once_and_ends_a_line() {
    for approved in approved_texts() {
        if !approved.from.is_empty() {
            assert_eq!(
                approved.text.matches(approved.from).count(),
                1,
                "{}",
                approved.from
            );
        }
        let body =
            excerpt(approved.text, approved.from, approved.to).expect("the markers are found");
        assert!(body.ends_with('\n'), "{}", approved.from);
        assert!(!body.contains(OPEN), "{}", approved.from);
    }
}

// @ed(975f9257-c8f3-4a62-8957-96eed67b1a56)
// @ed(d5dc5170-0c10-444f-bfde-c75ae10943ea)
// @ed(cb1894b8-ae6f-4077-acdd-7f763b65873a)
#[test]
fn every_role_prints_the_version_its_procedure_and_its_approved_texts_whole() {
    for role in Role::ALL {
        let out = text(role, "docs").expect("the instructions");
        let first = format!(
            "emberdeck {}\n\n{}",
            env!("CARGO_PKG_VERSION"),
            role.procedure().lines().next().expect("a title")
        );
        assert!(out.starts_with(&first), "{role:?}");
        for approved in role.approved() {
            let body =
                excerpt(approved.text, approved.from, approved.to).expect("the markers are found");
            let printed = format!(
                "\n<!-- Approved text, printed as approved: {} -->\n\n{body}<!-- End of the approved text -->\n",
                approved.label
            );
            assert!(out.contains(&printed), "{role:?}: {}", approved.from);
        }
        assert!(
            out.chars().count() < 25_000,
            "{role:?}: {}",
            out.chars().count()
        );
    }
}

// @ed(7199ee6f-7b00-48ae-be9f-18371a2d2446)
#[test]
fn the_bundle_is_written_into_every_command_of_a_procedure_and_changes_nothing_else() {
    for role in Role::ALL {
        let docs = text(role, "docs").expect("the instructions");
        let other = text(role, "spec/product").expect("the instructions");
        assert_eq!(other.replace("spec/product", "docs"), docs, "{role:?}");
        let procedure = other
            .split("\n<!-- Approved text")
            .next()
            .expect("a procedure");
        assert!(
            !procedure.contains("{bundle}") && !procedure.contains("{declaration}"),
            "{role:?}"
        );
        let commands: Vec<&str> = procedure
            .split('`')
            .skip(1)
            .step_by(2)
            .filter(|span| span.starts_with("emberdeck "))
            .collect();
        assert!(!commands.is_empty(), "{role:?}");
        for command in commands {
            assert!(command.contains("spec/product"), "{role:?}: {command}");
        }
        let parts: Vec<&str> = procedure.split('\u{60}').collect();
        for pair in parts.chunks(2) {
            if let [before, span] = pair
                && before.ends_with(char::is_whitespace)
                && before
                    .split_whitespace()
                    .next_back()
                    .is_some_and(|word| word.eq_ignore_ascii_case("run"))
            {
                assert!(
                    span.starts_with("emberdeck ") && span.contains("spec/product"),
                    "{role:?}: {span}"
                );
            }
        }
    }
}

// @ed(ddbd979b-e218-4411-b740-4e5d86535cac)
#[test]
fn only_the_implementer_prints_the_code_declaration_and_no_procedure_holds_it() {
    for role in Role::ALL {
        assert!(!role.procedure().contains(OPEN), "{role:?}");
        let out = text(role, "docs").expect("the instructions");
        assert_eq!(
            out.matches(OPEN).count(),
            usize::from(role == Role::Implementer),
            "{role:?}"
        );
    }
    let implementer = text(Role::Implementer, "docs").expect("the instructions");
    assert!(implementer.contains(&format!("`{OPEN}<id>)`")));
}

// @ed(d95aeb2f-72da-48de-934e-42516de16f1b)
#[test]
fn a_role_whose_approved_texts_name_a_command_says_to_run_it_with_the_bundle() {
    fn names_a_command(text: &str) -> bool {
        text.split('`').skip(1).step_by(2).any(|span| {
            let span = span.strip_prefix("emberdeck ").unwrap_or(span);
            ["check", "status", "confirm"].iter().any(|command| {
                span.strip_prefix(command)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
            })
        })
    }
    let mut naming = Vec::new();
    for role in Role::ALL {
        let names = role.approved().iter().any(|approved| {
            names_a_command(
                excerpt(approved.text, approved.from, approved.to).expect("the markers are found"),
            )
        });
        assert_eq!(
            names,
            role.procedure().contains(", with the bundle."),
            "{role:?}"
        );
        if names {
            naming.push(role);
        }
    }
    assert_eq!(naming, [Role::Confirmer, Role::CodeReviewer]);
    assert!(!names_a_command("`status: draft` and `checks`"));
}
