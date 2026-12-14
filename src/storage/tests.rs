use super::{code_record_place, code_record_subject, is_stored, record_place, record_subject};

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
#[test]
fn a_code_record_is_found_by_its_place() {
    for (place, subject) in [
        (".emberdeck/code/src/a.rs.json", Some("src/a.rs")),
        (".emberdeck/code/.json", None),
        (".emberdeck/code/src/a.rs", None),
        (".emberdeck/record/a.md.json", None),
    ] {
        assert_eq!(code_record_subject(place), subject, "{place}");
    }
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_document_record_is_found_by_its_place() {
    for (place, subject) in [
        (".emberdeck/record/d/a.md.json", Some("d/a.md")),
        (".emberdeck/code/a.md.json", None),
    ] {
        assert_eq!(record_subject(place), subject, "{place}");
    }
}

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
#[test]
fn a_code_record_is_placed_at_its_files_path_under_the_code_directory() {
    assert_eq!(
        code_record_place("src/a.rs"),
        ".emberdeck/code/src/a.rs.json"
    );
}

// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_document_record_is_placed_at_its_documents_path_under_the_record_directory() {
    assert_eq!(record_place("d/a.md"), ".emberdeck/record/d/a.md.json");
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn the_storage_is_the_whole_emberdeck_directory() {
    for (path, stored) in [
        (".emberdeck/notes/a.md", true),
        (".emberdeck/record/a.md.json", true),
        (".emberdeck", false),
        (".emberdecks/a.md", false),
        ("a/.emberdeck/a.md", false),
    ] {
        assert_eq!(is_stored(path), stored, "{path}");
    }
}
