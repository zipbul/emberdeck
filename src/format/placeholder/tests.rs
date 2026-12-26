use super::{is, lines};

fn document(body: &str) -> String {
    format!("---\ntype: Feature\nname: A\n---\n{body}")
}

// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
#[test]
fn each_line_with_a_placeholder_is_given_once() {
    let text =
        "---\ntype: Feature\nname: \"{{ name }}\"\n---\n\n{{ a }} and {{ b }}\nplain\n- {{ c }}\n";
    assert_eq!(lines(text), [3, 6, 8]);
}

// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
#[test]
fn a_placeholder_shown_as_code_is_not_given() {
    let text = document("`{{ a }}`\n\n```\n{{ b }}\n```\n\n    {{ c }}\n\n{{ d }}\n");
    assert_eq!(lines(&text), [13]);
}

// @ed(b75ef260-4238-484f-80bb-2ded010b237e)
#[test]
fn braces_that_do_not_open_and_close_on_a_line_are_no_placeholder() {
    let text = document("{{ a\nb }}\n}} c {{\n{ d }\n");
    assert_eq!(lines(&text), [0; 0]);
}

// @ed(5ce13737-01a8-4685-8c45-07c8dd8b1dcc)
#[test]
fn only_one_whole_placeholder_is_a_placeholder() {
    assert!(is("{{ the reason }}"));
    for text in [
        "{{ a }} b",
        "a {{ b }}",
        "{{ a }} {{ b }}",
        "{{ a\nb }}",
        "{{ a",
        "a }}",
    ] {
        assert!(!is(text), "{text}");
    }
}
