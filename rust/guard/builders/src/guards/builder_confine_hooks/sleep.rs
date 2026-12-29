// PROCESS: `NO_POLLING.review_waited_by_reply`
//
// A BUILDER WAITS ON ITS PLAN REVIEW BY ITS REPLY, NEVER BY A FIXED SLEEP: a builder's Bash call that only sleeps is refused while the
// spec-fidelity review it launched has sent no notification (`builder_stop_hooks::review_in_flight`). A fixed sleep often outlasts the
// reply, and the builder then stands idle for minutes. `make wait-reply FORM=plan-review`, which the refusal names with the launch's own
// output file, reads the reply every 2 s and ends the moment its `CLEAR` or `BLOCKED` lands.
//
// A sleep is `sleep <n>`, `tail -f /dev/null` or `tail --pid=$$` (the shell itself), bare or under `timeout`, with nothing beside it but
// the commands of [`NEUTRAL`]. A `tail --pid=<n>` with a number waits on a process, such as a check moved to the background, and passes.
//
// The screen is the command's words: a call that is not only a sleep reads no transcript. The escape, recorded:
// `REVIEW_SLEEP_OK="<reason>"` in the command, for a sleep that waits on something else.

use karo_text::shape::shlex;
use karo_tree_walk::tree::commands;

// The escape's token, in a Bash command.
// ESCAPE RECORDED ELSEWHERE: REVIEW_SLEEP_OK
pub(crate) const TOKEN: &str = "REVIEW_SLEEP_OK";

// The programs that only stand beside a sleep, doing no work worth the call.
const NEUTRAL: [&str; 6] = ["cd", "echo", "printf", "true", ":", "date"];

// Whether `cmd` only sleeps: every command in it a sleep or a neutral one, and one at least a sleep.
pub(crate) fn only_sleeps(cmd: &str) -> bool {
    let mut slept = false;
    for piece in commands(cmd) {
        let Some(words) = shlex(&piece) else {
            return false;
        };
        let words: Vec<&str> = words
            .iter()
            .map(String::as_str)
            .skip_while(|w| w.contains('=') && !w.starts_with('-'))
            .collect();
        let Some(first) = words.first() else {
            continue;
        };
        if sleeps(&words) {
            slept = true;
        } else if !NEUTRAL.contains(&program(first)) {
            return false;
        }
    }
    slept
}

// A word's program name: its last path part.
fn program(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

// Whether the command `words` only sleeps: `sleep`, `timeout <options> <duration>` before a sleep, or a `tail` that follows
// `/dev/null` with no pid but the shell's own.
fn sleeps(words: &[&str]) -> bool {
    match words.first().map(|w| program(w)) {
        Some("sleep") => true,
        Some("timeout") => {
            let mut rest = &words[1..];
            while let Some(w) = rest.first().filter(|w| w.starts_with('-')) {
                // an option that takes its value as the next word
                let takes = matches!(*w, "-s" | "-k" | "--signal" | "--kill-after");
                rest = &rest[if takes { 2 } else { 1 }.min(rest.len())..];
            }
            rest.len() > 1 && sleeps(&rest[1..])
        }
        Some("tail") => {
            let follows = words
                .iter()
                .any(|w| matches!(*w, "-f" | "-F" | "--follow") || w.starts_with("--follow="));
            let pid = words.iter().enumerate().find_map(|(i, w)| {
                w.strip_prefix("--pid=")
                    .or_else(|| (*w == "--pid").then(|| words.get(i + 1).copied().unwrap_or("")))
            });
            follows
                && words.contains(&"/dev/null")
                && pid.is_none_or(|p| !p.bytes().all(|b| b.is_ascii_digit()) || p.is_empty())
        }
        _ => false,
    }
}

// The refusal of `who`'s sleep while its plan review is unanswered, its launch's transcript `output` where known.
pub(crate) fn refusal(who: &str, output: Option<&str>) -> String {
    let output = output.unwrap_or("<the launch's output_file>");
    format!(
        "BLOCKED (builder-confine): {who}'s plan review has no reply yet and this call only sleeps. Wait on the reply itself: `make \
         wait-reply FORM=plan-review OUTPUT={output} REPLY=<a scratch file>`, run again on exit 3; it ends the moment CLEAR or \
         BLOCKED lands. A sleep for something else: {TOKEN}=\"<reason>\" in the command, the reason two words or more and eight \
         characters."
    )
}
