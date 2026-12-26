// What of a turn the GM did not start is shown to them: a message that opens with a mark (`CHANGED:`), and no other.
//
// The harness asks a `MessageDisplay` hook for each line of a message as it is written, and puts what the hook answers on the screen in
// its place; the stored message, which the model reads, stays as it was. So the session writes as it likes, and the screen stays quiet.
// It asks for a message's lines side by side: the first line's call decides and writes the decision down, and the others wait for it.
//
// [`DIR`], in the git common directory, holds `turn` (the session whose turn now running the GM did not start; missing where they did)
// and one file a message: empty where it was shown, else the first line of the text held back. The GM's next prompt empties it.
//
// Every doubt shows the text: no `turn`, another session's, a decision that does not come within [`WAIT`].

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const DIR: &str = "gm-shown";
const TURN: &str = "turn";

// How long a line waits for its message's first one. A call takes about 0.02 s.
// PROCESS: GUESS
const WAIT: Duration = Duration::from_secs(1);

// How many characters of a held text the list gives.
// PROCESS: GUESS
const CUT: usize = 70;

// What a message to the GM opens with, by why they are shown it.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
pub const MARKS: [&str; 4] = ["ANSWER:", "CHANGED:", "FAULT:", "QUESTION:"];

// The words of the prompt's line by which a transcript shows that such a turn's text was held: `make session-turns` counts by them.
pub const HELD_WORDS: &str = "nothing you write in it is shown to them";

// `text` without the mark it opens with, bold or not; none where it opens with none.
#[must_use]
pub fn marked(text: &str) -> Option<String> {
    let said = text.trim_start();
    let (bold, said) = said.strip_prefix("**").map_or(("", said), |s| ("**", s));
    let rest = MARKS.iter().find_map(|m| said.strip_prefix(m))?;
    // the bold ends with the mark, or goes on over the words after it
    Some(rest.strip_prefix("**").map_or_else(
        || format!("{bold}{}", rest.trim_start()),
        |r| r.trim_start().to_owned(),
    ))
}

// The figure of the day that ended, kept until the GM's next prompt.
fn day_file(common: &Path) -> PathBuf {
    l7r_text::names::lane_dir(common).join("turns-day.txt")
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

fn dir(common: &Path) -> PathBuf {
    common.join(DIR)
}

// Marks the turn now opening as one the GM did not start. Written over with a truncate: [`gm_wrote`] takes every other file of the
// directory for a text held, and would take a swap's second file for one.
pub fn quiet(common: &Path, session: &str) {
    let _ = std::fs::create_dir_all(dir(common));
    let _ = std::fs::write(dir(common).join(TURN), session);
}

// Whether the turn that `session` runs is one the GM did not start.
#[must_use]
pub fn is_quiet(common: &Path, session: &str) -> bool {
    !session.is_empty()
        && std::fs::read_to_string(dir(common).join(TURN)).is_ok_and(|s| s == session)
}

// The GM has written to `session`: the turn is theirs. The first lines of the texts held since they last wrote, oldest first.
#[must_use]
pub fn gm_wrote(common: &Path) -> Vec<String> {
    let files = std::fs::read_dir(dir(common))
        .into_iter()
        .flatten()
        .flatten();
    let mut held: Vec<_> = files
        .filter(|f| f.file_name() != TURN)
        .filter_map(|f| {
            let said = std::fs::read_to_string(f.path()).ok()?;
            let at = f.metadata().and_then(|m| m.modified()).ok()?;
            (!said.is_empty()).then_some((at, said))
        })
        .collect();
    let _ = std::fs::remove_dir_all(dir(common));
    held.sort();
    held.into_iter().map(|(_, said)| said).collect()
}

// What the screen shows in place of `delta`, line `index` of the message `id`; none where it stands as it is.
#[must_use]
pub fn display(
    common: &Path,
    session: &str,
    (id, index): (&str, u64),
    delta: &str,
) -> Option<String> {
    if id.is_empty() || !is_quiet(common, session) {
        return None;
    }
    // the id is the harness's own, a UUID; it is cut to what a file's name may hold all the same
    let name: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let at = dir(common).join(format!("m-{name}"));
    if index > 0 {
        return decision(&at, WAIT)?.then(String::new);
    }
    let rest = marked(delta);
    let first = delta.trim().lines().next().unwrap_or_default();
    let kept = if rest.is_some() {
        String::new()
    } else {
        first.chars().take(CUT).collect()
    };
    // whole at once, since the other lines' calls may be reading
    let new = dir(common).join(format!("new-{name}"));
    if std::fs::write(&new, kept)
        .and_then(|()| std::fs::rename(&new, &at))
        .is_err()
    {
        return None;
    }
    Some(rest.unwrap_or_default())
}

// Whether the message whose decision is `at` is held; none where no decision comes within `wait`.
fn decision(at: &Path, wait: Duration) -> Option<bool> {
    let end = Instant::now() + wait;
    loop {
        if let Ok(kept) = std::fs::read_to_string(at) {
            return Some(!kept.is_empty());
        }
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests;
