// Check 11: a task file's `research:` line carrying text past its value, which is a word alone or one followed by a parenthesized note.
// It is the mark of one sentence appended to every line of a tasks.md, as a `sed` does whose line address came out empty. The sentence
// then reads as part of each task, and an archive or a tick carries it on. `shell-check-hooks` refuses that `sed` command; this finds
// the damage, whatever wrote it.
// PROCESS: SPEC_WORKING_FILES_WHOLE.research_line_ends_at_value

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

// A research line, its value and what follows it.
static RESEARCH: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^\s+research:\s*\S+(.*)$").unwrap_or_else(|e| unreachable!("{e}"))
});

// Check 11's fix.
pub(super) const APPENDED: &str = "- the mark of one sentence appended to every line of the file (500 T17: an empty `sed` address) - take it off each line it reached, the title, headings and blank lines too";

// Check 11: each research line in `text` whose value is followed by anything but a parenthesized note.
pub(super) fn check_appended(tasks: &Path, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter_map(|(n, line)| {
            let tail = RESEARCH.captures(line).ok()??.get(1)?.as_str().trim();
            (!tail.is_empty() && !tail.starts_with('(')).then(|| {
                let shown: String = tail.chars().take(60).collect();
                format!(
                    "{}:{}: a research line carries `{shown}` past its value {APPENDED}",
                    tasks.display(),
                    n + 1
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
