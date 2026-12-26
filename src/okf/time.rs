#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instant {
    seconds: i64,
    leap: bool,
    fraction: Box<str>,
}

impl Instant {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (date, rest) = text.split_once('T')?;
        let (days, extended) = days(date)?;
        let split = rest.find(['Z', '+', '-'])?;
        let (time, offset) = rest.split_at(split);
        let clock = Clock::parse(time, extended)?;
        let seconds = clock
            .seconds_of_day
            .checked_sub(offset_seconds(offset, extended)?)?;
        if clock.leap && seconds.rem_euclid(86_400) != 86_399 {
            return None;
        }
        Some(Self {
            seconds: days.checked_mul(86_400)?.checked_add(seconds)?,
            leap: clock.leap,
            fraction: clock.fraction,
        })
    }

    // @ed(f250860e-0328-4946-a947-3bc79e83bb38)
    pub(crate) fn respelled(text: &str) -> Option<String> {
        let mut text = text.trim().to_ascii_uppercase();
        if !text.contains('T') {
            text = text.replacen(' ', "T", 1);
        }
        let text = text.replace(' ', "");
        let split_offset = text
            .len()
            .checked_sub(2)
            .and_then(|at| text.split_at_checked(at))
            .map(|(before, minutes)| format!("{before}:{minutes}"));
        [Some(text), split_offset]
            .into_iter()
            .flatten()
            .find(|text| Self::parse(text).is_some())
    }
}

#[must_use]
pub fn utc(seconds: u64) -> Option<String> {
    let seconds = i64::try_from(seconds).ok()?;
    let days = seconds.checked_div_euclid(86_400)?;
    let of_day = seconds.checked_rem_euclid(86_400)?;
    let (year, month, day) = civil_from_days(days)?;
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day.checked_div(3_600)?,
        of_day.checked_rem(3_600)?.checked_div(60)?,
        of_day.checked_rem(60)?
    ))
}

fn civil_from_days(days: i64) -> Option<(i64, i64, i64)> {
    let shifted = days.checked_add(719_468)?;
    let era = shifted.checked_div_euclid(146_097)?;
    let day_of_era = shifted.checked_sub(era.checked_mul(146_097)?)?;
    let year_of_era = day_of_era
        .checked_sub(day_of_era.checked_div(1_460)?)?
        .checked_add(day_of_era.checked_div(36_524)?)?
        .checked_sub(day_of_era.checked_div(146_096)?)?
        .checked_div(365)?;
    let day_of_year = day_of_era.checked_sub(
        year_of_era
            .checked_mul(365)?
            .checked_add(year_of_era.checked_div(4)?)?
            .checked_sub(year_of_era.checked_div(100)?)?,
    )?;
    let shifted_month = day_of_year
        .checked_mul(5)?
        .checked_add(2)?
        .checked_div(153)?;
    let day = day_of_year
        .checked_sub(
            shifted_month
                .checked_mul(153)?
                .checked_add(2)?
                .checked_div(5)?,
        )?
        .checked_add(1)?;
    let month = if shifted_month < 10 {
        shifted_month.checked_add(3)?
    } else {
        shifted_month.checked_sub(9)?
    };
    let year = year_of_era
        .checked_add(era.checked_mul(400)?)?
        .checked_add(i64::from(month <= 2))?;
    Some((year, month, day))
}

struct Clock {
    seconds_of_day: i64,
    leap: bool,
    fraction: Box<str>,
}

impl Clock {
    fn parse(text: &str, extended: bool) -> Option<Self> {
        let (whole, digits) = match text.split_once(['.', ',']) {
            Some((whole, digits)) if !digits.is_empty() => (whole, digits),
            Some(_) => return None,
            None => (text, ""),
        };
        let separator = extended.then_some(':');
        let (hour, minute, second, unit) = numbers(whole, separator, [2, 2, 2])
            .map(|[hour, minute, second]| (hour, minute, second, 1))
            .or_else(|| {
                numbers(whole, separator, [2, 2]).map(|[hour, minute]| (hour, minute, 0, 60))
            })
            .or_else(|| numbers(whole, None, [2]).map(|[hour]| (hour, 0, 0, 3_600)))?;
        let (carry, fraction) = scaled(digits, unit)?;
        let end_of_day =
            hour == 24 && minute == 0 && second == 0 && carry == 0 && fraction.is_empty();
        if (hour > 23 && !end_of_day) || minute > 59 || second > 60 {
            return None;
        }
        let leap = second == 60;
        let seconds_of_day = i64::from(hour)
            .checked_mul(3_600)?
            .checked_add(i64::from(minute).checked_mul(60)?)?
            .checked_add(i64::from(second.checked_sub(u32::from(leap))?))?
            .checked_add(i64::from(carry))?;
        Some(Self {
            seconds_of_day,
            leap,
            fraction,
        })
    }
}

fn scaled(digits: &str, unit: u32) -> Option<(u32, Box<str>)> {
    let mut carry = 0u32;
    let mut scaled = Vec::with_capacity(digits.len());
    for byte in digits.bytes().rev() {
        let digit = char::from(byte).to_digit(10)?;
        let product = digit.checked_mul(unit)?.checked_add(carry)?;
        scaled.push(char::from_digit(product.checked_rem(10)?, 10)?);
        carry = product.checked_div(10)?;
    }
    let fraction: String = scaled.into_iter().rev().collect();
    Some((carry, fraction.trim_end_matches('0').into()))
}

