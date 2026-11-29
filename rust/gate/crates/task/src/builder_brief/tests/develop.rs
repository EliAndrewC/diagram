//! AT `staged` THE BRIEF READS `develop` (464 T61; the GM 2026-11-29, evening): a tree starts at `develop`, so a task the clone
//! filed that `develop` does not hold yet is refused as not yet promoted, naming `make file-staged` and the correctness tier; once
//! `develop` holds it, it is briefed.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{env, pool_of, run, words, world, TASKS};

const DEVELOP: &str = "refs/heads/develop";

#[test]
fn at_staged_a_task_is_briefed_from_develop_s_tasks_and_a_filing_develop_lacks_is_refused() {
    let (dir, root) = world("brief-develop");
    let mut e = env(&dir);
    e.staged = true;
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let filed = format!("{TASKS}- [ ] T50 filed in the clone\n      research: rendering\n");
    put(&root, "specs/9001-x/tasks.md", &filed);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stdout
    );
    assert!(said.stderr.contains("builder-brief: refused - T50 is filed in the clone but specs/9001-x/tasks.md on refs/heads/develop has no T50 yet"), "{}", said.stderr);
    assert!(
        said.stderr.contains("make file-staged MSG=\"<subject>\"")
            && said.stderr.contains("make lane-start"),
        "{}",
        said.stderr
    );
    // a task in neither is the plain refusal
    let said = run(&words(&["T51", "9001", "fix"]), &root, &e, "");
    assert!(
        said.stderr
            .contains("specs/9001-x/tasks.md has no task T51 (make task-add"),
        "{}",
        said.stderr
    );
    assert!(pool_of(&root).is_empty());
    // promoted: develop holds it, and it is briefed
    git(&root, &["commit", "-qam", "T50 filed"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
}
