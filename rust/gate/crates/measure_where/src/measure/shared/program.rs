// What a Bash call that runs no booked make target was, told by its program, so that the task time breakdown names every minute
// and none is left as "other". The classes are those that held most of the unbooked minutes when they were measured.
//
// The order is a wait, then a scratch sweep, then the program: a wait's command, or a sweep's, can name programs too, and is
// still a wait or a sweep.

use super::super::events::re;
use fancy_regex::Regex;
use karo_base::make::{invoked, DEFAULT_GOAL};
use std::sync::LazyLock;

// A wait loop, or a `tail --pid` on a process: it does no work; the time it holds is booked, as blocking, to what it waited on.
pub const WAIT: &str = "wait loops (held open, no work)";
// The main session's wait on a detached page-session queue.
pub const PAGE_WAIT: &str = "wait loops on page sessions (held open, no work)";
// A script of the caller's own, run by a shell or `timeout`: a trial, not reading, whatever programs it runs.
pub const OWN_SCRIPT: &str = "own scripts (a builder's, run by bash or timeout)";
// Every command that names no program of its own class.
const SHELL: &str = "shell reads and file edits";

static WAIT_LOOP: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:\b(?:until|while)\b[\s\S]*\bsleep\b|(?:^|[;&|(]\s*|\s)sleep\s+\d)"));
static TAIL_PID: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|[;&|(]\s*|\s)tail\s+(?:[^\s;&|]+\s+)*?--pid[=\s]"));
// A file of a scratch place: the only places a script of one's own is written to.
const OWN_PLACES: [&str; 3] = ["/tmp/", "/ext/builds/scratch/", "karo-handoffs/"];
static OWN_RUN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:^|[;&|(]\s*|\s)(?:(?:ba)?sh(?:\s+-[abefuvx]+|\s+-o\s+\w+)*|timeout(?:\s+(?:-\S+|\d[\w.]*|[A-Z]+))+)\s+["']?(?:/tmp/|/ext/builds/scratch/|(?:[^\s;&|"']*/)?karo-handoffs/)"#,
    )
});
static SCRATCH: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:karo-handoffs/\S*-scratch|/tmp/t\d+[a-z]?)/\S*run\.sh"));
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:^|[\s;&|(`{/])(cargo|l7r-building-maps|karo-gate(?:\.sh)?|python3?|git|curl|wget|pdftotext|pdftoppm|pdfinfo|convert|rsvg-convert)\b",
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
    if command.contains("--pid") && matches!(TAIL_PID.is_match(command), Ok(true)) {
        return (WAIT, "a wait loop (until/while/sleep)".to_owned());
    }
    if command.contains("run.sh") && matches!(SCRATCH.is_match(command), Ok(true)) {
        return (super::cats::MAPS, "a scratch run.sh sweep".to_owned());
    }
    if OWN_PLACES.iter().any(|p| command.contains(p))
        && matches!(OWN_RUN.is_match(command), Ok(true))
    {
        return (OWN_SCRIPT, "a script of its own".to_owned());
    }
    let Ok(Some(c)) = WORD.captures(command) else {
        return (SHELL, "shell (grep, sed, cat, ls, ...)".to_owned());
    };
    let w = c[1].to_owned();
    let cat = match w.as_str() {
        "cargo" => "cargo, called directly",
        "l7r-building-maps" => "the hamlet binary (l7r-building-maps)",
        "karo-gate" | "karo-gate.sh" => "the gate binary, called directly",
        "python3" | "python" => "python3",
        "git" => "git",
        _ => "fetching and extracting sources",
    };
    (cat, w)
}

// The make targets whose command's words a report reads, for the task, the tree or the commit they name.
// PROCESS: NONE
const READ: [&str; 4] = ["carry", "land", "builder-tree", "builder-brief"];

// What a report keeps of `command`: the whole of one that runs a target of [`READ`]; of one that runs other targets, their names; and
// for any other the shortest command of the same [`class`], all that is asked of it. The commands of nine days were 226 MB (2026-12-25).
#[must_use]
pub fn kept(command: &str) -> String {
    let mut makes = invoked(command);
    if makes.iter().any(|m| READ.contains(&m.as_str())) {
        return command.to_owned();
    }
    // the default goal is no target of a run (`cats::ran`)
    makes.retain(|m| m != DEFAULT_GOAL);
    if !makes.is_empty() {
        return format!("make {}", makes.join(" "));
    }
    match class(command) {
        (WAIT, _) => "sleep 1".to_owned(),
        (PAGE_WAIT, _) => "sleep 1 # page-sessions/run-".to_owned(),
        (super::cats::MAPS, _) => "/tmp/t1/run.sh".to_owned(),
        (OWN_SCRIPT, _) => "bash /tmp/x.sh".to_owned(),
        (SHELL, _) => String::new(),
        (_, program) => program,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Red if a command cut short were booked to another class than the whole one, or a make run's words were lost.
    #[test]
    fn a_command_is_kept_whole_only_where_its_words_are_read() {
        let carry = "cd /c && make docs && make carry FROM=/c/b1";
        assert_eq!(kept(carry), carry);
        let checks = "timeout 170 make docs; karo-gate.sh rust test; make -C /c builder-checks CRATE='a b' 2>&1 | tail";
        let short = kept(checks);
        assert_eq!(short, "make docs rust-test builder-checks");
        assert_eq!(invoked(&short), invoked(checks));
        assert_eq!(kept("cd /c && make"), "");
        let said = "echo 'so we make the plan land'; ";
        for (does, short) in [
            (
                "until grep -q x /d/page-sessions/run-1.log; do sleep 30; done",
                "sleep 1 # page-sessions/run-",
            ),
            ("sleep 400", "sleep 1"),
            (
                ".git/karo-handoffs/T432-scratch/run.sh cutpad",
                "/tmp/t1/run.sh",
            ),
            ("scripts/gates/karo-gate.sh measure x", "karo-gate.sh"),
            ("git -C /c log -3", "git"),
            ("timeout 170 tail --pid=12 -f /dev/null", "sleep 1"),
            ("timeout 590 bash /tmp/532-t38-test.sh", "bash /tmp/x.sh"),
            ("grep -n x y | head", ""),
        ] {
            let whole = format!("{said}{does}");
            assert_eq!(kept(&whole), short);
            assert_eq!(class(short), class(&whole));
        }
    }

    #[test]
    fn each_measured_kind_is_named() {
        for (cmd, cat, label) in [
            ("POLL_OK='x'; until grep -q '^ALL DONE' /d/.git/page-sessions/run-1.log; do sleep 30; done", PAGE_WAIT, "a wait loop on a page session"),
            ("until [ -s /tmp/t432/cutfoot.tsv ]; do sleep 5; done; echo done", WAIT, "a wait loop (until/while/sleep)"),
            ("sleep 400", WAIT, "a wait loop (until/while/sleep)"),
            ("cd /c && timeout 170 tail --pid=12 -f /dev/null; git log", WAIT, "a wait loop (until/while/sleep)"),
            ("tail -s 5 --pid 12 -f out.log", WAIT, "a wait loop (until/while/sleep)"),
            ("timeout 590 bash /tmp/532-t38-test.sh > /tmp/o 2>&1", OWN_SCRIPT, "a script of its own"),
            ("cd /c && bash -e /ext/builds/scratch/s1/census.sh", OWN_SCRIPT, "a script of its own"),
            ("timeout -k 5 60 /w/.git/karo-handoffs/s1/try.sh", OWN_SCRIPT, "a script of its own"),
            // the project's own suite is no script of the caller's, and reading one is reading
            ("bash tests/hooks/test-review-gate.sh", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("cat /tmp/x.sh; grep 'tail --pid' /tmp/x.log", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            ("cd /c && .git/karo-handoffs/T432-scratch/run.sh cutpad > /tmp/x.log", super::super::cats::MAPS, "a scratch run.sh sweep"),
            ("cd /c && cargo test -p x", "cargo, called directly", "cargo"),
            ("target/release/l7r-building-maps hamlet 3", "the hamlet binary (l7r-building-maps)", "l7r-building-maps"),
            ("scripts/gates/karo-gate.sh measure x", "the gate binary, called directly", "karo-gate.sh"),
            ("python3 - <<'EOF'\nprint(1)\nEOF", "python3", "python3"),
            ("git -C /c log -3", "git", "git"),
            ("for i in 1 2; do pdftotext -f $i x.pdf -; done", "fetching and extracting sources", "pdftotext"),
            ("grep -n x y | head", "shell reads and file edits", "shell (grep, sed, cat, ls, ...)"),
            // a target only mentioned is no run of it (`karo_base::make::invoked`): prose in a commit message, a pattern in a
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
