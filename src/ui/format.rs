fn rounded_to_tenths(count: u64, unit: u64) -> f64 {
    (count as f64 / unit as f64 * 10.0).round() / 10.0
}

pub fn compact_count(count: u64) -> String {
    if rounded_to_tenths(count, 1_000_000) >= 1_000.0 {
        return format!("{:.1}B", count as f64 / 1_000_000_000.0);
    }

    if rounded_to_tenths(count, 1_000) >= 1_000.0 {
        return format!("{:.1}M", count as f64 / 1_000_000.0);
    }

    if count >= 1_000 {
        return format!("{:.1}K", count as f64 / 1_000.0);
    }

    count.to_string()
}

pub fn group_thousands(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();

    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }

        out.push(character);
    }

    out
}

pub fn percent(done: u64, total: u64) -> u64 {
    (done * 100).checked_div(total).unwrap_or(0).min(100)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn parse_date(iso_date: &str) -> Option<(i64, i64, i64)> {
    let year = iso_date.get(0..4)?.parse().ok()?;
    let month: i64 = iso_date.get(5..7)?.parse().ok()?;
    let day = iso_date.get(8..10)?.parse().ok()?;

    (1..=12).contains(&month).then_some((year, month, day))
}

fn day_number(year: i64, month: i64, day: i64) -> i64 {
    let shifted_year = year - (month <= 2) as i64;
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}

pub fn format_date(iso_date: &str) -> String {
    match parse_date(iso_date) {
        Some((year, month, day)) => format!("{} {day}, {year}", MONTHS[month as usize - 1]),
        None => "Unknown".into(),
    }
}

pub fn time_ago(iso_date: &str, today: i64) -> String {
    let elapsed_days = match parse_date(iso_date) {
        Some((year, month, day)) => today - day_number(year, month, day),
        None => return "Unknown".into(),
    };

    match elapsed_days {
        i64::MIN..=0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=30 => format!("{elapsed_days} days ago"),
        _ => format_date(iso_date),
    }
}

pub fn today() -> i64 {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |duration| duration.as_secs());

    seconds as i64 / 86_400
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_player_counts() {
        assert_eq!(compact_count(950), "950");
        assert_eq!(compact_count(12_400), "12.4K");
        assert_eq!(compact_count(3_260_000), "3.3M");
        assert_eq!(compact_count(45_681_488_643), "45.7B");
        assert_eq!(compact_count(999_949), "999.9K");
        assert_eq!(compact_count(999_950), "1.0M");
        assert_eq!(compact_count(999_950_000), "1.0B");
        assert_eq!(group_thousands(1234567), "1,234,567");
        assert_eq!(group_thousands(999), "999");
    }

    #[test]
    fn formats_dates() {
        assert_eq!(day_number(1970, 1, 1), 0);
        assert_eq!(day_number(2000, 3, 1), 11_017);
        assert_eq!(format_date("2017-07-14T19:26:21.347Z"), "Jul 14, 2017");
        let today = day_number(2026, 12, 7);
        assert_eq!(time_ago("2026-12-06T17:43:41Z", today), "Yesterday");
        assert_eq!(time_ago("2026-12-01T00:00:00Z", today), "6 days ago");
        assert_eq!(time_ago("2025-01-02T00:00:00Z", today), "Jan 2, 2025");
        assert_eq!(format_date("garbage"), "Unknown");
    }
}
