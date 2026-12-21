// Check 11 (500 T17): a task file's `research:` line carrying text past its value - the mark one sentence appended to EVERY line of
// a tasks.md leaves, its value a word alone or followed by a parenthesized note. WHY: twice a hand `sed -i "${n}s/$/ .../"` whose
// `n` came back empty did so - 8dff008b2a (477, 2026-12-16; its archive carried it into T625's and T626's lines) and 2bac65082b
// (500, 2026-12-21; ticks carried it into T10's and T12's, and plan reviews of T11 read it as part of T11's line) - and nothing
// said so. `shell-check-hooks`' sed-address rule refuses that command; this finds the damage, whatever wrote it.
// PROCESS: GUESS - no process decision owns this check yet (495 T78).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

// A research line, its value and what follows it: none, or a parenthesized note.
static RESEARCH: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"^\s+research:\s*\S+(.*)$").unwrap_or_else(|e| unreachable!("{e}"))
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
