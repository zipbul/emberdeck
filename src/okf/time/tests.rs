use proptest::prelude::*;

use super::{Instant, is_date, is_date_shaped};

fn is_leap_year(year: i64) -> bool {
    year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
}

fn month_lengths(year: i64) -> [i64; 12] {
    let february = if is_leap_year(year) { 29 } else { 28 };
    [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
}

fn days_since_1970(year: i64, month: usize, day: i64) -> i64 {
    let years: i64 = (1970..year)
        .map(|earlier| if is_leap_year(earlier) { 366 } else { 365 })
        .sum();
    let months: i64 = month_lengths(year)
        .iter()
        .take(month.checked_sub(1).expect("months start at 1"))
        .sum();
    [years, months, day, -1].iter().sum()
}

fn utc(date: (i64, usize, i64), clock: (i64, i64, i64), fraction: &str) -> Instant {
    let (year, month, day) = date;
    let (hour, minute, second) = clock;
    let seconds: i64 = [
        days_since_1970(year, month, day)
            .checked_mul(86_400)
            .expect("in range"),
        hour.checked_mul(3_600).expect("in range"),
        minute.checked_mul(60).expect("in range"),
        second,
    ]
    .iter()
    .sum();
    Instant {
        seconds,
        leap: false,
        fraction: fraction.into(),
    }
}

fn midnight(year: i64, month: usize, day: i64) -> Instant {
    utc((year, month, day), (0, 0, 0), "")
}

#[test]
fn the_oracle_agrees_with_a_known_epoch_second() {
    assert_eq!(utc((2026, 6, 30), (14, 0, 0), "").seconds, 1_782_828_000);
}

#[test]
fn every_spelling_of_one_instant_parses_to_it() {
    let expected = Some(utc((2026, 6, 30), (14, 0, 0), ""));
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
        assert_eq!(Instant::parse(text), expected, "{text}");
    }
}

#[test]
fn a_negative_offset_can_cross_midnight() {
    assert_eq!(
        Instant::parse("2026-06-30T22:00:00-05:00"),
        Some(utc((2026, 7, 1), (3, 0, 0), ""))
    );
}

#[test]
fn week_dates_follow_iso_8601_weeks() {
    for (text, expected) in [
        ("2026-W53-7T00Z", midnight(2027, 1, 3)),
        ("2026-W01-1T00Z", midnight(2025, 12, 29)),
        ("2025-W01-1T00Z", midnight(2024, 12, 30)),
        ("2020-W53-1T00Z", midnight(2020, 12, 28)),
        ("2015-W53-4T00Z", midnight(2015, 12, 31)),
    ] {
        assert_eq!(Instant::parse(text), Some(expected), "{text}");
    }
}

#[test]
fn ordinal_dates_count_days_of_the_year() {
    for (text, expected) in [
        ("2026-001T00Z", midnight(2026, 1, 1)),
        ("2024-060T00Z", midnight(2024, 2, 29)),
        ("2024-366T00Z", midnight(2024, 12, 31)),
        ("2026365T00Z", midnight(2026, 12, 31)),
    ] {
        assert_eq!(Instant::parse(text), Some(expected), "{text}");
    }
}

#[test]
fn a_fraction_keeps_every_digit_of_the_second() {
    for (text, fraction) in [
        ("2026-06-30T14:00:00.5Z", "5"),
        ("2026-06-30T14:00:00,123456789Z", "123456789"),
        ("2026-06-30T14:00:00.1234567891Z", "1234567891"),
        ("20260630T140000.000000001Z", "000000001"),
        ("2026-06-30T14:00:00.500000000000Z", "5"),
        ("2026-06-30T14:00:00.0Z", ""),
    ] {
        assert_eq!(
            Instant::parse(text),
            Some(utc((2026, 6, 30), (14, 0, 0), fraction)),
            "{text}"
        );
    }
}

#[test]
fn a_fraction_of_the_hour_or_minute_is_that_part_of_it() {
    for (text, clock, fraction) in [
        ("2026-06-30T14.5Z", (14, 30, 0), ""),
        ("2026-06-30T14,25Z", (14, 15, 0), ""),
        ("20260630T14.5Z", (14, 30, 0), ""),
        ("2026-06-30T14:30.5Z", (14, 30, 30), ""),
        ("20260630T1430,5Z", (14, 30, 30), ""),
        ("2026-06-30T14:30.01Z", (14, 30, 0), "6"),
        ("2026-06-30T14.1234567891Z", (14, 7, 24), "44444076"),
        ("2026-06-30T14.5+01:00", (13, 30, 0), ""),
    ] {
        assert_eq!(
            Instant::parse(text),
            Some(utc((2026, 6, 30), clock, fraction)),
            "{text}"
        );
    }
}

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
        assert_eq!(Instant::parse(text), Some(midnight(2027, 1, 1)), "{text}");
    }
    assert_eq!(
        Instant::parse("2026-06-30T24:00:00+01:00"),
        Some(utc((2026, 6, 30), (23, 0, 0), ""))
    );
    for invalid in [
        "2026-06-30T24:00:01Z",
        "2026-06-30T24:01Z",
        "2026-06-30T24:00:00.5Z",
        "2026-06-30T24:00.5Z",
        "2026-06-30T24.5Z",
        "2026-06-30T25Z",
    ] {
        assert_eq!(Instant::parse(invalid), None, "{invalid}");
    }
}

