// A wait that leaves a process behind, and the pause that takes its place.
//
// `read -t 5 < <(tail -f /dev/null)` is the pause a session refused `sleep` in a loop reaches for: the `read` gives up after 5 s, but the
// `tail` has no reason to end, so each pass leaves one running for good. A few dozen of them take whole cores and the user's inotify
// allowance. [`leaks`] finds such a `tail` where nothing ends it: in a process substitution, a pipe or a job put in the background, with
// no `--pid` and no `timeout` before it.
//
// `read -t 5 <> <(:)` pauses and leaves nothing: opened for reading and writing, the pipe never reaches its end, and the `:` is gone
// at once. It is a `sleep` by another name, so [`as_sleeps`] writes it as one before the rules on `sleep` are asked; without that, the
// form the refusal names would be a way past them.

use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::re;
use l7r_base::make::detached::leaves_running;
use l7r_base::make::POS;
use l7r_base::state::field;

// A `tail` at a command position, by its path or behind a `\` too, and its words to the command's end. The first group is what stands
// before it, where a `timeout` that bounds it is read.
static TAIL: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"({POS})\\?(?:[^\s;&|()=]*/)?tail((?:[ \t]+(?:[<>]&|&>|[^\s;&|()])+)+)"
    ))
});
static TIMEOUT: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|[\s;&|({/])timeout\s"));

// A timed `read` from a pipe that holds nothing, and its length.
static PAUSE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?<![\w./-])read\b[^;&|()\n]*?\s-[A-Za-z]*t\s*([0-9.]+|\$\{?\w+\}?)(?=[\s<])[^;&|()\n]*<>\s*<\(\s*(?::|true)?[\s;]*\)",
    )
});

// Whether a `tail`'s words follow /dev/null with nothing to end it: the file named as an operand, not as a redirection's.
fn endless(words: &str) -> bool {
    let (mut follows, mut null, mut target) = (false, false, false);
    for w in words.split_whitespace() {
        if w.starts_with("--pid") {
            return false;
        }
        let short = w.starts_with('-') && !w.starts_with("--");
        follows |= w.starts_with("--follow") || (short && w.contains(['f', 'F']));
        null |= w == "/dev/null" && !target;
        target = w.ends_with(['<', '>']);
    }
    follows && null
}

// Whether `text`, part of a sanitized command, runs a `tail` that nothing ends.
fn runs_endless(text: &str) -> bool {
    TAIL.captures_iter(text).map_while(Result::ok).any(|c| {
        let group = |n| c.get(n).map_or("", |m| m.as_str());
        endless(group(2)) && !TIMEOUT.is_match(group(1)).unwrap_or(false)
    })
}

// Whether `cmd` leaves such a `tail` running after it.
// PROCESS: `NO_POLLING.leaking_waits`
pub(super) fn leaks(cmd: &str) -> bool {
    // almost every command ends here, before any pattern compiles
    if !cmd.contains("tail") || !cmd.contains("/dev/null") {
        return false;
    }
    leaves_running(cmd, runs_endless)
}

// `text` with each timed `read` that only pauses written as the `sleep` it is.
// PROCESS: `NO_POLLING.disguised_sleeps`
pub(super) fn as_sleeps(text: &str) -> String {
    if !text.contains("<>") {
        return text.to_owned();
    }
    PAUSE.replace_all(text, "sleep $1").into_owned()
}

// The call's input with its command so written, for the reader of a periodic report's `sleep`.
pub(super) fn input_as_sleeps(ti: &Value) -> Value {
    let mut ti = ti.clone();
    let slept = as_sleeps(field(&ti, "command"));
    if slept != field(&ti, "command") {
        ti["command"] = Value::String(slept);
    }
    ti
}

pub(super) const REFUSAL: &str = "BLOCKED (no-poll): nothing ends a `tail -f /dev/null` in a process substitution, a pipe or a \
background job: it runs on after this command, one more for each pass of a loop.\n\nDo this instead:\n\
- to pause inside a loop this guard allows: `sleep 5`, or `read -t 5 <> <(:)`, which is held to the same rules as `sleep`\n\
- to wait for a process: `timeout 170 tail --pid=<pid> -f /dev/null`\n\
- to wait for work of your own: run it as a Bash call with run_in_background: true; its completion notice wakes you.\n\
Escape: DETACH_OK=\"<reason: 2+ words, 8+ characters>\" in the command.\n";

#[cfg(test)]
mod tests;
