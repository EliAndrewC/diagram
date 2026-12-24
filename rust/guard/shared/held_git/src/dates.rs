// The times a commit is given and shown by, as `YYYY-MM-DDTHH:MM:SSZ`. This crate names none of ours, so it cannot ask `l7r_base::iso`.

// The seconds since 1970 of `text`, which `@<seconds>` names outright. One in another form stops the test.
pub(super) fn seconds(text: &str) -> u64 {
    if let Some(Ok(at)) = text.strip_prefix('@').map(str::parse) {
        return at;
    }
    let fields: Vec<u64> = text
        .split(['-', 'T', ':', 'Z'])
        .filter_map(|n| n.parse().ok())
        .collect();
    let [year, month, day, hour, minute, second] = fields[..] else {
        panic!("the test's git in memory does not read the date {text}");
    };
    let days: u64 = (1970..year).map(length).sum();
    let months: u64 = (1..month).map(|m| month_length(year, m)).sum();
    (((days + months + day - 1) * 24 + hour) * 60 + minute) * 60 + second
}

fn leap(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn length(year: u64) -> u64 {
    365 + u64::from(leap(year))
}

fn month_length(year: u64, month: u64) -> u64 {
    match month {
        2 => 28 + u64::from(leap(year)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

// `at`, seconds since 1970, as a commit's `%aI` in UTC.
pub(super) fn shown(at: u64) -> String {
    let (mut day, time) = (at / 86_400, at % 86_400);
    let (mut year, mut month) = (1970, 1);
    while day >= length(year) {
        day -= length(year);
        year += 1;
    }
    while day >= month_length(year, month) {
        day -= month_length(year, month);
        month += 1;
    }
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    let day = day + 1;
    format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}
