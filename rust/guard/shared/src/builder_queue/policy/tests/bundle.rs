//! 461 T225 (the GM 2026-11-30: "if we find lint errors and then also a runner bug, then I'd expect those to all be fixed in the
//! same task regardless"): the handout names a BUNDLE of up to three small related tasks of one feature, the policy's lead first.

use super::*;

/// 461 T230 and T231's open boxes as filed on 2026-11-30, word for word: two small performance tasks of the sampler and the builder
/// count, filed from the same words of the GM's.
const T230: &str = "- [ ] T230 [perf] [benefit: 10 min/day, GUESS: the builder count's contention calls made by hand] the sampler records host-wide pressure (/proc/pressure/io, cpu, memory: every container on the host) beside this container's own (/sys/fs/cgroup/io.pressure, cpu.pressure, memory.pressure), and make sampler-report shows both and their gap - host well above own is another container's load (the GM 2026-11-30: 'do we have monitoring in place to be aware when other Claude Code sessions are busy on the box doing things which contend for resources ... Is that something that you're able to see or observe even indirectly from within your container? Or is that something that we probably need to have some tooling for, where that tooling needs to happen outside of this container'; measured 2026-11-30 ~05:30Z: io full avg300 host 9.6 vs own 8.5, cpu some avg60 host 11.3 vs own 10.4; processes of other containers are not visible from here)\n";
const T231: &str = "- [ ] T231 [perf] [benefit: 15 min/day, GUESS: throughput kept when another container's work ends] the builder count adjusts itself within a band (461 T159's search settled four): the pool steps down one when host io full avg300 stays over 5% (T159's stop) for 10 min, and back up one when it stays under 3% for 20 min, never past the tiers' builders setting nor under two, each step recorded with its figures like make builders-set (the GM 2026-11-30: 'do we have monitoring in place to be aware when other Claude Code sessions are busy on the box doing things which contend for resources ... Is that something that you're able to see or observe even indirectly from within your container? Or is that something that we probably need to have some tooling for, where that tooling needs to happen outside of this container'; on 2026-11-30 the session stepped from four to three by hand when the GM's other container ran)\n";

const MAKEFILE: &str = "sampler-report: ## the samples\n\t@true\nbuilders-set: ## the count\n\t@true\nbuilder-brief: ## a brief\n\t@true\nbuilder-next: ## the next\n\t@true\n";

/// The world of the policy's tests with `boxes` as 461's tasks.md and the Makefile above.
fn with(tag: &str, boxes: &str) -> (crate::tempdir::TempDir, std::path::PathBuf) {
    let (dir, clone) = world(tag, "");
    answered(&clone);
    put(&clone.join("specs/461-landing-lane/tasks.md"), boxes);
    put(&clone.join("Makefile"), MAKEFILE);
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    (dir, clone)
}

/// The handout's pick, by its name and its command.
fn picked(clone: &std::path::Path, skip: &str) -> (String, String) {
    let r = ranked(clone, "");
    let all: Vec<&Ranked> = r.work.iter().filter(|w| w.work.name() != skip).collect();
    let (_, pick) = handout(&all);
    let pick = pick.unwrap();
    (pick.work.name(), pick.work.command.clone())
}

#[test]
fn the_real_case_t230_and_t231_are_one_builder_s_bundle_its_lead_the_policy_s_pick() {
    let (_dir, clone) = with("bundle-real", &format!("{T230}{T231}"));
    // T231's benefit (15 min/day) ranks it the lead; T230, small and of the same ask, joins it
    assert_eq!(
        picked(&clone, ""),
        (
            "461 T231,T230".to_owned(),
            "make builder-brief T=T231,T230 F=461 KIND=fix JOBS=2".to_owned()
        )
    );
    // the pool-idle Stop names the same bundle, and the member is not named again as work above the queue (462's unestimated
    // performance task, of another feature, is)
    let i = idle_of(crate::builder_queue::idle(&clone, 3)).unwrap();
    let said: Vec<(&str, &str)> = i
        .unlisted
        .iter()
        .map(|u| (u.tasks.as_str(), u.command.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            (
                "461 T231,T230",
                "make builder-brief T=T231,T230 F=461 KIND=fix JOBS=2"
            ),
            ("462 T550", "make builder-brief T=T550 F=462 KIND=fix")
        ]
    );
    // a SCHED_OK ground passing over the lead passes over its bundle: the member is named alone
    assert_eq!(
        picked(&clone, "461 T231"),
        (
            "461 T230".to_owned(),
            "make builder-brief T=T230 F=461 KIND=fix".to_owned()
        )
    );
}