pub(crate) fn is_date_shaped(text: &str) -> bool {
    numbers(text, Some('-'), [4, 2, 2]).is_some()
}

pub(crate) fn is_date(text: &str) -> bool {
    numbers(text, Some('-'), [4, 2, 2])
        .is_some_and(|[year, month, day]| is_calendar_date(year, month, day))
}

// @ed(f250860e-0328-4946-a947-3bc79e83bb38)
pub(crate) fn respelled_date(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split(['/', '.', '-']).collect();
    let date = match parts.as_slice() {
        [year, month, day] => format!("{year}-{month:0>2}-{day:0>2}"),
        [digits] => {
            let (year, rest) = digits.split_at_checked(4)?;
            let (month, day) = rest.split_at_checked(2)?;
            format!("{year}-{month}-{day}")
        }
        _ => return None,
    };
    is_date(&date).then_some(date)
}

fn days(date: &str) -> Option<(i64, bool)> {
    let extended = date.contains('-');
    let separator = extended.then_some('-');
    if let Some([year, month, day]) = numbers(date, separator, [4, 2, 2]) {
        return is_calendar_date(year, month, day)
            .then(|| days_from_civil(year, month, day))
            .flatten()
            .map(|days| (days, extended));
    }
    if let Some([year, ordinal]) = numbers(date, separator, [4, 3]) {
        let length = if is_leap(year) { 366 } else { 365 };
        if !(1..=length).contains(&ordinal) {
            return None;
        }
        let days = days_from_civil(year, 1, 1)?
            .checked_add(i64::from(ordinal))?
            .checked_sub(1)?;
        return Some((days, extended));
    }
    let (year, week) = date.split_once('W')?;
    let year_digits = if extended {
        year.strip_suffix('-')?
    } else {
        year
    };
    let [year] = numbers(year_digits, None, [4])?;
    let [week, weekday] = numbers(week, separator, [2, 1])?;
    let january_first = days_from_civil(year, 1, 1)?;
    let starts_on = |weekday: i64| {
        january_first
            .checked_add(3)?
            .checked_rem_euclid(7)
            .map(|first| first == weekday)
    };
    let long_year = starts_on(3)? || (is_leap(year) && starts_on(2)?);
    let weeks = if long_year { 53 } else { 52 };
    if !(1..=weeks).contains(&week) || !(1..=7).contains(&weekday) {
        return None;
    }
    let january_fourth = january_first.checked_add(3)?;
    let monday =
        january_fourth.checked_sub(january_fourth.checked_add(3)?.checked_rem_euclid(7)?)?;
    let days = monday
        .checked_add(i64::from(week.checked_sub(1)?).checked_mul(7)?)?
        .checked_add(i64::from(weekday.checked_sub(1)?))?;
    Some((days, extended))
}

fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn is_calendar_date(year: u32, month: u32, day: u32) -> bool {
    let leap = is_leap(year);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1..=days).contains(&day)
}

fn offset_seconds(offset: &str, extended: bool) -> Option<i64> {
    if offset == "Z" {
        return Some(0);
    }
    let (sign, digits) = offset.split_at_checked(1)?;
    let separator = extended.then_some(':');
    let [hours, minutes] = numbers(digits, separator, [2, 2])
        .or_else(|| numbers(digits, None, [2]).map(|[hours]| [hours, 0]))?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    let seconds = i64::from(hours)
        .checked_mul(3_600)?
        .checked_add(i64::from(minutes).checked_mul(60)?)?;
    match sign {
        "+" => Some(seconds),
        "-" => seconds.checked_neg(),
        _ => None,
    }
}

fn days_from_civil(year: u32, month: u32, day: u32) -> Option<i64> {
    let year = i64::from(year).checked_sub(i64::from(month <= 2))?;
    let era = year.checked_div_euclid(400)?;
    let year_of_era = year.checked_sub(era.checked_mul(400)?)?;
    let shifted_month = i64::from(month.checked_add(9)?.checked_rem(12)?);
    let day_of_year = shifted_month
        .checked_mul(153)?
        .checked_add(2)?
        .checked_div(5)?
        .checked_add(i64::from(day))?
        .checked_sub(1)?;
    let day_of_era = year_of_era
        .checked_mul(365)?
        .checked_add(year_of_era.checked_div(4)?)?
        .checked_sub(year_of_era.checked_div(100)?)?
        .checked_add(day_of_year)?;
    era.checked_mul(146_097)?
        .checked_add(day_of_era)?
        .checked_sub(719_468)
}

fn numbers<const N: usize>(
    text: &str,
    separator: Option<char>,
    widths: [usize; N],
) -> Option<[u32; N]> {
    let mut rest = text;
    let mut values = [0; N];
    for (position, (value, width)) in values.iter_mut().zip(widths).enumerate() {
        if position > 0
            && let Some(separator) = separator
        {
            rest = rest.strip_prefix(separator)?;
        }
        let (digits, tail) = rest.split_at_checked(width)?;
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        *value = digits.parse().ok()?;
        rest = tail;
    }
    rest.is_empty().then_some(values)
}
