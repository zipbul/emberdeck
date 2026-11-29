use std::sync::LazyLock;

use proptest::prelude::*;

use super::utc;
use crate::finding::Check;
use crate::okf::read;
use crate::{Code, File, Request};

fn found(path: &str, text: &str) -> Vec<(usize, Check)> {
    read(&[File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    }])
    .1
    .into_iter()
    .map(|finding| (finding.line, finding.check))
    .collect()
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text).expect("a JSON string")
}

fn generated_at(at: &str) -> Vec<(usize, Check)> {
    found(
        "a.md",
        &format!(
            "---\ntype: A\ngenerated:\n  by: a/1\n  at: {}\n---\n",
            quoted(at)
        ),
    )
}

fn rejected() -> Vec<(usize, Check)> {
    vec![(5, Check::OkfTrust)]
}

const DOCUMENT: &str = "---\ntype: Note\nstatus: draft\n---\nText.\n";

fn bundle(document: &str) -> Vec<File> {
    [
        (
            "index.md",
            "---\nokf_version: \"0.2\"\n---\n# Bundle\n\n* [Project](project.md)\n",
        ),
        ("log.md", "# Log\n"),
        (
            "project.md",
            "---\ntype: Project\nstatus: draft\n---\n# Purpose\n\nThe product.\n",
        ),
        ("a.md", document),
    ]
    .map(|(path, text)| File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
    })
    .into()
}

static TOKEN: LazyLock<String> = LazyLock::new(|| {
    crate::status(&bundle(DOCUMENT), &Code::default())
        .documents
        .into_iter()
        .find(|line| line.state.path == "a.md")
        .and_then(|line| line.state.token)
        .expect("a token")
});

fn same(record: &str, verified: &str) -> bool {
    let confirmation = crate::confirm(
        &bundle(DOCUMENT),
        &Request {
            path: "a.md",
            given: &TOKEN,
            by: "a/1",
            at: record,
        },
    )
    .expect("a confirmation");
    let event = format!("verified:\n  by: a/1\n  at: {verified}\n");
    let mut files = bundle(&DOCUMENT.replace("status: draft\n", &event));
    files.push(File {
        path: confirmation.path,
        bytes: serde_json::to_vec(&confirmation.record).expect("a record"),
    });
    !crate::check(&files, Ok(&Code::default()))
        .iter()
        .any(|finding| finding.check == Check::TrustVerified)
}

fn log_heading(heading: &str) -> Vec<(usize, Check)> {
    found("log.md", &format!("## 9999-12-31\n\n* x\n\n## {heading}\n"))
}

