// What a Bash call that runs no booked make target was, told by its program, so that the task time breakdown names every minute
// and none is left as "other". The classes are those that held most of the unbooked minutes when they were measured.
//
// The order is a wait, then a scratch sweep, then the program: a wait's command, or a sweep's, can name programs too, and is
// still a wait or a sweep.

use super::super::events::re;
use fancy_regex::Regex;
use std::sync::LazyLock;

// A wait loop: it does no work; the time it holds is booked, as blocking, to what it waited on.
pub const WAIT: &str = "wait loops (held open, no work)";
// The main session's wait on a detached page-session queue.
pub const PAGE_WAIT: &str = "wait loops on page sessions (held open, no work)";

static WAIT_LOOP: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:\b(?:until|while)\b[\s\S]*\bsleep\b|(?:^|[;&|(]\s*|\s)sleep\s+\d)"));
static SCRATCH: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:l7r-handoffs/\S*-scratch|/tmp/t\d+[a-z]?)/\S*run\.sh"));
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:^|[\s;&|(`{/])(cargo|l7r-mode-a|l7r-gate(?:\.sh)?|python3?|git|curl|wget|pdftotext|pdftoppm|pdfinfo|convert|rsvg-convert)\b",
    )
});

// The class a command's run is booked to when it runs no booked make target, and the label it is listed by in the per-target table.
#[must_use]
pub fn class(command: &str) -> (&'static str, String) {
    // each pattern is asked only of a command that holds the literal it cannot match without, `sleep` or `run.sh`: asked of
    // every command, the two took 9% of the report's instructions
    if command.contains("sleep") && matches!(WAIT_LOOP.is_match(command), Ok(true)) {
        return if command.contains("page-sessions/run-") {
            (PAGE_WAIT, "a wait loop on a page session".to_owned())
        } else {
            (WAIT, "a wait loop (until/while/sleep)".to_owned())
        };
    }
    if command.contains("run.sh") && matches!(SCRATCH.is_match(command), Ok(true)) {
        return (super::cats::MAPS, "a scratch run.sh sweep".to_owned());
    }
    let Ok(Some(c)) = WORD.captures(command) else {
        return (
            "shell reads and file edits",
            "shell (grep, sed, cat, ls, ...)".to_owned(),
        );
    };
    let w = c[1].to_owned();
    let cat = match w.as_str() {
        "cargo" => "cargo, called directly",
        "l7r-mode-a" => "the hamlet binary (l7r-mode-a)",
        "l7r-gate" | "l7r-gate.sh" => "the gate binary, called directly",
        "python3" | "python" => "python3",
        "git" => "git",
        _ => "fetching and extracting sources",
    };
    (cat, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_measured_kind_is_named() {
        for (cmd, cat, label) in [
            ("POLL_OK='x'; until grep -q '^ALL DONE' /d/.git/page-sessions/run-1.log; do sleep 30; done", PAGE_WAIT, "a wait loop on a page session"),
            ("until [ -s /tmp/t432/cutfoot.tsv ]; do sleep 5; done; echo done", WAIT, "a wait loop (until/while/sleep)"),
            ("sleep 400", WAIT, "a wait loop (until/while/sleep)"),
            ("cd /c && .git/l7r-handoffs/T432-scratch/run.sh cutpad > /tmp/x.log", super::super::cats::MAPS, "a scratch run.sh sweep"),
            ("cd /c && cargo test -p x", "cargo, called directly", "cargo"),
            ("target/release/l7r-mode-a hamlet 3", "the hamlet binary (l7r-mode-a)", "l7r-mode-a"),
            ("scripts/gates/l7r-gate.sh measure x", "the gate binary, called directly", "l7r-gate.sh"),
            ("python3 - <<'EOF'\nprint(1)\nEOF", "python3", "python3"),
            ("git -C /c log -3", "git", "git"),
            ("for i in 1 2; do pdftotext -f $i x.pdf -; done", "fetching and extracting sources", "pdftotext"),
            ("grep -n x y | head", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            // a target only mentioned is no run of it (`l7r_base::make::invoked`): prose in a commit message, a pattern in a
            // grep
            ("git -C /c commit -m \"so we make the plan land\"", "git", "git"),
            ("grep -n 'run make rust-test' Makefile", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            // a command that holds a pattern's literal and no more is not of its class
            ("grep -n sleep notes.txt", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("cat scripts/run.sh", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
        ] {
            assert_eq!(class(cmd), (cat, label.to_owned()), "{cmd}");
        }
    }
}
