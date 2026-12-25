// What a builder's report puts to the session: its STATE and its FOR THE SESSION field, read.

// How an item of the field opens that tells the session something and asks nothing of it: a fact, a warning, a part built elsewhere.
// It wakes no one, and is said in the summary ahead of the next line that asks. An item with no such opening asks, so a builder
// that forgets it costs a wake and never loses an ask.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
pub const NOTE: &str = "NOTE:";

// What a run builder's report `text` owes the session: none where its STATE says it handed in (or stopped before building) and
// its FOR THE SESSION field asks nothing - `nothing owed`, `none`, a blank heading with no item under it, or notes alone
// ([`NOTE`]); else its items ([`session_of`]), or what is missing.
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
    let handed = state.contains("handed in") || state.contains("stopped before building");
    let Some(items) = session_of(text) else {
        return Some(format!(
            "its report has no FOR THE SESSION line (STATE: {state})"
        ));
    };
    let said = said(&items);
    match (handed, nothing(&items)) {
        (true, true) => None,
        (true, false) => Some(format!("FOR THE SESSION: {said}")),
        (false, _) => Some(format!("STATE: {state} - FOR THE SESSION: {said}")),
    }
}

// The notes of a report `text` that asks nothing, joined by ` | `; none where it asks something or holds no note.
#[must_use]
pub fn notes(text: Option<&str>) -> Option<String> {
    let items = session_of(text?)?;
    let notes: Vec<&str> = items.iter().filter_map(|i| note(i)).collect();
    (nothing(&items) && !notes.is_empty()).then(|| notes.join(" | "))
}

// The words of the item `i` where it is a note.
fn note(i: &str) -> Option<&str> {
    i.strip_prefix(NOTE).map(str::trim)
}

// Whether the items of a FOR THE SESSION field ask for nothing.
fn nothing(items: &[String]) -> bool {
    items.iter().all(|i| {
        i.starts_with("nothing owed") || i.trim_end_matches('.') == "none" || note(i).is_some()
    })
}

// The items as one line.
fn said(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(" | ")
    }
}

// Whether report `text` puts something to the session: its FOR THE SESSION field holds an item that asks.
#[must_use]
pub fn asks(text: &str) -> bool {
    session_of(text).is_some_and(|i| !nothing(&i))
}

// The items of the FOR THE SESSION field of report `text`, none where it has no such heading: the heading's own words, split at
// ` | `, and each line under it (a leading `- ` or `* ` cut) up to a blank line past the first item or the next field's heading
// (`CANDIDATES:`). Builders often list their items under a blank heading, and a wake that quoted the heading alone would say nothing.
// Each line is an item of its own, so that an ask under a note is never read as more of the note.
fn session_of(text: &str) -> Option<Vec<String>> {
    let mut lines = text.lines().map(str::trim);
    let own = lines
        .find_map(|l| l.strip_prefix("FOR THE SESSION:"))?
        .trim();
    let heading = |l: &str| {
        !l.starts_with(NOTE)
            && l.split_once(':').is_some_and(|(h, _)| {
                !h.is_empty() && h.chars().all(|c| c.is_ascii_uppercase() || c == ' ')
            })
    };
    let under = lines
        .skip_while(|l| own.is_empty() && l.is_empty())
        .take_while(|l| !l.is_empty() && !heading(l))
        .map(|l| l.trim_start_matches(['-', '*']).trim());
    let items = own.split(" | ").map(str::trim).chain(under);
    Some(items.filter(|i| !i.is_empty()).map(str::to_owned).collect())
}