fn is_leap_year(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn month_lengths(year: u64) -> [u64; 12] {
    let february = if is_leap_year(year) { 29 } else { 28 };
    [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
}

fn calendar(seconds: u64) -> String {
    let mut days = seconds.checked_div(86_400).expect("a day");
    let of_day = seconds.checked_rem(86_400).expect("a day");
    let mut year = 1970;
    loop {
        let length = if is_leap_year(year) { 366 } else { 365 };
        let Some(rest) = days.checked_sub(length) else {
            break;
        };
        days = rest;
        year = year.checked_add(1).expect("in range");
    }
    let mut month = 1u64;
    for length in month_lengths(year) {
        let Some(rest) = days.checked_sub(length) else {
            break;
        };
        days = rest;
        month = month.checked_add(1).expect("in range");
    }
    let day = days.checked_add(1).expect("in range");
    let hour = of_day.checked_div(3_600).expect("in range");
    let minute = of_day
        .checked_rem(3_600)
        .and_then(|rest| rest.checked_div(60))
        .expect("in range");
    let second = of_day.checked_rem(60).expect("in range");
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn every_spelling_of_one_instant_is_that_instant() {
    for text in [
        "2026-06-30T14:00:00Z",
        "20260630T140000Z",
        "2026-181T14:00:00Z",
        "2026181T140000Z",
        "2026-W27-2T14:00:00Z",
        "2026W272T140000Z",
        "2026-06-30T14:00Z",
        "20260630T1400Z",
        "2026-06-30T14Z",
        "20260630T14Z",
        "2026-06-30T14:00:00.000Z",
        "2026-06-30T14:00:00,0Z",
        "2026-06-30T16:00:00+02:00",
        "2026-06-30T16:00:00+02",
        "20260630T160000+0200",
        "20260630T160000+02",
        "2026-06-30T09:30:00-04:30",
        "2026-07-01T01:00:00+11:00",
    ] {
        assert_eq!(generated_at(text), [], "{text}");
        assert!(same(text, "2026-06-30T14:00:00Z"), "{text}");
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_negative_offset_can_cross_midnight() {
    assert!(same("2026-06-30T22:00:00-05:00", "2026-07-01T03:00:00Z"));
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn week_dates_follow_iso_8601_weeks() {
    for (week, day) in [
        ("2026-W53-7T00Z", "2027-01-03T00:00:00Z"),
        ("2026-W01-1T00Z", "2025-12-29T00:00:00Z"),
        ("2025-W01-1T00Z", "2024-12-30T00:00:00Z"),
        ("2020-W53-1T00Z", "2020-12-28T00:00:00Z"),
        ("2015-W53-4T00Z", "2015-12-31T00:00:00Z"),
    ] {
        assert!(same(week, day), "{week}");
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn ordinal_dates_count_days_of_the_year() {
    for (ordinal, day) in [
        ("2026-001T00Z", "2026-01-01T00:00:00Z"),
        ("2024-060T00Z", "2024-02-29T00:00:00Z"),
        ("2024-366T00Z", "2024-12-31T00:00:00Z"),
        ("2026365T00Z", "2026-12-31T00:00:00Z"),
    ] {
        assert!(same(ordinal, day), "{ordinal}");
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn every_digit_of_a_fraction_of_the_second_counts() {
    for (written, plain) in [
        (
            "2026-06-30T14:00:00.500000000000Z",
            "2026-06-30T14:00:00.5Z",
        ),
        ("2026-06-30T14:00:00.0Z", "2026-06-30T14:00:00Z"),
        (
            "20260630T140000.000000001Z",
            "2026-06-30T14:00:00.000000001Z",
        ),
    ] {
        assert!(same(written, plain), "{written}");
    }
    for (left, right) in [
        (
            "2026-06-30T14:00:00,123456789Z",
            "2026-06-30T14:00:00.1234567891Z",
        ),
        ("2026-06-30T14:00:00Z", "2026-06-30T14:00:00.000000001Z"),
        ("2026-06-30T14:00:00.05Z", "2026-06-30T14:00:00.5Z"),
        ("2026-06-30T14:00:00Z", "2026-06-30T14:00:01Z"),
        ("2026-06-30T14:00:00+01:00", "2026-06-30T14:00:00Z"),
    ] {
        assert!(!same(left, right), "{left} {right}");
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn a_fraction_of_the_hour_or_minute_is_that_part_of_it() {
    for (fraction, clock) in [
        ("2026-06-30T14.5Z", "2026-06-30T14:30:00Z"),
        ("2026-06-30T14,25Z", "2026-06-30T14:15:00Z"),
        ("20260630T14.5Z", "2026-06-30T14:30:00Z"),
        ("2026-06-30T14:30.5Z", "2026-06-30T14:30:30Z"),
        ("20260630T1430,5Z", "2026-06-30T14:30:30Z"),
        ("2026-06-30T14:30.01Z", "2026-06-30T14:30:00.6Z"),
        ("2026-06-30T14.1234567891Z", "2026-06-30T14:07:24.44444076Z"),
        ("2026-06-30T14.5+01:00", "2026-06-30T13:30:00Z"),
    ] {
        assert!(same(fraction, clock), "{fraction}");
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn the_end_of_a_day_is_midnight_of_the_next() {
    for text in [
        "2026-12-31T24:00:00Z",
        "2026-12-31T24:00Z",
        "2026-12-31T24Z",
        "20261231T240000Z",
        "20261231T2400Z",
        "2026-12-31T24:00:00.000Z",
        "2026-12-31T24.0Z",
        "2026-365T24:00:00Z",
        "2027-01-01T01:00:00+01:00",
        "2026-12-31T23:00:00-01:00",
    ] {
        assert!(same(text, "2027-01-01T00:00:00Z"), "{text}");
    }
    assert!(same("2026-06-30T24:00:00+01:00", "2026-06-30T23:00:00Z"));
    for invalid in [
        "2026-06-30T24:00:01Z",
        "2026-06-30T24:01Z",
        "2026-06-30T24:00:00.5Z",
        "2026-06-30T24:00.5Z",
        "2026-06-30T24.5Z",
        "2026-06-30T25Z",
    ] {
        assert_eq!(generated_at(invalid), rejected(), "{invalid}");
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn a_leap_second_is_accepted_only_at_23_59_60_utc() {
    for text in [
        "2016-12-31T23:59:60Z",
        "2017-01-01T00:59:60+01:00",
        "2016-12-31T18:59:60-05:00",
    ] {
        assert_eq!(generated_at(text), [], "{text}");
        assert!(same(text, "2016-12-31T23:59:60Z"), "{text}");
    }
    for other in [
        "2016-12-31T23:59:59Z",
        "2016-12-31T23:59:60.5Z",
        "2017-01-01T00:00:00Z",
    ] {
        assert!(!same("2016-12-31T23:59:60Z", other), "{other}");
    }
    for invalid in [
        "2026-06-30T14:00:60Z",
        "2016-12-31T23:59:60+01:00",
        "2016-12-31T23:58:60Z",
    ] {
        assert_eq!(generated_at(invalid), rejected(), "{invalid}");
    }
}

// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn other_text_is_not_a_timestamp() {
    for invalid in [
        "",
        "2026-06-30",
        "2026-06-30T14:00:00",
        "2026-06-30 14:00:00Z",
        "2026-06-30t14:00:00Z",
        "2026-06-30T14:00:00z",
        "2026-06-30T140000Z",
        "20260630T14:00:00Z",
        "2026-06-30T14:00:00+0200",
        "20260630T140000+02:00",
        "2026-06-30T14:00:00.Z",
        "2026-06-30T14.Z",
        "2026-06-30T.5Z",
        "2026-06-30T14:00:00.5.5Z",
        "2026-06-30T14:00:00.\u{0663}Z",
        "2026-06-30T14:00,5:00Z",
        "2026-06-30T1400.5Z",
        "20260630T14:00.5Z",
        "2026-06-30T14:00:00.5aZ",
        "2026-06-30T14:60:00Z",
        "2026-06-30T14:00:61Z",
        "2026-06-30T14:00:00+24:00",
        "2026-06-30T14:00:00+00:60",
        "2026-06-30T14:00:00+2",
        "2026-02-30T00Z",
        "2026-13-01T00Z",
        "2025-366T00Z",
        "2026-000T00Z",
        "2026-W00-1T00Z",
        "2026-W27-0T00Z",
        "2026-W27-8T00Z",
        "2025-W53-1T00Z",
        "2021-W53-1T00Z",
        "2026-W272T00Z",
        "2026W27-2T00Z",
        "2026-06-30T14:00:00Z ",
        "2026-06-30T14:00:00ZZ",
        "2026-06-30T1:00:00Z",
        "x026-06-30T14:00:00Z",
    ] {
        assert_eq!(generated_at(invalid), rejected(), "{invalid}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
#[test]
fn calendar_dates_are_date_headings() {
    for valid in [
        "2026-01-31",
        "2026-02-28",
        "2024-02-29",
        "2000-02-29",
        "2026-04-30",
        "2026-12-31",
    ] {
        assert_eq!(log_heading(valid), [], "{valid}");
    }
}

// @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
// @ed(7f33bd0f-a3b1-4a5a-bfdd-10cbbee86585)
// @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
#[test]
fn other_text_is_not_a_date_heading() {
    for invalid in [
        "2026-02-29",
        "1900-02-29",
        "2026-04-31",
        "2026-01-32",
        "2026-00-10",
        "2026-13-10",
        "2026-01-00",
        "2026-1-01",
        "2026/01/01",
        "20260101",
        "2026-01-01-",
        "",
    ] {
        assert_eq!(log_heading(invalid), [(5, Check::OkfLog)], "{invalid}");
        let named = read(&[File {
            path: "log.md".to_owned(),
            bytes: format!("## 9999-12-31\n\n* x\n\n## {invalid}\n").into_bytes(),
        }])
        .1
        .iter()
        .all(|finding| finding.message.contains(invalid));
        assert!(named, "{invalid}");
    }
}

fn day_in_month() -> impl Strategy<Value = (u64, usize, u64)> {
    (1970u64..2100, 1usize..=12).prop_flat_map(|(year, month)| {
        let length = month_lengths(year)[month.checked_sub(1).expect("months start at 1")];
        (Just(year), Just(month), 1u64..=length)
    })
}

proptest! {
    // @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
    #[test]
    fn calendar_datetimes_are_timestamps(
        (year, month, day) in day_in_month(),
        hour in 0u64..24,
        minute in 0u64..60,
        second in 0u64..60,
    ) {
        let text = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z");
        prop_assert_eq!(generated_at(&text), []);
    }

    // @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
    #[test]
    fn extended_and_basic_spellings_are_the_same_instant(
        (year, month, day) in day_in_month(),
        hour in 0u64..24,
        minute in 0u64..60,
        second in 0u64..60,
    ) {
        let extended = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}+01:30");
        let basic = format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}+0130");
        prop_assert!(same(&extended, &basic));
    }

    // @ed(ca20ed71-736b-4bc9-9403-4097c42b9ee5)
    // @ed(36dd9329-6e34-42ad-bfec-a70dacb2eded)
    #[test]
    fn a_date_heading_is_a_calendar_date(year in 0u64..9999, month in 0usize..14, day in 0u64..33) {
        let valid = month
            .checked_sub(1)
            .and_then(|index| month_lengths(year).get(index).copied())
            .is_some_and(|length| (1..=length).contains(&day));
        let expected = if valid { Vec::new() } else { vec![(5, Check::OkfLog)] };
        prop_assert_eq!(log_heading(&format!("{year:04}-{month:02}-{day:02}")), expected);
    }

    // @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
    #[test]
    fn a_fraction_of_the_hour_or_minute_is_whole_minutes_or_seconds(
        hour in 0u32..24,
        minute in 0u32..60,
        twentieths in 0u32..20,
    ) {
        let hundredths = twentieths.checked_mul(5).expect("small");
        let whole = twentieths.checked_mul(3).expect("small");
        let hours = format!("2026-06-30T{hour:02}.{hundredths:02}Z");
        let minutes = format!("2026-06-30T{hour:02}:{whole:02}Z");
        prop_assert!(same(&hours, &minutes));
        let minutes = format!("2026-06-30T{hour:02}:{minute:02}.{hundredths:02}Z");
        let seconds = format!("2026-06-30T{hour:02}:{minute:02}:{whole:02}Z");
        prop_assert!(same(&minutes, &seconds));
    }

    // @ed(f175cf47-c49b-4c63-80a9-e4d577f0ce7a)
    #[test]
    fn reading_any_timestamp_or_date_heading_never_panics(text in any::<String>()) {
        let _ = generated_at(&text);
        let _ = log_heading(&text);
    }
}

// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
#[test]
fn offsets_reach_23_59_in_both_directions() {
    assert!(same("2026-06-30T23:59:00+23:59", "2026-06-30T00:00:00Z"));
    assert!(same("2026-06-30T00:00:00-23:00", "2026-06-30T23:00:00Z"));
    assert!(same("20260630T0000-0059", "2026-06-30T00:59:00Z"));
}

// @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
// @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
// @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
#[test]
fn utc_writes_the_time_since_the_epoch_in_utc() {
    for (seconds, time) in [
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (951_868_799, "2000-02-29T23:59:59Z"),
        (1_767_225_599, "2025-12-31T23:59:59Z"),
        (1_772_323_200, "2026-03-01T00:00:00Z"),
        (4_107_542_400, "2100-03-01T00:00:00Z"),
        (5_097_600, "1970-03-01T00:00:00Z"),
        (5_011_200, "1970-02-28T00:00:00Z"),
    ] {
        let written = utc(seconds).expect("in range");
        assert_eq!(generated_at(&written), [], "{seconds}");
        assert!(same(&written, time), "{seconds}");
        assert!(
            written.ends_with('Z') || written.ends_with("+00:00"),
            "{written}"
        );
    }
}

proptest! {
    // @ed(7f401cac-4f15-4f26-b92e-f38fc9cebbac)
    // @ed(cf4dcd10-4f34-4643-ae06-d306617cb46f)
    // @ed(17fa588b-a1f4-4791-b656-ec2874da11ef)
    #[test]
    fn utc_reads_back_as_the_same_instant(seconds in 0u64..253_402_300_799) {
        let written = utc(seconds).expect("in range");
        prop_assert_eq!(generated_at(&written), []);
        prop_assert!(same(&written, &calendar(seconds)));
        prop_assert!(written.ends_with('Z') || written.ends_with("+00:00"));
    }
}
