// WHAT A TURN WAS FOR (494 T87; the GM, 2026-12-19: "what our turns were used for"): one class a turn, by its tool calls alone. The
// rules, first match first, are the table in `docs/process/measurement/part-2.md`, "What a turn was for"; a change here changes it.

use l7r_base::make::invoked;
use l7r_queue::guards::event_log_hooks::bucket_of;

use super::super::task_time::book::{FIRST_TIER, MAP_TARGETS};
use super::super::task_time::program;
use super::read::Turn;

pub const AFTER_RED: &str = "after a refusal or a red";
pub const HAND_IN: &str = "hand-in";
pub const REVIEW: &str = "review";
pub const FILING: &str = "filing";
pub const CHECKS: &str = "builds and tests";
pub const EDITING: &str = "editing";
pub const READING: &str = "reading";
pub const WORDS: &str = "words alone";

// The order a turn of several calls is classed by.
const ORDER: [&str; 6] = [HAND_IN, REVIEW, FILING, CHECKS, EDITING, READING];

// What in a command writes a file: an in-place edit, a patch, a heredoc or a script's write.
const WRITES: [&str; 8] = [
    "sed -i",
    "perl -i",
    "perl -pi",
    "git apply",
    "cat >",
    "tee ",
    ".write(",
    ".write_text(",
];

// A turn's class.
pub fn class(turn: &Turn) -> &'static str {
    if turn.after_red {
        return AFTER_RED;
    }
    let found: Vec<&str> = turn.uses.iter().map(|(t, c)| of_call(t, c)).collect();
    let first = ORDER.iter().find(|c| found.contains(c));
    first.copied().unwrap_or(WORDS)
}

// One tool call's class: `said` is its command, or the file it names.
fn of_call(tool: &str, said: &str) -> &'static str {
    match tool {
        "Bash" => of_command(said),
        "Agent" | "Task" | "Workflow" | "SendMessage" => REVIEW,
        "Edit" | "Write" | "NotebookEdit" | "MultiEdit" => {
            let filed = ["/l7r-reports/", "/l7r-handoffs/"];
            if filed.iter().any(|d| said.contains(d)) {
                FILING
            } else {
                EDITING
            }
        }
        _ => READING,
    }
}

fn of_command(command: &str) -> &'static str {
    let makes = invoked(command);
    let runs = |f: &dyn Fn(&str) -> bool| makes.iter().any(|m| f(m));
    let checks = |m: &str| {
        matches!(bucket_of(m), "tests" | "gate" | "land")
            || FIRST_TIER.contains(&m)
            || MAP_TARGETS.contains(&m)
    };
    if runs(&|m| m == "builder-done") {
        HAND_IN
    } else if runs(&|m| bucket_of(m) == "review" || matches!(m, "wait-reply" | "guard-messages")) {
        REVIEW
    } else if runs(&|m| bucket_of(m) == "feature step") {
        FILING
    } else if runs(&checks)
        // a wait on a build that goes on past its call
        || command.contains("tail --pid")
        || program::class(command).0 == "cargo, called directly"
    {
        CHECKS
    } else if WRITES.iter().any(|w| command.contains(w)) {
        EDITING
    } else {
        READING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_turn_is_put_in_one_class_by_its_tool_calls() {
        let class_of = |uses: &[(&str, &str)], after_red| {
            let uses = uses.iter().map(|(t, c)| ((*t).to_owned(), (*c).to_owned()));
            class(&Turn {
                uses: uses.collect(),
                after_red,
                ..Turn::default()
            })
        };
        for (tool, said, want) in [
            ("Bash", "cd /t && make builder-done T=T1 F=4 MSG=x", HAND_IN),
            ("Bash", "make plan-delta F=4", REVIEW),
            (
                "Bash",
                "timeout 170 make wait-reply FORM=plan-review",
                REVIEW,
            ),
            ("Bash", "make guard-messages SUITE=x", REVIEW),
            ("Agent", "", REVIEW),
            ("Bash", "make task-add F=4 TITLE=x", FILING),
            ("Write", "/d/.git/l7r-reports/4-T1.md", FILING),
            ("Bash", "timeout 170 make builder-checks CRATE=x", CHECKS),
            ("Bash", "make rust-test CRATE=x", CHECKS),
            ("Bash", "make map N=3", CHECKS),
            ("Bash", "timeout 170 tail --pid=12 -f /dev/null", CHECKS),
            ("Bash", "cargo build", CHECKS),
            ("Edit", "/t/a.rs", EDITING),
            ("Bash", "cat > a.rs <<'E'\nmake land\nE", EDITING),
            ("Bash", "grep -n 'make land' Makefile", READING),
            ("Read", "/d/.git/l7r-reports/4-T1.md", READING),
        ] {
            assert_eq!(class_of(&[(tool, said)], false), want, "{tool} {said}");
        }
        // several calls: the first class of the order, whichever call came first
        let several = [
            ("Read", "/t/a"),
            ("Edit", "/t/a"),
            ("Bash", "make rust-test"),
        ];
        assert_eq!(class_of(&several, false), CHECKS);
        assert_eq!(class_of(&several, true), AFTER_RED);
        assert_eq!(class_of(&[], false), WORDS);
    }
}