#[test]
fn instants_order_across_offsets_and_fractions() {
    let parse = |text| Instant::parse(text).expect("an instant");
    assert!(parse("2026-06-30T14:00:00+01:00") < parse("2026-06-30T14:00:00Z"));
    assert!(parse("2026-06-30T14:00:00-01:00") > parse("2026-06-30T14:00:00Z"));
    assert!(parse("2026-06-30T14:00:00.1Z") < parse("2026-06-30T14:00:00.2Z"));
    assert!(parse("2026-06-30T14:00:00.9Z") < parse("2026-06-30T14:00:01Z"));
    assert!(parse("2026-06-30T14:00:00.0000000001Z") < parse("2026-06-30T14:00:00.0000000002Z"));
    assert!(parse("2026-06-30T14:00:00.05Z") < parse("2026-06-30T14:00:00.5Z"));
    assert!(parse("2026-06-30T14:00:00.5Z") < parse("2026-06-30T14:00:00.51Z"));
    assert_eq!(
        parse("2026-06-30T15:00:00+01:00"),
        parse("2026-06-30T14:00:00Z")
    );
}

#[test]
fn a_leap_second_is_accepted_only_at_23_59_60_utc() {
    let leap = Instant {
        seconds: utc((2016, 12, 31), (23, 59, 59), "").seconds,
        leap: true,
        fraction: "".into(),
    };
    assert_eq!(Instant::parse("2016-12-31T23:59:60Z"), Some(leap.clone()));
    assert_eq!(
        Instant::parse("2017-01-01T00:59:60+01:00"),
        Some(leap.clone())
    );
    assert_eq!(Instant::parse("2016-12-31T18:59:60-05:00"), Some(leap));
    for invalid in [
        "2026-06-30T14:00:60Z",
        "2016-12-31T23:59:60+01:00",
        "2016-12-31T23:58:60Z",
    ] {
        assert_eq!(Instant::parse(invalid), None, "{invalid}");
    }
}

#[test]
fn a_leap_second_falls_between_the_last_second_and_the_next_day() {
    let parse = |text| Instant::parse(text).expect("an instant");
    let ascending = [
        "2016-12-31T23:59:59Z",
        "2016-12-31T23:59:59.999999999999Z",
        "2016-12-31T23:59:60Z",
        "2016-12-31T23:59:60.5Z",
        "2017-01-01T00:00:00Z",
    ];
    for pair in ascending.windows(2) {
        assert!(parse(pair[0]) < parse(pair[1]), "{pair:?}");
    }
}

#[test]
fn other_text_is_not_an_instant() {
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
        assert_eq!(Instant::parse(invalid), None, "{invalid}");
    }
}

#[test]
fn calendar_dates_are_dates() {
    for valid in [
        "2026-01-31",
        "2026-02-28",
        "2024-02-29",
        "2000-02-29",
        "2026-04-30",
        "2026-12-31",
    ] {
        assert!(is_date(valid), "{valid}");
    }
}

#[test]
fn other_text_is_not_a_date() {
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
        assert!(!is_date(invalid), "{invalid}");
    }
}

#[test]
fn date_shaped_text_need_not_be_a_valid_date() {
    for shaped in ["2026-02-30", "2026-13-45", "0000-00-00"] {
        assert!(is_date_shaped(shaped), "{shaped}");
    }
    for unshaped in ["2026-1-01", "20260101", "2026-01-01T", "Log", ""] {
        assert!(!is_date_shaped(unshaped), "{unshaped}");
    }
}

fn day_in_month() -> impl Strategy<Value = (i64, usize, i64)> {
    (1970i64..2100, 1usize..=12).prop_flat_map(|(year, month)| {
        let length = month_lengths(year)
            .get(month.checked_sub(1).expect("months start at 1"))
            .copied()
            .expect("twelve months");
        (Just(year), Just(month), 1i64..=length)
    })
}

fn clock_text(seconds_of_day: u32, fraction: &str) -> String {
    let hour = seconds_of_day.checked_div(3_600).expect("in range");
    let minute = seconds_of_day
        .checked_rem(3_600)
        .and_then(|rest| rest.checked_div(60))
        .expect("in range");
    let second = seconds_of_day.checked_rem(60).expect("in range");
    let fraction = if fraction.is_empty() {
        String::new()
    } else {
        format!(".{fraction}")
    };
    format!("2026-06-30T{hour:02}:{minute:02}:{second:02}{fraction}Z")
}

