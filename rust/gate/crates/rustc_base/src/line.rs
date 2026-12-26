// THE LINE A BUILD STOOD IN while it waited for its first compiler token, as its `slot-wait` line says it. Builds go in order only within
// one line, so whether a later build passed an older one of its own line cannot be read from the waits' times alone: of 76 passes over
// long waits, 47 showed no reason in the logs (S1860).
//
// The fields:
// - `line`: `first` (a prioritized task's), `critical`, `short`, `ordinary`, or `gate` (a builder's gate build, or a prioritized task's tool
//   build, which stands there too);
// - `places`: the count of compiler places it began under;
// - `ticket`: the whole of what its ticket's name says of the line (`Pool::kind` in `rustc`'s `slot/pool.rs`): two builds stood in one
//   line only where these are the same;
// - `ticket_end`: the line it stood in last, only where the settings moved it to another;
// - `line_since`: when it joined the line, in seconds since the epoch, by which the builds of one line go in order. A tool build's one
//   `slot-wait` line begins at its earlier wait for a build slot, where it had one;
// - `left_line`: true where another build held its target directory, so that it left the line for part of the wait and later builds went
//   first by right. A line with this alone never stood in one.
// A `slot-wait` line with none of these waited for a build slot, not for a token.
//
// Both writers use this: the checks (`slot.rs`) and `measure event-log phase`, whose `--line` the shell's launchers give
// (`_build_slot_join` in `build-slot-pool.sh`).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    // The kinds of its first ticket and its last; none where it never stood in line.
    kinds: Option<(String, String)>,
    // When it joined the line: the start of its last ticket.
    since: Option<SystemTime>,
    left: bool,
}

impl Line {
    // A wait that stood in the line of `began` from `since` on, and at its end in `ended`'s.
    pub fn stood(began: &str, ended: &str, since: SystemTime) -> Self {
        Self {
            kinds: Some((began.to_owned(), ended.to_owned())),
            since: Some(since),
            left: false,
        }
    }

    // This wait, the call having left the line for its target directory.
    #[must_use]
    pub fn left(self) -> Self {
        Self { left: true, ..self }
    }

    // This wait and `next`, the same call's after it.
    #[must_use]
    pub fn and(self, next: Self) -> Self {
        let kinds = match (self.kinds, next.kinds) {
            (Some((began, _)), Some((_, ended))) => Some((began, ended)),
            (one, other) => one.or(other),
        };
        Self {
            kinds,
            since: next.since.or(self.since),
            left: self.left || next.left,
        }
    }

    // A shell's `<first kind>,<last kind>,<since, in microseconds>,<left>`: the kinds both empty where it never stood in line, the last
    // word empty where it never left it. None where it is no such word.
    pub fn read(word: &str) -> Option<Self> {
        let parts: Vec<&str> = word.split(',').collect();
        let &[began, ended, since, left] = parts.as_slice() else {
            return None;
        };
        let line = if began.is_empty() && ended.is_empty() {
            Self::default()
        } else {
            said(began).and(said(ended))?;
            let since = Duration::from_micros(since.parse().ok()?);
            Self::stood(began, ended, UNIX_EPOCH + since)
        };
        Some(if left.is_empty() { line } else { line.left() })
    }

    // The fields it puts on its `slot-wait` line.
    pub fn fields(&self) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        let mut put = |k: &str, v: Value| out.push((k.to_owned(), v));
        if let Some((began, ended)) = &self.kinds {
            if let Some((line, places)) = said(began) {
                put("line", json!(line));
                put("places", json!(places));
            }
            put("ticket", json!(bare(began)));
            if ended != began {
                put("ticket_end", json!(bare(ended)));
            }
        }
        if let Some(since) = self.since.and_then(|s| s.duration_since(UNIX_EPOCH).ok()) {
            put("line_since", json!(since.as_secs_f64()));
        }
        if self.left {
            put("left_line", json!(true));
        }
        out
    }
}

// A kind without what every ticket's name has.
fn bare(kind: &str) -> &str {
    let kind = kind.strip_prefix("wait-").unwrap_or(kind);
    kind.strip_suffix('-').unwrap_or(kind)
}

// The line a kind names, and its count of places; none where it is no kind.
fn said(kind: &str) -> Option<(&'static str, usize)> {
    let words: Vec<&str> = bare(kind).split('-').collect();
    let (line, rest) = match words.as_slice() {
        ["first", _, rest @ ..] => ("first", rest),
        ["gate", rest @ ..] => ("gate", rest),
        ["0", rest @ ..] => ("ordinary", rest),
        ["1", rest @ ..] => ("short", rest),
        ["2", rest @ ..] => ("critical", rest),
        _ => return None,
    };
    let &[_, _, places, _] = rest else {
        return None;
    };
    Some((line, places.parse().ok()?))
}
