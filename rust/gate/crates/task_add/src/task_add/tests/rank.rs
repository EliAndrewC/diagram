// `make task-add` asks a filing where the scheduling policy ranks it, since one that says nothing would be ranked as plain work. A
// KIND=speed/ box is written `[perf]`, so its benefit is asked, and is asked whether it is [blocking] (BLOCKING=1 or 0). A fix -
// KIND=local/ or BUGFIX=1 - is asked whether it is [blocking], [perf] or neither (BLOCKING=0). One that says none is refused,
// nothing written.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};

const ASK: &str = "a speed or fix filing says where the scheduling policy ranks it (501 T23";

// A filing's variables, each with its value.
type Env<'a> = &'a [(&'a str, &'a str)];

// The filing world: feature 9001 with one ticked box, its `make task-add` (its kind asked) and its tasks.md's text.
fn world(
    name: &str,
) -> (
    l7r_gate_task_tree::told::Told,
    impl Fn(&[&str], &str, Env<'_>) -> crate::Reply,
    impl Fn() -> String,
) {
    let (dir, root) = quick_repo(name);
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    super::own_file::put_lists(&root);
    landed(&root);
    let at = root.clone();
    let add = move |w: &[&str], title: &str, env: &[(&str, &str)]| {
        super::cli_no_priority(&words(w), &at, title, &env_of(env))
    };
    let tasks = move || super::listed(&root);
    (dir, add, tasks)
}

// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_speed_or_fix_filing_that_says_no_rank_is_refused() {
    let (_dir, add, tasks) = world("task-add-rank-refused");
    let ask = ASK;
    // a local fix, a [bugfix] and a speed filing answering nothing, and a speed filing whose PERF=1 answers no blocking: refused,
    // nothing written, the answers named
    for (w, title, kind) in [
        (&["9001"][..], "the gate refuses", "local/tooling"),
        (
            &["9001"][..],
            "[bugfix] the gate refuses",
            "mechanism/tooling",
        ),
        (&["9001"][..], "a faster loop", "speed/tooling"),
        (
            &["9001", "--performance"][..],
            "a slow gate",
            "speed/tooling",
        ),
    ] {
        let r = add(
            w,
            title,
            &[("TASK_KIND", kind), ("TASK_BENEFIT", "9 min/day, GUESS")],
        );
        assert_eq!(r.code, 2, "{}", r.stderr);
        assert!(r.stderr.contains(ask), "{}", r.stderr);
        for answer in [
            "BLOCKING=1 where it stops or cripples",
            "PERF=1 with BENEFIT=",
            "else BLOCKING=0",
        ] {
            assert!(r.stderr.contains(answer), "{}", r.stderr);
        }
        assert!(!tasks().contains("T02"), "{}", tasks());
    }
}

// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_speed_filing_not_blocking_is_perf_and_asked_its_benefit() {
    let (_dir, add, tasks) = world("task-add-rank-speed");
    let speed = [("TASK_KIND", "speed/tooling"), ("TASK_BLOCKING", "0")];
    // with no benefit: [perf] by its kind, so the benefit is asked
    let r = add(&["9001"], "a faster loop", &speed);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("a performance task carries its expected benefit"),
        "{}",
        r.stderr
    );
    // with it: written [perf], its benefit beside
    let env: Vec<(&str, &str)> = speed
        .into_iter()
        .chain([("TASK_BENEFIT", "5 min/day, GUESS")])
        .collect();
    let r = add(&["9001"], "a faster loop", &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let text = tasks();
    let line = text.lines().find(|l| l.starts_with("- [ ] T02 ")).unwrap();
    assert!(
        line.starts_with("- [ ] T02 [perf]") && line.contains("[benefit: 5 min/day, GUESS]"),
        "{line}"
    );
}

// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn each_answer_files_and_another_kind_is_asked_nothing() {
    let (_dir, add, tasks) = world("task-add-rank-filed");
    // BLOCKING=0 as it is (T02), a [blocking] title (T03), PERF=1 with its benefit (T04), a blocking speed filing [blocking] and
    // [perf] (T05), a filing of another kind asked nothing (T06)
    let filings: [(&[&str], &str, Env<'_>); 5] = [
        (
            &["9001"],
            "the gate refuses",
            &[("TASK_KIND", "local/tooling"), ("TASK_BLOCKING", "0")],
        ),
        (
            &["9001", "--blocking"],
            "the lane stops",
            &[("TASK_KIND", "local/tooling")],
        ),
        (
            &["9001", "--performance"],
            "the slow check",
            &[
                ("TASK_KIND", "local/tooling"),
                ("TASK_BENEFIT", "3 min/day, GUESS"),
            ],
        ),
        (
            &["9001", "--blocking"],
            "the gate stalls every landing",
            &[
                ("TASK_KIND", "speed/tooling"),
                ("TASK_BENEFIT", "60 min/day, GUESS"),
            ],
        ),
        (
            &["9001"],
            "a new check",
            &[("TASK_KIND", "mechanism/tooling")],
        ),
    ];
    for (w, title, env) in filings {
        let r = add(w, title, env);
        assert_eq!(r.code, 0, "{title}: {}", r.stderr);
    }
    let text = tasks();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("- [ ] T"))
        .map(|l| &l[6..])
        .collect();
    assert_eq!(lines.len(), 5, "{text}");
    assert!(
        lines[0].starts_with(
            "T02 [kind: local/tooling] [rule: none: a test's own task] the gate refuses"
        ),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with("T03 [blocking]") && !lines[1].contains("[perf]"),
        "{lines:?}"
    );
    assert!(
        lines[3].starts_with("T05 ")
            && lines[3].contains("[blocking]")
            && lines[3].contains("[perf]"),
        "{lines:?}"
    );
    assert!(
        lines[4].starts_with("T06 ") && !lines[4].contains("[perf]"),
        "{lines:?}"
    );
}
