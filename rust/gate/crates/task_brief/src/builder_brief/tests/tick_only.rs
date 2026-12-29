// A task that only ticks others is refused a brief, however it is asked for, since a pool tree may not run `make tick`: the session's
// own command is printed. It would catch a pool tree handed out for work its builder is then refused.

use karo_gate_core::ci::fixtures::{git, task_files};
use karo_lane_facts::builder_brief::stands;

use super::{env, pool_of, run, words, world};

const TASKS: &str = "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n- [ ] T02 [tick] 477 T421, its work on main\n- [ ] T03 the queue counts the owed ticks twice\n- [ ] T04 tick T05 (waits: T01)\n";

// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_only_task_is_refused_a_brief_with_the_session_s_make_tick() {
    let (dir, root) = world("brief-tick-only");
    task_files(&root.join("specs/open/features/9001-x"), TASKS);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "ticks"]);
    karo_gate_task_tree::world::develops(&root);
    let e = env(&dir);
    let tick = |t: &str| karo_queue::builder_queue::policy::tick_command("9001", &[t.to_owned()]);
    // of any kind, and ahead of its own wait, which clears nothing for a brief
    for (t, kind) in [("T02", "fix"), ("T02", "build-half"), ("T04", "fix")] {
        let r = run(&words(&[t, "9001", kind]), &root, &e, "");
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{t} {kind}");
        assert_eq!(r.stderr, format!("builder-brief: refused - {t} only ticks other tasks, and make tick is refused in a builder's tree. Run it yourself:\n  {}\nIf the line is misread and names other work: SIZING_OK=\"<reason, two words or more>\"\n", tick(t)));
        assert!(stands(r.stderr.lines().next().unwrap()));
    }
    // a bundle's other tasks are briefed without it
    let r = run(&words(&["T01,T02", "9001", "fix"]), &root, &e, "");
    assert_eq!(r.code, 2);
    let said = format!("T02 only ticks other tasks, and make tick is refused in a builder's tree. Run it yourself:\n  {}\nThe rest is briefed without it:\n  make builder-brief T=T01 F=9001 KIND=fix\n", tick("T02"));
    assert!(r.stderr.contains(&said), "{}", r.stderr);
    // one word is no reason
    let short = run(&words(&["T03", "9001", "fix"]), &root, &e, "misread");
    assert_eq!(short.code, 2);
    assert!(pool_of(&root).is_empty());
    // a line that only names owed ticks is briefed on the escape, and said so
    let ok = run(
        &words(&["T03", "9001", "fix"]),
        &root,
        &e,
        "it repairs the queue's count",
    );
    assert_eq!(ok.code, 0, "{}", ok.stderr);
    assert!(ok.stderr.contains("builder-brief: T03 reads as a tick of other tasks; briefed on SIZING_OK: it repairs the queue's count\n"), "{}", ok.stderr);
}
