use proptest::prelude::*;

use super::{Change, Page, Place, Unusable, document, id, indexed, item, logged, refusal};
use crate::format::{Field, ItemKind, Kind, placeholder};
use crate::markdown::Block;
use crate::okf::{self, Status};
use crate::{Code, Contents, File, Finding};

const DATE: &str = "2026-12-22";
const ID: &str = "c4e13567-a88d-4273-a704-c401d7bf1d8f";
const KINDS: [ItemKind; 3] = [ItemKind::Rule, ItemKind::Decision, ItemKind::Requirement];
const FILES: [&str; 3] = ["project.md", "index.md", "log.md"];
const PROJECT: &str = "---\ntype: Project\nstatus: draft\n---\n";
const DOMAIN: &str = "---\ntype: Domain\nstatus: draft\n---\n";
const FEATURE: &str = "---\ntype: Feature\nstatus: draft\n---\n";
const INDEX: &str = "# Group\n\n* [Project](project.md)\n";

const SECTIONS: [(&str, &str); 7] = [
    ("Purpose", "The text."),
    ("Terms", "- **term**: A definition."),
    (
        "Rules",
        "## {{title}}\n\n- ID: e77ea558-b430-4f22-a96e-15c192496e30\n- Statement: {{text}}\n- Source: {{text}}",
    ),
    (
        "Decisions",
        "## {{title}}\n\n- ID: c18c9ae7-2835-4e88-b194-a620a1f44924\n- Statement: {{text}}\n- Rationale: {{text}}\n- Alternatives: {{text}}",
    ),
    (
        "Use cases",
        "## Act\n\n- Actor: an agent\n\n1. The agent acts.",
    ),
    (
        "Requirements",
        "## {{title}}\n\n- ID: 06e2dbd0-4b09-4e1d-9fb2-a09e2e9940c2\n- Statement: {{text}}\n- Rationale: {{text}}",
    ),
    ("Open issues", "- An open question. Affects: none"),
];

fn contents(files: &[(&str, &str)]) -> Contents {
    let files: Vec<File> = files
        .iter()
        .map(|(path, text)| File {
            path: (*path).to_owned(),
            bytes: text.as_bytes().to_vec(),
        })
        .collect();
    crate::tests::contents(&files)
}

fn linked() -> Contents {
    Contents {
        links: vec!["linked".to_owned()],
        ..Contents::default()
    }
}

fn refused(named: &str, contents: Contents, place: &Place) -> Vec<String> {
    let named = named.to_owned();
    refusal(&Contents { named, ..contents }, place)
}

fn domain(path: &str) -> Place {
    Place::domain(&linked(), path).expect(path)
}

fn feature(domain: &str, name: &str) -> Place {
    Place::feature(&linked(), domain, name).expect(name)
}

fn apply(contents: &mut Contents, changes: impl IntoIterator<Item = Change>) {
    for change in changes {
        contents.files.retain(|file| file.path != change.path);
        contents.files.push(File {
            path: change.path,
            bytes: change.after.into_bytes(),
        });
    }
}

fn create(contents: &mut Contents, place: &Place) {
    let changes = document(contents, place, DATE).expect("an index and a log of text");
    apply(contents, changes);
}

fn findings(contents: &Contents) -> Vec<Finding> {
    crate::check(contents, &Code::default(), None)
}

fn text(contents: &Contents, path: &str) -> String {
    let file = contents.files.iter().find(|file| file.path == path);
    String::from_utf8(file.expect(path).bytes.clone()).expect("UTF-8")
}

fn subsets<T: Copy>(all: &[T]) -> Vec<Vec<T>> {
    all.iter().fold(vec![Vec::new()], |subsets, one| {
        let with = subsets
            .iter()
            .map(|subset| [subset.as_slice(), &[*one]].concat());
        subsets.iter().cloned().chain(with).collect()
    })
}

