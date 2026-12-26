// A plan section's "Performance work?" line that answers no of a measurement, refused at `make decide`.
//
// Work that measures where the time goes counts as performance work, a `[perf]` task, though it speeds nothing itself. A plan review blocks
// a round on a section answering "no: a measurement", which a script can see coming. The section template names the clause (`template.rs`);
// this is the refusal for a section that answers no all the same.

// What opens the line.
const PROMPT: &str = "**Performance work?**";

// The sentence the refusal prints to write in the line's place.
pub(super) const WRITE: &str = "**Performance work?** yes - a `[perf]` task under 451 FR-013's measurement clause: it measures where time goes and speeds nothing itself.";

// Each line of `section` that opens with the prompt (after its indent and a list dash), answers no and holds the word `measurement` or
// its plural: its offset and its text. The answer's first word decides it (`no`, whatever its case, and no longer word such as `none` or
// `not`), so the template's own unfilled prompt (`<no - or yes ...`) is no answer and a `yes` that names a measurement passes.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf`
pub(super) fn measured_no(section: &str) -> Vec<(usize, String)> {
    let mut at = 0;
    let mut out = Vec::new();
    for line in section.split('\n') {
        let lower = line.to_lowercase();
        let opens = lower.trim_start().trim_start_matches("- ");
        let answer = opens
            .strip_prefix(&PROMPT.to_lowercase())
            .map(str::trim_start);
        let no = answer
            .and_then(|a| a.strip_prefix("no"))
            .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
        // the word, never a path that holds it (`docs/process/NO_POLLING/measurements/...`)
        let word = |c: char| c.is_alphanumeric() || "/-_".contains(c);
        let named = lower
            .split(|c| !word(c))
            .any(|w| w == "measurement" || w == "measurements");
        if no && named {
            out.push((at, line.chars().take(160).collect()));
        }
        at += line.len() + 1;
    }
    out
}
