use std::fs;

use super::super::store::file_present;
use super::{read_file, while_present};

// @ed(bf185aa7-23ee-4ff3-9144-453d50c2e51b)
#[test]
fn a_record_that_another_review_removes_before_it_is_read_counts_as_none() {
    let root = tempfile::tempdir().expect("a temporary directory");
    let record = root.path().join("a.rs.json");
    fs::write(&record, "{}").expect("the record");
    let read = while_present(
        || file_present(&record),
        || {
            fs::remove_file(&record).expect("removed");
            read_file(&record, "a.rs.json".to_owned())
        },
    );
    assert_eq!(read, Ok(None));
}