#[test]
fn a_bundle_joins_only_small_tasks_sharing_a_crate_a_script_or_a_suite_and_holds_three() {
    let boxes = "- [ ] T1 [perf] [benefit: 9 min/day, GUESS] a cut in rust/guard/shared/src/builder_queue/policy.rs\n\
                 - [ ] T2 [perf] [benefit: 8 min/day, GUESS] a constant of rust/guard/shared/src/builder_pool.rs\n\
                 - [ ] T3 [perf] [benefit: 7 min/day, GUESS] the gate's rust/gate/crates/task/src/builder_queue.rs, another crate\n\
                 - [ ] T4 [perf] [benefit: 6 min/day, GUESS] two files: rust/guard/shared/src/a.rs and rust/guard/shared/src/b.rs\n\
                 - [ ] T5 [perf] [benefit: 5 min/day, GUESS] a new command, make queue-bundle, in rust/guard/shared/src/c.rs\n\
                 - [ ] T6 [perf] [benefit: 4 min/day, GUESS] its own tests, rust/guard/shared/src/builder_queue/tests.rs\n\
                 - [ ] T7 [perf] [benefit: 3 min/day, GUESS] a fourth of rust/guard/shared/src/e.rs\n";
    let (_dir, clone) = with("bundle-rules", boxes);
    // T1 leads; T2 and T6 share its crate (rust/guard/shared); T3 is another crate, T4 names two files, T5 a new mechanism; T7
    // would be a fourth member, past the brief's three jobs
    assert_eq!(
        picked(&clone, "").1,
        "make builder-brief T=T1,T2,T6 F=461 KIND=fix JOBS=3"
    );
    // past the lead (a SCHED_OK ground), the next small lead gathers its own
    assert_eq!(
        picked(&clone, "461 T1").1,
        "make builder-brief T=T2,T6,T7 F=461 KIND=fix JOBS=3"
    );
    // a lead that is not small (two files) bundles nothing
    let r = ranked(&clone, "");
    let all: Vec<&Ranked> = r
        .work
        .iter()
        .filter(|w| !["461 T1", "461 T2", "461 T3"].contains(&w.work.name().as_str()))
        .collect();
    assert_eq!(
        handout(&all).1.unwrap().work.command,
        "make builder-brief T=T4 F=461 KIND=fix"
    );
}

#[test]
fn a_task_s_touch_points_and_its_size_are_read_from_its_line() {
    let known: std::collections::BTreeSet<String> = ["sampler-report", "builders-set"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let at = |line: &str| super::super::bundle::touches(line, &known);
    let set = |items: &[&str]| -> Option<std::collections::BTreeSet<String>> {
        Some(items.iter().map(|s| (*s).to_owned()).collect())
    };
    // a crate by its directory above src or tests, a suite and a script by their file, a known target by its name
    assert_eq!(
        at("- [ ] T1 fix `rust/gate/crates/task/src/task_add/tests/benefit.rs`."),
        set(&["crate rust/gate/crates/task"])
    );
    assert_eq!(
        at("- [ ] T1 its suite (tests/hooks/test-pool-idle.sh)"),
        set(&["suite tests/hooks/test-pool-idle.sh"])
    );
    assert_eq!(
        at("- [ ] T1 restate scripts/container/builder-brief.md and docs/process/audits/x.md, a doc restatement"),
        set(&["file docs/process/audits/x.md", "script scripts/container/builder-brief.md"])
    );
    assert_eq!(
        at("- [ ] T1 make sampler-report says it; make sure of it"),
        set(&["make sampler-report"])
    );
    // a GM quotation of 40 characters or more is the ask a task was filed from; a short one is not
    assert_eq!(
        at("- [ ] T1 (the GM 2026-11-30: \"if we find lint errors and then also a runner bug\")"),
        set(&["ask if we find lint errors and then also a runner bug"])
    );
    assert_eq!(at("- [ ] T1 (the GM 2026-11-30: 'yes please')"), set(&[]));
    // curly quotes too; no quotation after the colon, or nothing after it, is no ask; a rust/ path outside a crate is a file
    assert_eq!(
        at("- [ ] T1 (the GM 2026-11-30: \u{201c}if we find lint errors and then also a runner bug\u{201d})"),
        set(&["ask if we find lint errors and then also a runner bug"])
    );
    assert_eq!(at("- [ ] T1 the GM 2026-11-30: no quotation"), set(&[]));
    assert_eq!(at("- [ ] T1 as the GM said: "), set(&[]));
    assert_eq!(
        at("- [ ] T1 rust/Cargo.toml"),
        set(&["file rust/Cargo.toml"])
    );
    // not small: two files, two targets, a new mechanism
    assert_eq!(at("- [ ] T1 rust/a/src/x.rs and rust/a/src/y.rs"), None);
    assert_eq!(
        at("- [ ] T1 make sampler-report and make builders-set"),
        None
    );
    assert_eq!(at("- [ ] T1 a new guard in rust/a/src/x.rs"), None);
    // a path's closing punctuation and a target's are not the name
    assert_eq!(
        at("- [ ] T1 (make builders-set)."),
        set(&["make builders-set"])
    );
}