fn bodies() -> impl Iterator<Item = String> {
    subsets(&SECTIONS).into_iter().map(|sections| {
        sections
            .iter()
            .flat_map(|(name, text)| ["\n# ", *name, "\n\n", *text, "\n"])
            .collect()
    })
}

fn keeps(before: &str, after: &str) -> bool {
    let (before, after) = (before.as_bytes(), after.as_bytes());
    let same = before
        .iter()
        .zip(after)
        .take_while(|(one, other)| one == other)
        .count();
    after[same..].ends_with(&before[same..])
}

fn starts(place: &Place, path: &str, kind: Kind) {
    let mut contents = Contents::default();
    create(&mut contents, place);
    let (read, _) = crate::read(&contents);
    let created: Vec<(&str, Kind, usize)> = read
        .documents
        .iter()
        .map(|document| (document.path.as_str(), document.kind, document.items.len()))
        .collect();
    assert_eq!(created, [(path, kind, 0)]);
    let statuses: Vec<Status> = read
        .bundle
        .concepts
        .iter()
        .map(|concept| concept.status)
        .collect();
    assert_eq!(statuses, [Status::Draft], "{path}");
}

// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
#[test]
fn the_project_document_is_a_draft_without_items_at_the_root() {
    starts(&Place::project(), "project.md", Kind::Project);
}

// @ed(a87f039f-7828-4168-afc0-51b161cd89db)
#[test]
fn a_domain_document_is_a_draft_without_items_named_after_its_directory() {
    for (path, document) in [
        ("billing", "billing/billing.md"),
        ("billing/invoices", "billing/invoices/invoices.md"),
        ("./billing//invoices/", "billing/invoices/invoices.md"),
        ("shop/../billing", "billing/billing.md"),
        (".emberdeck-use", ".emberdeck-use/.emberdeck-use.md"),
        ("linked-use", "linked-use/linked-use.md"),
    ] {
        starts(&domain(path), document, Kind::Domain);
    }
}

