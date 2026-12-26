// What of a turn the GM did not start is shown to them: a message that opens with a mark (`CHANGED:`), and no other.
//
// The harness asks a `MessageDisplay` hook for each line of a message as it is written, and puts what the hook answers on the screen in
// its place; the stored message, which the model reads, stays as it was. So the session writes as it likes, and the screen stays quiet.
// It asks for a message's lines side by side: the first line's call decides and writes the decision down, and the others wait for it.
//
// [`DIR`], in the git common directory, holds `turn` (the session whose turn now running the GM did not start; missing where they did)
// and one file a message: empty where it was shown, else the first line of the text held back. The GM's next prompt empties it.
//
// A turn that a hook's wake opened shows one line more, the session's verdict on the wake ([`verdict`]), under what the prompt hook says
// woke it: `wake` in [`DIR`] stands till that line is shown.
//
// Every doubt shows the text: no `turn`, another session's, a decision that does not come within [`WAIT`].

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const DIR: &str = "gm-shown";
const TURN: &str = "turn";
const WAKE: &str = "wake";
// How the name of a message's file opens, by which a held text is told from the other files.
const MESSAGE: &str = "m-";
// What the file of a message holds whose first line, a verdict, was shown and whose others are not.
const JUDGED: &str = "\n";

// How long a line waits for its message's first one. A call takes about 0.02 s.
// PROCESS: GUESS
const WAIT: Duration = Duration::from_secs(1);

// How many characters of a held text the list gives.
// PROCESS: GUESS
const CUT: usize = 70;

// What a message to the GM opens with, by why they are shown it.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
pub const MARKS: [&str; 4] = ["ANSWER:", "CHANGED:", "FAULT:", "QUESTION:"];

// How the session's one line on a wake opens: whether it was needed.
// PROCESS: GM_ESCALATIONS_FILTERED.wake_said
pub const VERDICTS: [&str; 2] = ["NEEDED:", "NOT NEEDED:"];

// How many characters of a verdict are shown.
// PROCESS: GUESS
pub const VERDICT_CUT: usize = 120;

// The verdict on a wake that `text` opens with, its first line alone and cut to [`VERDICT_CUT`]; none where it opens with none.
#[must_use]
pub fn verdict(text: &str) -> Option<String> {
    judges(text.trim_start().lines().next()?)
}

// The verdict that `text` gives on whichever line, the first of them: the last line of a message that opens with a mark is shown with it, so
// the counts read them all, while the screen reads only the first line ([`verdict`]).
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

// Marks the turn now opening as one the GM did not start, and whether a hook's `wake` opened it.
pub fn quiet(common: &Path, session: &str, wake: bool) {
    let _ = std::fs::create_dir_all(dir(common));
    let _ = std::fs::write(dir(common).join(TURN), session);
    // a wake whose verdict never came leaves no room for one in the turn after it
    let _ = if wake {
        std::fs::write(dir(common).join(WAKE), "")
    } else {
        std::fs::remove_file(dir(common).join(WAKE))
    };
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
        .filter(|f| f.file_name().to_string_lossy().starts_with(MESSAGE))
        .filter_map(|f| {
            let said = std::fs::read_to_string(f.path()).ok()?;
            let at = f.metadata().and_then(|m| m.modified()).ok()?;
            (!said.trim().is_empty()).then_some((at, said))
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
    let at = dir(common).join(format!("{MESSAGE}{name}"));
    let cut = |line: &str| line.trim().chars().take(CUT).collect::<String>();
    if index > 0 {
        let kept = decision(&at, WAIT)?;
        // a line after a verdict is held, and listed as one
        if kept == JUDGED && !delta.trim().is_empty() {
            let _ = std::fs::write(
                at.with_file_name(format!("{MESSAGE}{name}-{index}")),
                cut(delta),
            );
        }
        return (!kept.is_empty()).then(String::new);
    }
    let rest = marked(delta);
    // the one verdict of a wake: whoever takes its file away shows it
    let judged = verdict(delta)
        .filter(|_| std::fs::remove_file(dir(common).join(WAKE)).is_ok())
        .map(|line| line + "\n");
    let kept = if rest.is_some() {
        String::new()
    } else if judged.is_some() {
        JUDGED.to_owned()
    } else {
        cut(delta.trim().lines().next().unwrap_or_default())
    };
    // whole at once, since the other lines' calls may be reading
    let new = dir(common).join(format!("new-{name}"));
    if std::fs::write(&new, kept)
        .and_then(|()| std::fs::rename(&new, &at))
        .is_err()
    {
        return None;
    }
    Some(rest.or(judged).unwrap_or_default())
}

// The decision on a message, the text of its file `at`: empty where it is shown; none where no decision comes within `wait`.
fn decision(at: &Path, wait: Duration) -> Option<String> {
    let end = Instant::now() + wait;
    loop {
        if let Ok(kept) = std::fs::read_to_string(at) {
            return Some(kept);
        }
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests;
