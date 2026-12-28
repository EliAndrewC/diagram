// THE COMMAND THAT SHOWS WHAT NOBODY MEASURED, run by the tool for the agent that named it (`asking.rs`). No guard watches what a tool runs,
// so it is one that only reads: four of git's verbs without the options that write a file or start a program, and the `make` targets that
// report. It comes as a list of words, and no shell reads them.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily

use serde_json::Value;

// What `git` may be asked.
pub const GIT: [&str; 4] = ["grep", "log", "rev-list", "show"];
// What `make` may be asked: the reports a process change's own figures are taken from.
pub const MAKE: [&str; 14] = [
    "guard-log",
    "pace-report",
    "pre-review-figures",
    "process-changes",
    "review-yield",
    "screen-turns",
    "session-turns",
    "settled",
    "task-time-turns-and-tokens",
    "tasks-landed",
    "tool-yield",
    "tier-counts",
    "watchdog-report",
    "where-time",
];

// Whether the option `word` could make git write a file or start a program: `--output`, `-O` and `--open-files-in-pager`, `--ext-diff` and
// `--textconv`, each by any shortening git takes, and `-O` among other letters.
fn acts(word: &str) -> bool {
    match word.strip_prefix("--") {
        Some(long) => ["ou", "op", "ext", "textc"]
            .iter()
            .any(|o| long.starts_with(o)),
        None => word.starts_with('-') && word.contains('O'),
    }
}

// Whether `word` is an argument of a make target, `SINCE=2026-12-26T00:00:00Z`: a name in capitals and a value that no shell acts on.
fn argument(word: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_-:.,/+".contains(c);
    word.split_once('=').is_some_and(|(name, value)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_uppercase() || c == '_')
            && value.chars().all(plain)
    })
}

// The command `v`, a list of words, where it is one that only reads, `{start}` and `{now}` filled in.
#[must_use]
pub fn command(v: &Value, start: &str, now: &str) -> Option<Vec<String>> {
    let fill = |w: &str| w.replace("{start}", start).replace("{now}", now);
    let words: Option<Vec<String>> = v.as_array()?.iter().map(|w| w.as_str().map(fill)).collect();
    let words = words?;
    let (program, rest) = words.split_first()?;
    let (verb, rest) = rest.split_first()?;
    let reads = match program.as_str() {
        "git" => GIT.contains(&verb.as_str()) && !rest.iter().any(|w| acts(w)),
        "make" => MAKE.contains(&verb.as_str()) && rest.iter().all(|w| argument(w)),
        _ => false,
    };
    reads.then_some(words)
}