// @ed(5af0d1b7-a88b-44c7-9eed-08109d37a85d)
#[test]
fn a_feature_document_is_a_draft_without_items_in_its_domains_directory() {
    for (domain, name, document) in [
        ("billing", "refund", "billing/refund.md"),
        ("billing/invoices", "late", "billing/invoices/late.md"),
        ("billing/invoices", "billing", "billing/invoices/billing.md"),
        ("billing", "refund.v2", "billing/refund.v2.md"),
    ] {
        starts(&feature(domain, name), document, Kind::Feature);
    }
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[test]
fn a_directory_that_holds_no_domain_of_the_bundle_is_refused_by_name() {
    for path in [
        "",
        ".",
        "./",
        "a/..",
        "..",
        "../a",
        "a/../..",
        "/",
        "/a",
        ".emberdeck",
        "./.emberdeck/",
        ".emberdeck/a",
        "linked",
        "linked/a",
    ] {
        for refused in [
            Place::domain(&linked(), path),
            Place::feature(&linked(), path, "refund"),
        ] {
            let reason = refused.expect_err(path);
            assert!(reason.contains(path), "{path}: {reason}");
        }
    }
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[test]
fn a_name_that_is_no_segment_or_its_domains_is_refused_by_name() {
    for name in ["", ".", "..", "a/b", "a/", "/a", "billing"] {
        let reason = Place::feature(&linked(), "shop/billing", name).expect_err(name);
        assert!(reason.contains(name), "{name}: {reason}");
    }
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[test]
fn a_document_that_would_be_an_index_or_a_log_is_refused_by_name() {
    for name in ["index", "log"] {
        let nested = format!("shop/{name}");
        for (argument, refused) in [
            (name, Place::domain(&linked(), name)),
            (&nested, Place::domain(&linked(), &nested)),
            (name, Place::feature(&linked(), "shop", name)),
        ] {
            let reason = refused.expect_err(argument);
            assert!(reason.contains(argument), "{argument}: {reason}");
        }
    }
}

// @ed(5d8c8eae-3940-416e-a4db-0da1b763d36f)
#[test]
fn a_document_that_exists_is_refused_by_name() {
    let files = [
        ("project.md", PROJECT),
        ("index.md", INDEX),
        ("log.md", ""),
        ("billing/billing.md", DOMAIN),
    ];
    for (place, path) in [
        (Place::project(), "docs/project.md"),
        (domain("billing"), "docs/billing/billing.md"),
        (feature("billing", "refund"), "docs/billing/refund.md"),
        (feature("billing", "gone"), "docs/billing/gone.md"),
    ] {
        let mut contents = contents(&files);
        apply(
            &mut contents,
            [Change {
                path: "billing/refund.md".to_owned(),
                before: None,
                after: FEATURE.to_owned(),
            }],
        );
        contents.links.push("billing/gone.md".to_owned());
        let reasons = refused("docs", contents, &place).join("\n");
        assert!(reasons.contains(path), "{path}: {reasons}");
    }
}

// @ed(54e2491d-9a06-4a94-95c7-48b68357359e)
#[test]
fn each_missing_file_of_the_root_is_named_with_the_start_only_without_project_md() {
    for held in subsets(&FILES) {
        let files: Vec<(&str, &str)> = held.iter().map(|file| (*file, "")).collect();
        let reasons = refused("./spec/", contents(&files), &domain("billing")).join("\n");
        for file in FILES {
            assert_eq!(
                reasons.contains(&format!("spec/{file}")),
                !held.contains(&file),
                "{held:?}: {file}: {reasons}"
            );
        }
        assert_eq!(
            reasons.contains("emberdeck new project --bundle ./spec/"),
            !held.contains(&"project.md"),
            "{held:?}: {reasons}"
        );
    }
}

// @ed(90d66f08-e32f-4a71-8831-b3a88e153277)
#[test]
fn each_directory_above_the_document_without_its_domain_document_is_named() {
    let top = ("a/a.md", DOMAIN);
    let sub = ("a/b/b.md", DOMAIN);
    let other = ("a/b/b.md", FEATURE);
    for (place, held, missing) in [
        (domain("a"), vec![], vec![]),
        (domain("a/b"), vec![], vec!["a/a.md"]),
        (domain("a/b/c"), vec![], vec!["a/a.md", "a/b/b.md"]),
        (domain("a/b/c"), vec![top], vec!["a/b/b.md"]),
        (domain("a/b/c"), vec![sub], vec!["a/a.md"]),
        (domain("a/b/c"), vec![top, other], vec!["a/b/b.md"]),
        (domain("a/b/c"), vec![top, sub], vec![]),
        (feature("a", "x"), vec![], vec!["a/a.md"]),
        (feature("a/b", "x"), vec![], vec!["a/a.md", "a/b/b.md"]),
        (feature("a/b", "x"), vec![top, sub], vec![]),
    ] {
        let files = [("project.md", PROJECT), ("index.md", INDEX), ("log.md", "")];
        let held = contents(&[files.as_slice(), &held].concat());
        let reasons = refused("docs", held, &place);
        assert_eq!(reasons.is_empty(), missing.is_empty(), "{reasons:?}");
        let reasons = reasons.join("\n");
        for document in ["a/a.md", "a/b/b.md", "a/b/c/c.md", "a/x.md", "a/b/x.md"] {
            assert_eq!(
                reasons.contains(&format!("docs/{document}")),
                missing.contains(&document),
                "{place:?}: {document}: {reasons}"
            );
        }
    }
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
#[test]
fn no_document_no_entry_and_no_item_gives_a_finding() {
    let mut contents = Contents::default();
    let mut ids = (0..=u8::MAX).map(|byte| id([byte; 16]));
    let outside_a_feature = &KINDS[..2];
    for (place, kinds) in [
        (Place::project(), outside_a_feature),
        (domain("billing"), outside_a_feature),
        (domain("billing/invoices"), outside_a_feature),
        (feature("billing", "refund"), &KINDS[..]),
        (feature("billing/invoices", "late payment"), &KINDS[..]),
    ] {
        create(&mut contents, &place);
        assert_eq!(findings(&contents), [], "{place:?}");
        for kind in [kinds, kinds].concat() {
            let id = ids.next().expect("a new ID");
            let change = item(&contents, &place.path, kind, &id)
                .expect("a format document")
                .expect("no block left open");
            apply(&mut contents, [change]);
            assert_eq!(findings(&contents), [], "{place:?}: {kind:?}");
        }
    }
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
#[test]
fn a_document_leaves_its_title_its_description_and_its_purpose_to_fill_and_nothing_else() {
    for place in [
        Place::project(),
        domain("billing"),
        feature("billing", "refund"),
    ] {
        let mut contents = Contents::default();
        create(&mut contents, &place);
        let text = text(&contents, &place.path);
        let value = |key: &str| {
            let value = text.lines().find_map(|line| line.strip_prefix(key));
            value.map(|value| value.trim_matches('"'))
        };
        let (_, purpose) = text.split_once("# Purpose\n\n").expect("a purpose");
        for left in [
            value("title: "),
            value("description: "),
            purpose.lines().next(),
        ] {
            assert!(left.is_some_and(placeholder::is), "{text}");
        }
        assert_eq!(text.matches("{{").count(), 3, "{text}");
    }
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(89d22e48-e132-4232-8018-5606362d4ee2)
#[test]
fn the_project_document_holds_the_declaration_of_bcp_14() {
    let mut contents = Contents::default();
    create(&mut contents, &Place::project());
    let text = text(&contents, "project.md");
    assert!(text.contains("BCP 14"), "{text}");
    assert_eq!(findings(&contents), [], "{text}");
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
#[test]
fn an_index_leaves_the_heading_of_a_started_group_and_each_entry_to_fill() {
    let mut contents = Contents::default();
    create(&mut contents, &Place::project());
    create(&mut contents, &domain("billing"));
    let index = text(&contents, "index.md");
    let heading = index.lines().find_map(|line| line.strip_prefix("# "));
    assert!(heading.is_some_and(placeholder::is), "{index}");
    let entries: Vec<&str> = index
        .lines()
        .filter_map(|line| line.strip_prefix("* ["))
        .collect();
    assert_eq!(entries.len(), 2, "{index}");
    for path in ["project.md", "billing/billing.md"] {
        let (title, description) = entries
            .iter()
            .find_map(|entry| entry.split_once(&format!("]({path}) - ")))
            .unwrap_or_else(|| panic!("an entry of {path}: {index}"));
        assert!(placeholder::is(title), "{index}");
        assert!(placeholder::is(description), "{index}");
    }
}

// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn the_entries_of_a_document_of_any_name_link_it_and_give_no_finding() {
    for name in [
        "late payment",
        "환불",
        "a`b",
        "a\n# b",
        "(a",
        "#a?b%20",
        "{{a}}",
        "*a* [b](c)",
        "a\"b\\",
    ] {
        let mut contents = Contents::default();
        create(&mut contents, &Place::project());
        let place = domain(name);
        create(&mut contents, &place);
        assert_eq!(findings(&contents), [], "{name}");
        let index = text(&contents, "index.md");
        assert!(links(&index).contains(&Some(place.path)), "{index}");
    }
}

const LEFT_OPEN: [&str; 5] = [
    "```\nx\n",
    "~~~",
    "<!--\n",
    "<pre>\n\n",
    "# Requirements\n\n```\n",
];

// @ed(138ea4c0-8b7a-42d3-839b-b6e7f6437481)
#[test]
fn a_file_that_ends_in_an_open_block_takes_no_item_and_no_entry() {
    for open in LEFT_OPEN {
        let contents = contents(&[("a/b.md", &format!("{FEATURE}{open}"))]);
        let taken = item(&contents, "a/b.md", ItemKind::Requirement, ID).expect("a document");
        assert_eq!(
            taken.expect_err(open),
            Unusable::LeftOpen("a/b.md".to_owned())
        );
        for file in ["index.md", "log.md"] {
            let contents = self::contents(&[(file, open)]);
            let taken = document(&contents, &feature("a", "b"), DATE);
            assert_eq!(taken.expect_err(open), Unusable::LeftOpen(file.to_owned()));
        }
    }
}

fn adds(text: &str, kind: ItemKind) -> Contents {
    let mut contents = contents(&[
        ("project.md", PROJECT),
        ("index.md", INDEX),
        ("log.md", ""),
        ("billing/billing.md", DOMAIN),
        ("billing/refund.md", text),
    ]);
    let items = |contents: &Contents| -> Vec<(&'static str, Option<String>)> {
        let (read, _) = crate::read(contents);
        let mut items: Vec<_> = read
            .documents
            .iter()
            .flat_map(|document| &document.items)
            .map(|item| (item.kind.name(), item.id.clone()))
            .collect();
        items.sort();
        items
    };
    let before = items(&contents);
    let change = item(&contents, "billing/refund.md", kind, ID)
        .expect("a Feature document")
        .expect("no block left open");
    assert!(keeps(text, &change.after), "{}", change.after);
    let section = match kind {
        ItemKind::Rule => "# Rules",
        ItemKind::Decision => "# Decisions",
        ItemKind::Requirement => "# Requirements",
    };
    let sections = change.after.lines().filter(|line| *line == section);
    assert_eq!(sections.count(), 1, "{}", change.after);
    apply(&mut contents, [change]);
    let mut expected = [before, vec![(kind.name(), Some(ID.to_owned()))]].concat();
    expected.sort();
    assert_eq!(items(&contents), expected, "{text}");
    contents
}

// @ed(4b246c77-98ae-45e8-831f-9011bd2a6057)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
#[test]
fn an_item_leaves_its_title_and_each_field_its_kind_requires_to_fill_and_nothing_else() {
    for (kind, required) in [
        (ItemKind::Rule, &["Statement", "Source"][..]),
        (
            ItemKind::Decision,
            &["Statement", "Rationale", "Alternatives"],
        ),
        (ItemKind::Requirement, &["Statement", "Rationale"]),
    ] {
        let contents = adds(FEATURE, kind);
        let (read, _) = crate::read(&contents);
        let item = read
            .documents
            .iter()
            .flat_map(|document| &document.items)
            .next()
            .expect("the new item");
        assert!(placeholder::is(&item.title), "{item:?}");
        let (left, filled): (Vec<_>, Vec<_>) = item
            .fields
            .iter()
            .partition(|field| placeholder::is(&field.text));
        let names = |fields: &[&Field]| -> Vec<String> {
            fields.iter().map(|field| field.name.clone()).collect()
        };
        assert_eq!(names(&filled), ["ID"]);
        assert_eq!(names(&left), required);
    }
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn an_item_goes_into_the_section_of_its_kind_or_into_a_new_one_in_its_place() {
    for body in bodies() {
        for kind in KINDS {
            let contents = adds(&format!("{FEATURE}{body}"), kind);
            assert_eq!(findings(&contents), [], "{body}: {kind:?}");
        }
    }
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn an_item_stands_apart_from_the_text_around_it() {
    for body in [
        "",
        "# Purpose",
        "# Purpose\n\n<br>",
        "# Purpose\n\n<br>\n",
        "# Decisions\n\n<br>\n",
        "# Decisions\n[link]: https://e.com/link\n",
        "# Purpose\n[link]: https://e.com/link\n# Requirements\n",
        "# Notes\n\nText.\n\n# Decisions\n\nText.\n\n# Notes\n\nText.\n",
        "# Purpose\r\n\r\nText.\r\n\r\n# Requirements\r\n",
    ] {
        for kind in KINDS {
            adds(&format!("{FEATURE}{body}"), kind);
        }
    }
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
#[test]
fn an_item_goes_into_the_section_there_is_wherever_it_stands() {
    let body = "# Requirements\n\n<br>\n\n# Decisions\n\n<br>\n\n# Rules\n\n<br>\n";
    for kind in KINDS {
        adds(&format!("{FEATURE}{body}"), kind);
    }
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
#[test]
fn the_footnotes_that_end_a_document_as_in_its_template_stay_at_its_end() {
    let notes = "\n[^law]: The law https://e.com/law\n[^norm]: The norm https://e.com/norm\n";
    for body in bodies() {
        for kind in KINDS {
            let contents = adds(&format!("{FEATURE}{body}{notes}"), kind);
            let after = text(&contents, "billing/refund.md");
            assert!(after.ends_with(notes), "{after}");
        }
    }
}

// @ed(6885623e-6dbb-4f3a-a6d2-bcecbbde207d)
#[test]
fn an_id_is_a_lowercase_uuid_of_version_4_from_the_random_bytes() {
    let bytes = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f,
    ];
    for (random, expected) in [
        ([0x00; 16], "00000000-0000-4000-8000-000000000000"),
        ([0xff; 16], "ffffffff-ffff-4fff-bfff-ffffffffffff"),
        (bytes, "00010203-0405-4607-8809-0a0b0c0d0e0f"),
    ] {
        assert_eq!(id(random), expected);
    }
}

// @ed(12607c97-7a91-44ad-a53f-fa45ecf35511)
#[test]
fn only_a_project_domain_or_feature_document_of_the_bundle_takes_an_item() {
    let contents = contents(&[
        ("index.md", INDEX),
        ("log.md", ""),
        ("note.md", "---\ntype: Note\n---\n"),
        ("plain.md", "# Purpose\n"),
    ]);
    for path in ["index.md", "log.md", "note.md", "plain.md", "missing.md"] {
        for kind in KINDS {
            assert_eq!(item(&contents, path, kind, ID), None, "{path}");
        }
    }
}

fn links(index: &str) -> Vec<Option<String>> {
    let mut links: Vec<Option<String>> = Page::read(index)
        .body
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::List { items, .. } => Some(items),
            Block::Heading { .. } | Block::Definition { .. } | Block::Other { .. } => None,
        })
        .flatten()
        .map(|item| {
            let link = item.leading_link()?.clone();
            okf::Link::resolved(link, "index.md").target
        })
        .collect();
    links.sort();
    links
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn the_index_gets_one_entry_that_links_the_document() {
    for index in [
        "",
        "\n",
        "# Group\n",
        "# Group\n\n* [Project](project.md)\n",
        "# Group\n\n* [Project](project.md)",
        "# Group\n\n* [Project][project]\n\n[project]: project.md\n",
        "# One\n\n* [Project](project.md)\n\n# Two\n\n- [A](a.md)\n\n\n",
        "---\nokf_version: \"0.2\"\n---\n",
        "# Group\n\n<br>\n",
        "# Group\r\n\r\n* [Project](project.md)\r\n",
    ] {
        let after = indexed(&Page::read(index), "billing/late payment.md").expect(index);
        assert!(keeps(index, &after), "{after}");
        let mut expected = [
            links(index),
            vec![Some("billing/late payment.md".to_owned())],
        ]
        .concat();
        expected.sort();
        assert_eq!(links(&after), expected, "{after}");
    }
}

fn entries(log: &str) -> Vec<(String, String)> {
    let mut date = String::new();
    let mut entries = Vec::new();
    for block in &Page::read(log).body.blocks {
        match block {
            Block::Heading { text, .. } => date.clone_from(text),
            Block::List { items, .. } => entries.extend(
                items
                    .iter()
                    .map(|item| (date.clone(), item.source.trim_end().to_owned())),
            ),
            Block::Definition { .. } | Block::Other { .. } => {}
        }
    }
    entries
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
// @ed(60cb74c7-d51c-4112-ad69-b8eb3ce24a13)
#[test]
fn the_log_gets_one_entry_for_the_creation_under_its_date() {
    for log in [
        "",
        "\n",
        "# Log\n",
        "# 1. Log\n",
        "# Log\n\n## 2026-12-22\n",
        "# Log\n\n## 2026-12-22\n* **Update**: x\n",
        "# Log\n\n## 2026-12-22\n* **Update**: x",
        "# Log\n\n## 2026-12-22\n* **Update**: x\n\n## 2026-12-21\n* **Update**: y\n",
        "# Log\n\n## 2026-12-21\n* **Update**: y\n",
        "# Log\n\n## 2026-12-23\n* **Update**: w\n",
        "# Log\n\n## 2026-12-23\n* **Update**: w\n\n## 2026-12-21\n* **Update**: y\n",
        "## 2026-12-21\n* **Update**: y\n",
        "# 2026-12-23\n* **Update**: w\n\n# 2026-12-21\n* **Update**: y\n",
        "# Log\r\n\r\n## 2026-12-21\r\n* **Update**: y\r\n",
        "---\nkey: value\n---\n",
    ] {
        let after = logged(&Page::read(log), DATE, "billing/refund.md").expect(log);
        assert!(keeps(log, &after), "{after}");
        assert_eq!(okf::read("", &contents(&[("log.md", &after)]).files).1, []);
        let mut added = entries(&after);
        for entry in entries(log) {
            let known = added.iter().position(|added| *added == entry);
            added.remove(known.expect("an entry of the log before"));
        }
        let [(date, entry)] = added.as_slice() else {
            panic!("one new entry: {added:?}")
        };
        assert_eq!(date, DATE, "{after}");
        assert!(entry.contains("billing/refund.md"), "{after}");
    }
}

// @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
#[test]
fn an_entry_beside_others_is_all_that_is_added() {
    let index = "# Group\n\n* [Project](project.md)\n";
    let log = "# Log\n\n## 2026-12-22\n* **Update**: x\n";
    for (before, after) in [
        (index, indexed(&Page::read(index), "billing/refund.md")),
        (log, logged(&Page::read(log), DATE, "billing/refund.md")),
    ] {
        let after = after.expect(before);
        assert!(keeps(before, &after), "{after}");
        assert_eq!(after.lines().count(), before.lines().count() + 1, "{after}");
        assert!(after.contains("billing/refund.md"), "{after}");
    }
}

proptest! {
    // @ed(bc52e2cb-fb8b-40c9-b012-8b025f3b6897)
    #[test]
    fn each_byte_of_a_changed_file_is_kept(
        lines in prop::collection::vec(
            "(---|# Decisions|# Requirements|## 2026-12-2[1-3]|[*] x|\\[\\^a\\]: x|\\[a\\]: x|<br>|```| *|가)(\n|\r|\r\n)?",
            0..12,
        ),
    ) {
        let text = lines.concat();
        for after in [
            indexed(&Page::read(&text), "a/b.md"),
            logged(&Page::read(&text), DATE, "a/b.md"),
        ] {
            prop_assert!(after.is_none_or(|after| keeps(&text, &after)));
        }
        let text = format!("{FEATURE}{text}");
        for kind in KINDS {
            let change = item(&contents(&[("a/b.md", &text)]), "a/b.md", kind, ID);
            let change = change.expect("a Feature document");
            prop_assert!(change.map_or(true, |change| keeps(&text, &change.after)));
        }
    }
}
