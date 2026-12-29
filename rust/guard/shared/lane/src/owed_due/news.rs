// News for the GM on the owed list: what a helper of the session's found that they are to be told. It is kept there and wakes nobody, and is
// told all together at their next message, or [`TELL_S`] after the first of it came, whichever is first. News of work that stands still is
// due at once.
//
// One matter has one text: news that shares half its words with open news takes its place ([`matter`]).
//
// PROCESS: `GM_ESCALATIONS_FILTERED.gm_news_kept`

use std::path::Path;

use serde_json::{json, Value};

use karo_base::state::field;

use super::{locked, open, stamp, FILE, GM_NEWS};

// The clock `now` in whole seconds, as the list keeps them.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a clock's seconds, never negative"
)]
#[must_use]
pub fn secs(now: f64) -> u64 {
    now as u64
}

// How long news may wait for the GM's next message before the session is woken to tell it: two hours short of [`LATE_S`].
// PROCESS: GUESS
pub const TELL_S: u64 = 4 * 3600;
// The age at which news not told counts as late.
// PROCESS: `GM_ESCALATIONS_FILTERED.gm_news_kept`
pub const LATE_S: u64 = 6 * 3600;
// The fewest words two texts on one matter share, whatever their length.
// PROCESS: GUESS
const SHARED: usize = 3;
// CONVENTION: words of four letters or more that say nothing of what a text is about.
const PLAIN: [&str; 24] = [
    "once",
    "that",
    "this",
    "then",
    "when",
    "with",
    "after",
    "will",
    "have",
    "been",
    "both",
    "from",
    "into",
    "there",
    "their",
    "them",
    "what",
    "which",
    "later",
    "afterwards",
    "each",
    "lands",
    "land",
    "main",
];

// A text's significant words, lowercased: four letters or more and not [`PLAIN`], or a word with a digit and a letter (a task
// id, `t129`).
#[must_use]
pub fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out: Vec<String> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            let digit = w.chars().any(|c| c.is_ascii_digit());
            let letter = w.chars().any(|c| c.is_ascii_alphabetic());
            (digit && letter) || (!digit && w.len() >= 4 && !PLAIN.contains(w))
        })
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}

// Whether the texts `a` and `b` are on one matter: half (GUESS) of the shorter one's words stand in the other. Of the 25 texts on the list on
// 2026-12-28, those on one matter shared 0.98, 0.68, 0.58 and 0.45 of them, those on different ones 0.43 at most.
fn matter(a: &str, b: &str) -> bool {
    let (a, b) = (words(a), words(b));
    let shared = a.iter().filter(|w| b.contains(w)).count();
    shared >= SHARED && shared * 2 >= a.len().min(b.len())
}

// Whether the text `new` may take the place of `old`: on its matter, and with no question of the old one lost.
fn replaces(new: &str, old: &str) -> bool {
    new == old || (matter(new, old) && (new.contains('?') || !old.contains('?')))
}

// Writes `news`, a helper's words for the GM, on the list at `now`, due at once where it is `urgent` and else [`TELL_S`] on. Open news on the
// same matter takes the new words and keeps its place and the earlier of the two times, so a runner cut short may write it again and a
// matter told anew waits no longer.
//
// # Errors
// The list cannot be written.
pub fn keep(common: &Path, now: u64, news: &str, urgent: bool) -> Result<(), String> {
    let when = stamp(if urgent { now } else { now + TELL_S });
    locked(common, || {
        let path = common.join(FILE);
        let mut text = std::fs::read_to_string(&path).unwrap_or_default();
        let had = |(_, r): &(usize, Value)| {
            let old = field(r, GM_NEWS);
            !old.is_empty() && replaces(news, old)
        };
        let note = format!("news for the GM: {news}");
        if let Some((id, mut row)) = open(common).into_iter().find(had) {
            row["note"] = json!(note);
            row[GM_NEWS] = json!(news);
            if when.as_str() < field(&row, "when") {
                row["when"] = json!(when);
            }
            let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
            lines[id - 1] = row.to_string();
            text = lines.join("\n");
        } else {
            let row = json!({"utc": stamp(now), "at": now, "note": note, "when": when, "state": "open", "reminded": 0, (GM_NEWS): news});
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&row.to_string());
        }
        text.push('\n');
        let tmp = path.with_extension("jsonl.tmp");
        std::fs::write(&tmp, text)
            .and_then(|()| std::fs::rename(&tmp, &path))
            .map_err(|e| format!("{}: {e}", path.display()))
    })
}

// The open news of the list under `common`, each with its id.
#[must_use]
pub fn untold(common: &Path) -> Vec<(usize, Value)> {
    let mut out = open(common);
    out.retain(|(_, r)| !field(r, GM_NEWS).is_empty());
    out
}

// How many pieces of news that came at `since` or later stood untold for longer than [`LATE_S`] by `now`, told since or not.
#[must_use]
pub fn late(common: &Path, since: f64, now: f64) -> usize {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let rows = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok());
    let stood = |r: &Value| {
        let at = r["at"].as_f64().filter(|at| *at >= since)?;
        let end = karo_os::iso::parse(field(r, "done")).unwrap_or(now);
        Some(end - at)
    };
    #[allow(clippy::cast_precision_loss, reason = "six hours in seconds")]
    let late = LATE_S as f64;
    rows.filter(|r| !field(r, GM_NEWS).is_empty())
        .filter(|r| stood(r).is_some_and(|s| s > late))
        .count()
}