fn padded(fraction: &str) -> String {
    format!("{fraction:0<40}")
}

proptest! {
    #[test]
    fn calendar_dates_parse_to_the_oracle(
        (year, month, day) in day_in_month(),
        hour in 0i64..24,
        minute in 0i64..60,
        second in 0i64..60,
    ) {
        let text = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z");
        prop_assert_eq!(
            Instant::parse(&text),
            Some(utc((year, month, day), (hour, minute, second), ""))
        );
    }

    #[test]
    fn extended_and_basic_spellings_are_the_same_instant(
        (year, month, day) in day_in_month(),
        hour in 0i64..24,
        minute in 0i64..60,
        second in 0i64..60,
    ) {
        let extended = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}+01:30");
        let basic = format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}+0130");
        prop_assert!(Instant::parse(&extended).is_some());
        prop_assert_eq!(Instant::parse(&extended), Instant::parse(&basic));
    }

    #[test]
    fn is_date_matches_the_calendar(year in 0u32..10000, month in 0usize..14, day in 0u32..33) {
        let valid = month
            .checked_sub(1)
            .and_then(|index| month_lengths(i64::from(year)).get(index).copied())
            .is_some_and(|length| (1..=length).contains(&i64::from(day)));
        prop_assert_eq!(is_date(&format!("{year:04}-{month:02}-{day:02}")), valid);
    }

    #[test]
    fn instants_order_by_second_then_every_fraction_digit(
        first in (0u32..86_400, "[0-9]{0,40}"),
        second in (0u32..86_400, "[0-9]{0,40}"),
    ) {
        let expected = (first.0, padded(&first.1)).cmp(&(second.0, padded(&second.1)));
        let first = Instant::parse(&clock_text(first.0, &first.1));
        let second = Instant::parse(&clock_text(second.0, &second.1));
        prop_assert!(first.is_some() && second.is_some());
        prop_assert_eq!(first.cmp(&second), expected);
    }

    #[test]
    fn a_fraction_of_the_hour_or_minute_is_whole_minutes_or_seconds(
        hour in 0u32..24,
        minute in 0u32..60,
        twentieths in 0u32..20,
    ) {
        let hundredths = twentieths.checked_mul(5).expect("small");
        let whole = twentieths.checked_mul(3).expect("small");
        let hours = Instant::parse(&format!("2026-06-30T{hour:02}.{hundredths:02}Z"));
        prop_assert!(hours.is_some());
        prop_assert_eq!(hours, Instant::parse(&format!("2026-06-30T{hour:02}:{whole:02}Z")));
        let minutes = Instant::parse(&format!("2026-06-30T{hour:02}:{minute:02}.{hundredths:02}Z"));
        prop_assert!(minutes.is_some());
        prop_assert_eq!(
            minutes,
            Instant::parse(&format!("2026-06-30T{hour:02}:{minute:02}:{whole:02}Z"))
        );
    }

    #[test]
    fn parsing_never_panics(text in any::<String>()) {
        let _ = Instant::parse(&text);
        prop_assert!(!is_date(&text) || is_date_shaped(&text));
    }
}

#[test]
fn offsets_reach_23_59_in_both_directions() {
    assert_eq!(
        Instant::parse("2026-06-30T23:59:00+23:59"),
        Some(utc((2026, 6, 30), (0, 0, 0), ""))
    );
    assert_eq!(
        Instant::parse("2026-06-30T00:00:00-23:00"),
        Some(utc((2026, 6, 30), (23, 0, 0), ""))
    );
    assert_eq!(
        Instant::parse("20260630T0000-0059"),
        Some(utc((2026, 6, 30), (0, 59, 0), ""))
    );
}

#[test]
fn utc_formats_seconds_since_the_epoch() {
    for (seconds, text) in [
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (951_868_799, "2000-02-29T23:59:59Z"),
        (1_767_225_599, "2025-12-31T23:59:59Z"),
        (1_772_323_200, "2026-03-01T00:00:00Z"),
        (4_107_542_400, "2100-03-01T00:00:00Z"),
        (5_097_600, "1970-03-01T00:00:00Z"),
        (5_011_200, "1970-02-28T00:00:00Z"),
    ] {
        assert_eq!(super::utc(seconds).as_deref(), Some(text), "{seconds}");
    }
    assert_eq!(super::utc(u64::MAX), None);
}

proptest! {
    #[test]
    fn utc_reads_back_as_the_same_instant(seconds in 0u64..253_402_300_799) {
        let text = super::utc(seconds).expect("in range");
        let instant = super::Instant::parse(&text).expect("a datetime");
        let epoch = super::Instant::parse("1970-01-01T00:00:00Z").expect("the epoch");
        prop_assert_eq!(instant.seconds.checked_sub(epoch.seconds), i64::try_from(seconds).ok());
    }
}
