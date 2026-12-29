// What the GM was shown of a turn they did not start. Since 2026-12-28 (S2284) that is everything the session writes. From 2026-12-25 to then
// (S1588) a display hook held back each message that no mark opened, so a transcript of those days is read with the marks and the words
// below, or its counts would call a text shown that was not.
//
// Beside it, the session's verdict on a hook's wake, and the ended day's figure on its way to the GM's next prompt.

use std::path::{Path, PathBuf};

// What a message opened with that was shown, in the days when the others were held.
const MARKS: [&str; 4] = ["ANSWER:", "CHANGED:", "FAULT:", "QUESTION:"];

// The words of the prompt's line, in those days, by which a transcript shows that the turn's texts were held.
pub const HELD_WORDS: &str = "nothing you write in it is shown to them";

// How the session's one line on a wake opens: whether it was needed.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
pub const VERDICTS: [&str; 2] = ["NEEDED:", "NOT NEEDED:"];

// How many characters of a verdict are asked for and counted.
// PROCESS: GUESS
pub const VERDICT_CUT: usize = 120;

// The verdict on a wake that `text` opens with, its first line alone and cut to [`VERDICT_CUT`]; none where it opens with none.
#[must_use]
pub fn verdict(text: &str) -> Option<String> {
    judges(text.trim_start().lines().next()?)
}

// The verdict that `text` gives on whichever line, the first of them.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
#[must_use]
pub fn verdict_within(text: &str) -> Option<String> {
    text.lines().find_map(judges)
}

// `line` as a verdict, cut; none where it is none.
fn judges(line: &str) -> Option<String> {
    let line = line.trim_start().replace("**", "");
    VERDICTS
        .iter()
        .any(|v| line.starts_with(v))
        .then(|| line.trim_end().chars().take(VERDICT_CUT).collect())
}

// Whether `text` opens with a mark, bold or not.
#[must_use]
pub fn marked(text: &str) -> bool {
    let said = text.trim_start();
    let said = said.strip_prefix("**").unwrap_or(said);
    MARKS.iter().any(|m| said.starts_with(m))
}

// The figure of the day that ended, kept until the GM's next prompt.
fn day_file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join("turns-day.txt")
}

// Keeps `line`, the figure of the day that ended.
pub fn day_ended(common: &Path, line: &str) {
    let _ = std::fs::write(day_file(common), line);
}

// The figure kept, once.
#[must_use]
pub fn day_said(common: &Path) -> Option<String> {
    let said = std::fs::read_to_string(day_file(common)).ok()?;
    let _ = std::fs::remove_file(day_file(common));
    Some(said.trim().to_owned()).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests;
