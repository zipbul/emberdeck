use super::{code_record_place, code_record_subject, is_stored, record_place, record_subject};

// @ed(5a487873-ddb2-48d5-a80d-529d8a845cf5)
// @ed(74ad1f2b-5f87-4c75-8ded-06f40168bd4a)
#[test]
fn a_record_is_found_by_its_place() {
    assert_eq!(
        code_record_subject(".emberdeck/code/src/a.rs.json"),
        Some("src/a.rs")
    );
    assert_eq!(code_record_subject(".emberdeck/code/.json"), None);
    assert_eq!(code_record_subject(".emberdeck/code/src/a.rs"), None);
    assert_eq!(code_record_subject(".emberdeck/record/a.md.json"), None);
    assert_eq!(
        record_subject(".emberdeck/record/d/a.md.json"),
        Some("d/a.md")
    );
    assert_eq!(record_subject(".emberdeck/code/a.md.json"), None);
    for subject in ["src/a.rs", "d/a.md"] {
        assert_eq!(
            code_record_subject(&code_record_place(subject)),
            Some(subject)
        );
        assert_eq!(record_subject(&record_place(subject)), Some(subject));
    }
}

// @ed(69b0a9d7-d12e-4f53-8d68-6530f5a12945)
#[test]
fn the_storage_is_the_whole_emberdeck_directory() {
    assert!(is_stored(".emberdeck/notes/a.md"));
    assert!(is_stored(".emberdeck/record/a.md.json"));
    assert!(!is_stored(".emberdeck"));
    assert!(!is_stored(".emberdecks/a.md"));
    assert!(!is_stored("a/.emberdeck/a.md"));
}
