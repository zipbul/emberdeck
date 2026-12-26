use proptest::prelude::*;

use super::is_usable;

const CHARACTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789._-/";

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[test]
fn a_path_of_the_rules_characters_is_usable() {
    for path in ["docs", "/srv/docs", "../docs", "a-b/c_d.e", ".", "Docs9/"] {
        assert!(is_usable(path), "{path}");
    }
}

// @ed(37dd683f-6678-4487-9fbf-9da65207809b)
#[test]
fn an_empty_path_and_one_that_begins_with_a_hyphen_break_the_rule() {
    for path in ["", "-", "-docs", "-/docs"] {
        assert!(!is_usable(path), "{path}");
    }
}

proptest! {
    // @ed(37dd683f-6678-4487-9fbf-9da65207809b)
    #[test]
    fn every_character_outside_the_rule_breaks_it(character in any::<char>()) {
        prop_assert_eq!(
            is_usable(&format!("a{character}b")),
            CHARACTERS.contains(character)
        );
    }
}
