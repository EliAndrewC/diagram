// PROCESS: BUILDER_SCHEDULING_POLICY.stopped_bugfix_blocking
// A BUGFIX THAT NAMES A STOPPED LANE, RUNNER OR LANDING: such a `[bugfix]` box ranks as `[blocking]` ([`super::ranks_blocking`])
// whether or not it was filed `BLOCKING=1`. A bugfix that refuses every landing, filed without the tag, would else rank below
// performance work and its brief be refused as a departure. The rank reads the line; the tag itself (`super::blocking`) stays the
// one the blocking class's direct route and the filing hooks read.
//
// The reading: a word of [`STOPS`] within [`NEAR_WORDS`] words of a word of [`SUBJECTS`] (or a batch's name, `lane-<n>`). Words
// are split at anything but letters, digits, `-`, `_` and `'`, so a command's name (`lane-stop`, `LANE_IDLE_S`) is one word and
// never a subject. The lists and the window are GUESS knobs, set on the 135 `[bugfix]` lines that every feature's tasks then held
// (`docs/process/audits/bugfix-stop-reading.md`): they find "dead lane runner" and "blocks every landing", and neither "the lane
// halves on a landing refusal" nor a message failing a check.

// The words that say a thing stopped (a GUESS: the stop words of the `[bugfix]` lines the reading was set on).
pub const STOPS: [&str; 22] = [
    "stop", "stops", "stopped", "stopping", "halt", "halts", "halted", "stall", "stalls",
    "stalled", "dead", "died", "dies", "wedged", "stuck", "hangs", "hung", "block", "blocks",
    "blocked", "breaks", "broken",
];

// What stopping matters for (GUESS): the lane, its runner, a landing.
pub const SUBJECTS: [&str; 6] = ["lane", "lanes", "runner", "runners", "landing", "landings"];

// How many words apart a stop and its subject may stand (a GUESS: "stopped its runner", "a dead lane runner", "blocks every
// landing" are each within 2; 3 keeps "the runner (pid 195410) stopped").
pub const NEAR_WORDS: usize = 3;

// `word` as the reading compares it: lowercased, a possessive `'s` and outer quotes dropped.
fn bare(word: &str) -> String {
    let w = word.trim_matches('\'').to_lowercase();
    w.strip_suffix("'s")
        .map_or_else(|| w.clone(), str::to_owned)
}

// Is `word` a subject: one of [`SUBJECTS`], or a batch's name `lane-<n>`?
fn subject(word: &str) -> bool {
    SUBJECTS.contains(&word)
        || word
            .strip_prefix("lane-")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// Does `title` name a stopped lane, runner or landing ([`STOPS`] within [`NEAR_WORDS`] of [`SUBJECTS`])?
#[must_use]
pub fn names_a_stop(title: &str) -> bool {
    let words: Vec<String> = title
        .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '\''))
        .filter(|w| !w.is_empty())
        .map(bare)
        .collect();
    words.iter().enumerate().any(|(i, w)| {
        STOPS.contains(&w.as_str()) && {
            let from = i.saturating_sub(NEAR_WORDS);
            let to = (i + NEAR_WORDS + 1).min(words.len());
            words[from..to].iter().any(|x| subject(x))
        }
    })
}
