// `BUGFIX=` says how bad a bug is, by what happened, in place of a bare 1.

use karo_lane::class_tags::severity::ALL;

use super::asks::{by_hand, laid, last, ANSWERS};
use super::own_file::changed;

const PLACE: &str = "BUGFIX='<severity> <day it happened>'";

// The answers with `bugfix`, and BLOCKING= not among them.
fn with(bugfix: &str) -> Vec<(&str, &str)> {
    let rest = ANSWERS.into_iter().filter(|(k, _)| *k != "TASK_BLOCKING");
    rest.chain([("TASK_BUGFIX", bugfix)]).collect()
}

// Would catch: a bug filed by hand with no severity, by the old 1, by a place left open, or by a title's own tag; one asked with no word
// of what the five say; and one asked BLOCKING= beside it.
// Asserts TASK_IS_ITS_OWN_FILE.severity_said, BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_bug_that_says_no_severity_is_told_the_five_and_given_the_place() {
    let (_dir, root) = laid("severity-asked");
    let before = changed(&root);
    let title = "the hook refuses a sound line";
    let own = format!("[bugfix] {title}");
    for (args, title, given) in [
        (&["--form", "file", "--bugfix"][..], title, ""),
        (&["--form", "file", "--bugfix"], title, "1"),
        (&["--form", "file", "--bugfix"], title, "<severity> <day>"),
        (&["--form", "file", "--bugfix"], title, "major <day>"),
        (&["--form", "file"], own.as_str(), ""),
    ] {
        let said = by_hand(&root, args, title, &with(given));
        assert_eq!(said.code, 2, "{given}: {}", said.stdout);
        for (_, word, says) in ALL {
            assert!(said.stderr.contains(&format!("{word} ({says})")), "{word}");
        }
        assert!(last(&said).contains(PLACE), "{}", said.stderr);
        assert!(!last(&said).contains("BLOCKING="), "{}", said.stderr);
    }
    assert_eq!(changed(&root), before);
}

// Would catch: a severity lost on the way to the file, a cause not written where the regressions are counted, and a showstopper that is
// not blocking, or another bug that is.
// Asserts TASK_IS_ITS_OWN_FILE.severity_said.
#[test]
fn the_severity_and_the_cause_are_fields_and_a_showstopper_is_blocking() {
    let (_dir, root) = laid("severity-filed");
    let args = ["--form", "file", "--bugfix"];
    let file = |given: &str, title: &str| {
        let said = by_hand(&root, &args, title, &with(given));
        assert_eq!(said.code, 0, "{}", said.stderr);
        let rel = said.stdout.split(" filed in ").nth(1).unwrap();
        std::fs::read_to_string(root.join(rel.lines().next().unwrap())).unwrap()
    };
    let major = file("major 2026-12-28 by 468 T63", "a sound line refused");
    let fields = "\nbugfix: yes\nseverity: major 2026-12-28\nregresses: 468 T63\n";
    assert!(major.contains(fields), "{major}");
    assert!(!major.contains("blocking:"), "{major}");
    let all = file("showstopper 2026-12-28", "every filing refused");
    let fields = "\nblocking: yes\nbugfix: yes\nseverity: showstopper 2026-12-28\n";
    assert!(all.contains(fields), "{all}");
    let never = file("theoretical", "two hooks could meet");
    assert!(never.contains("\nseverity: theoretical\n"), "{never}");
}

// Would catch: a bug of the status line filed under a lesser word, by its title or by FILES=, the day or the cause lost, a showstopper
// lowered, the filer not told, and any other bug raised.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next.
#[test]
fn a_bug_of_the_status_line_is_filed_as_critical() {
    let (_dir, root) = laid("severity-status-line");
    let file = |given: &str, title: &str, files: &'static str| {
        let mut env = with(given);
        env.retain(|(k, _)| *k != "TASK_FILES");
        env.push(("TASK_FILES", files));
        let said = by_hand(&root, &["--form", "file", "--bugfix"], title, &env);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let rel = said.stdout.split(" filed in ").nth(1).unwrap();
        let text = std::fs::read_to_string(root.join(rel.lines().next().unwrap())).unwrap();
        (text, said.stderr)
    };
    let raised = "a bug of the status line is filed as critical, not ";
    let by = "minor 2026-12-28 by 468 T63";
    let (text, told) = file(by, "the status line miscounts", "");
    let fields = "\nseverity: critical 2026-12-28\nregresses: 468 T63\n";
    assert!(text.contains(fields), "{text}");
    assert!(told.contains(&format!("{raised}minor 2026-12-28")));
    let (text, _) = file(
        "theoretical",
        "two words could meet",
        ".settings/status-line.jinja",
    );
    assert!(text.contains("\nseverity: critical\n"), "{text}");
    let (text, told) = file(
        "showstopper 2026-12-28",
        "the status line hides all of it",
        "",
    );
    assert!(
        text.contains("\nseverity: showstopper 2026-12-28\n"),
        "{text}"
    );
    assert!(!told.contains(raised), "{told}");
    let (text, told) = file("minor 2026-12-28", "a hook is slow", "");
    assert!(text.contains("\nseverity: minor 2026-12-28\n") && !told.contains(raised));
}

// Would catch: of two answers that disagree one taken in silence, and a cause that names nothing.
// Asserts TASK_IS_ITS_OWN_FILE.severity_said.
#[test]
fn an_answer_that_another_contradicts_is_refused() {
    let (_dir, root) = laid("severity-contradicted");
    let args = ["--form", "file", "--bugfix"];
    let said = |title: &str, given: &str, more: (&'static str, &'static str)| {
        let mut env = with(given);
        env.push(more);
        let said = by_hand(&root, &args, title, &env);
        assert_eq!(said.code, 2, "{}", said.stdout);
        said.stderr
    };
    let stops = said("x stops", "showstopper 2026-12-28", ("TASK_BLOCKING", "0"));
    assert!(stops.contains("BLOCKING=0 that nobody is"), "{stops}");
    let by = "major 2026-12-28 by S12";
    let twice = said("a slip", by, ("TASK_REGRESSES", "S13"));
    assert!(twice.contains("REGRESSES= given, and the title"), "{twice}");
    let twice = said("[regresses: S13] a slip", by, ("TASK_OF", ""));
    assert!(twice.contains("so does the title: give one"), "{twice}");
    let none = said("a slip", "major 2026-12-28 by someone", ("TASK_OF", ""));
    assert!(none.contains("after `by`: `someone` names no"), "{none}");
}

// Would catch: a note under another task asked for a severity it has no field for, and one given there not read.
// Asserts TASK_IS_ITS_OWN_FILE.severity_said.
#[test]
fn a_note_under_another_task_is_not_asked() {
    let (_dir, root) = laid("severity-note");
    let note = |given: &str| {
        let mut env = with(given);
        env.push(("TASK_FOLD_INTO", "T01"));
        by_hand(&root, &["9002", "--bugfix"], "a slip in the hook", &env).stderr
    };
    assert!(!note("").contains("BUGFIX="), "{}", note(""));
    assert!(note("1").contains("BUGFIX= is the first"));
}
