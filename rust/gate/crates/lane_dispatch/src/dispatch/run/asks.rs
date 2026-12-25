// What a builder's report puts to the session: its STATE and its FOR THE SESSION field, read.

// What a run builder's report `text` owes the session: none where its STATE says it handed in (or stopped before building) and
// its FOR THE SESSION field says nothing - `nothing owed`, `none`, or a blank heading with no item under it; else its items
// ([`session_of`]), or what is missing.
#[must_use]
pub fn owes(text: Option<&str>) -> Option<String> {
    let Some(text) = text else {
        return Some(super::handed_off::NO_REPORT.to_owned());
    };
    let state = text
        .lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix("STATE:").map(str::trim))
        .unwrap_or_default();
    let session = session_of(text);
    let handed = state.contains("handed in") || state.contains("stopped before building");
    match session.as_deref() {
        Some(s) if handed && nothing(s) => None,
        Some(s) if handed => Some(format!("FOR THE SESSION: {s}")),
        Some(s) => Some(format!("STATE: {state} - FOR THE SESSION: {s}")),
        None => Some(format!(
            "its report has no FOR THE SESSION line (STATE: {state})"
        )),
    }
}

// Whether a FOR THE SESSION field `s` asks for nothing.
fn nothing(s: &str) -> bool {
    s.starts_with("nothing owed") || s.trim_end_matches('.') == "none"
}

// Whether report `text` puts something to the session: its FOR THE SESSION field holds more than `nothing owed` or `none`.
#[must_use]
pub fn asks(text: &str) -> bool {
    session_of(text).is_some_and(|s| !nothing(&s))
}

// The FOR THE SESSION field of report `text`, none where it has no such heading: the heading's own words, or where it stands
// blank the lines under it (a leading `- ` or `* ` cut), up to a blank line past them or the next field's heading
// (`CANDIDATES:`), joined by ` | ` - `none` where there are none. Builders often list their items under a blank heading, and a
// wake that quoted the heading alone would say nothing.
fn session_of(text: &str) -> Option<String> {
    let mut lines = text.lines().map(str::trim);
    let own = lines
        .find_map(|l| l.strip_prefix("FOR THE SESSION:"))?
        .trim();
    if !own.is_empty() {
        return Some(own.to_owned());
    }
    let heading = |l: &str| {
        l.split_once(':').is_some_and(|(h, _)| {
            !h.is_empty() && h.chars().all(|c| c.is_ascii_uppercase() || c == ' ')
        })
    };
    let items: Vec<&str> = lines
        .skip_while(|l| l.is_empty())
        .take_while(|l| !l.is_empty() && !heading(l))
        .map(|l| l.trim_start_matches(['-', '*']).trim())
        .collect();
    Some(if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(" | ")
    })
}
