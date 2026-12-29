// THE COORDINATOR'S FILING, THEN `make file-staged`. `make task-add` in the coordinator's tree first rolls over a plan.md the
// stub would carry past the md-size bar (`plan_parts::write_room`, which stages plan.md and its parts), then writes its box and stub, and
// commits them alone (`review::at_once::filed`). The next `make file-staged COMMITTED=1` files clean: were the rolled plan.md left staged
// without the stub, the filing door would refuse it as unfinished work in the clone.

use std::fmt::Write as _;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_gate_land_filing::file_staged::{file_beside, file_from};
use karo_gate_task_add::task_add::wrote::{Moved, Wrote};
use karo_records::features::archive::{plan_parts, MD_BOUND};

use super::{World, DEVELOP, SPEC, STAGING};

// The file of the open task `id`, titled `title`.
fn task(id: &str, title: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\ntype: Lane\nkind: local/tooling\nresearch: rendering\n---\n\nWhy.\n"
    )
}

const STUB: &str = "### T09 (<why: the finding>)\n\nits stub, long as a real one is\n";

#[test]
fn a_filing_that_rolls_the_plan_over_then_a_file_staged_files_clean() {
    let w = World::new("flow-filing-rolled");
    let c = &w.coordinator;
    let d = c.join(SPEC);
    // a plan within the bar that a stub's room carries past it, its sections of tasks with no open file
    let mut plan = "# Plan - feature 900\n\n## Task sections\n\n".to_owned();
    for n in 11..=18 {
        write!(
            plan,
            "### T{n} (a finding)\n\n- **Approach**: {}\n\n",
            "word ".repeat(440)
        )
        .unwrap();
    }
    assert!(plan.len() < MD_BOUND && plan.len() + 3_000 > MD_BOUND);
    put(c, &format!("{SPEC}/plan.md"), &plan);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "900: its plan"]);
    w.answered();
    // the filing: the roll-over (staged by it), then its file, the stub in it
    let parts = plan_parts::write_room(&d, 3_000).unwrap();
    assert!(!parts.is_empty());
    let rolled = std::fs::read_to_string(d.join("plan.md")).unwrap();
    let mut moved = vec![Moved {
        path: d.join("plan.md"),
        before: Some(plan),
        after: Some(rolled),
    }];
    for p in &parts {
        moved.push(Moved {
            path: d.join(p),
            before: None,
            after: Some(std::fs::read_to_string(d.join(p)).unwrap()),
        });
    }
    karo_gate_core::ci::fixtures::tasks(c, SPEC, &["T09 a finding"]);
    let file = karo_gate_core::ci::fixtures::task_file(SPEC, "T09");
    let own = c.join(&file);
    let filed = std::fs::read_to_string(&own).unwrap();
    std::fs::write(&own, format!("{filed}\n{STUB}")).unwrap();
    moved.push(Moved {
        before: None,
        after: Some(std::fs::read_to_string(&own).unwrap()),
        path: own,
    });
    let wrote = Wrote { moved };
    let kept = Reply {
        stdout: "task-add: T09 filed in specs/open/features/900-flow/tasks/F900.T09.md\n"
            .to_owned(),
        stderr: String::new(),
        code: 0,
    };
    // its own door a stand-in: the filing below is the next `make file-staged COMMITTED=1`'s, run for real
    let gate = w.root.parent().unwrap().join("gate.sh");
    karo_gate_core::write_executable(&gate, "#!/bin/sh\nexit 0\n");
    let said = crate::review::at_once::filed(c, (kept, wrote), true, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(git(c, &["diff", "--cached", "--name-only"]), "");
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let tip = w.tip(STAGING);
    let filed = git(&w.root, &["show", &format!("{tip}:{file}")]);
    assert!(filed.contains("### T09 (<why: the finding>)"), "{filed}");
}

// A CLOSE-OUT'S FIX ROUND FILED, THEN BRIEFED AT `develop`. Its task's file is one an ident's own files name, so the filing's door commits
// that ident's `refs.json` regenerated beside it. The task stands on `develop` all the same, where the round's tree starts: on `staging` alone,
// its brief would be refused.
#[test]
fn a_fix_round_s_filing_whose_door_regenerates_refs_stands_on_develop() {
    let w = World::new("flow-filing-refs");
    let c = &w.coordinator;
    let by = karo_lane::tiers::By {
        why: "the flow test starts trees at develop",
        who: "t",
        utc: "2026-12-18T00:00:00Z",
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    put(c, "docs/process/HELD_RULE/CLAUDE.md", "the summary\n");
    // its why.md names the task's file, which moves its `names`
    let words = format!("{SPEC}/tasks/F900.T09.md");
    let why = format!("His words: {words}.\n");
    put(c, "docs/process/HELD_RULE/why.md", &why);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "the ident"]);
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &git(c, &["rev-parse", "HEAD"])]);
    }
    put(c, &words, &task("F900.T09", "HELD_RULE fix round of T01"));
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "T09 filed"]);
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stdout.contains("HELD_RULE/refs.json regenerated"),
        "{}",
        said.stdout
    );
    let on = w.tasks_at(DEVELOP);
    assert!(on.contains("HELD_RULE fix round of T01"), "{on}");
    // and develop's own list names the file filed, or a landing of develop would be refused for it
    let list = format!("{DEVELOP}:docs/process/HELD_RULE/refs.json");
    let list = git(&w.root, &["show", &list]);
    assert!(list.contains(&words), "{list}");
}

// A CLOSE-OUT'S RECORD FILED BESIDE CODE'S OWN FILES, THEN ITS TICK ALONE. The record waits on `staging` for the promotion, so the tick
// goes the same way: `develop` never holds a ticked task whose record it lacks, which the plan gate would refuse in a snapshot.
#[test]
fn a_tick_filed_after_its_record_waited_stands_on_staging_alone() {
    let w = World::new("flow-filing-record");
    let c = &w.coordinator;
    let by = karo_lane::tiers::By {
        why: "the flow test starts trees at develop",
        who: "t",
        utc: "2026-12-18T00:00:00Z",
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    karo_gate_core::ci::fixtures::tasks(c, SPEC, &["T09 a close-out"]);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "T09 open"]);
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &git(c, &["rev-parse", "HEAD"])]);
    }
    let file = |files: &[(&str, &str)]| {
        for (path, text) in files {
            put(c, path, text);
        }
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", "the close-out's step"]);
        let said = karo_gate_land_filing::file_staged::file_committed(c, None);
        assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
        said.stdout
    };
    let row = "{\"tasks\": {\"T09\": {\"verdict\": \"CLEAR\", \"as\": \"procedure\"}}}\n";
    karo_records::features::testkit::review(&c.join(SPEC), row);
    let said = file(&[("docs/process/claims-index.json", "{}\n")]);
    assert!(said.contains("not put onto develop at once"), "{said}");
    karo_gate_core::ci::fixtures::tick(c, SPEC, &["T09"]);
    let said = file(&[]);
    let taken = format!("it takes away {SPEC}/tasks/F900.T09.md");
    assert!(said.contains(&taken), "{said}");
    assert!(w.ticked_at(STAGING, "T09"));
    let tasks = w.tasks_at(DEVELOP);
    assert!(tasks.contains("- [ ] T09") && !tasks.contains("- [x] T09"));
}

// A TASK WITHDRAWN AS ALREADY BUILT, THEN ANOTHER LINE FILED. The withdrawal, a hand-in onto `staging`, ticks the box and takes out its
// unfilled stub; the next filing archives the box. `develop` takes neither until the promotion, then both: the tick beside the stub it
// still held would have the plan gate refuse the batch.
#[test]
fn a_withdrawal_s_tick_filed_by_the_next_filing_reaches_develop_with_its_stub_s_removal() {
    let w = World::new("flow-filing-withdrawn");
    let c = &w.coordinator;
    let by = karo_lane::tiers::By {
        why: "the flow test starts trees at develop",
        who: "t",
        utc: "2026-12-18T00:00:00Z",
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    let plan_md = format!("{SPEC}/plan.md");
    let plan = std::fs::read_to_string(c.join(&plan_md)).unwrap();
    // a tooling task's stub, its own four questions (S1103), with the Speed-up list that PERF=1 writes after it (S1528)
    let line = "T09 [perf] [kind: local/tooling] cite a rule";
    let speed = "\n### {T} Questions: Speed-up, other work (its page)\n\n1. **Does anything wait?**\n   - **Answer**: <one or two sentences naming what you saw>\n";
    let stub = karo_gate_plan::plan::template::section_for(line) + speed;
    let stub = stub.replace("{T}", "T09");
    let commit = |files: &[(&str, &str)], msg: &str| {
        for (path, text) in files {
            put(c, path, text);
        }
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", msg]);
        git(c, &["rev-parse", "HEAD"])
    };
    karo_gate_core::ci::fixtures::tasks(c, SPEC, &[line]);
    let stubbed = format!("{plan}\n{stub}");
    let start = commit(&[(&plan_md, &stubbed)], "T09 filed");
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &start]);
    }
    // what `make builder-done ALREADY_BUILT=` commits onto `staging`, the coordinator's tree moved there
    karo_gate_core::ci::fixtures::tick(c, SPEC, &["T09"]);
    let built = commit(&[(&plan_md, &plan)], "withdrawn as already built: 900 T09");
    git(&w.root, &["update-ref", STAGING, &built]);
    // the next filing
    karo_gate_core::ci::fixtures::tasks(c, SPEC, &["T10 filed"]);
    commit(&[], "T10 filed");
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(w.ticked_at(STAGING, "T09"), "{}", w.tasks_at(STAGING));
    let held = |rev: &str| {
        let plan = git(&w.root, &["show", &format!("{rev}:{plan_md}")]);
        (w.ticked_at(rev, "T09"), plan.contains("### T09"))
    };
    assert_eq!(held(DEVELOP), (false, true), "{}", said.stdout);
    // the filing after it only adds a task's file, which stands on `develop` at once, the box and its stub there as they were
    let own = format!("{SPEC}/tasks/F900.T11.md");
    commit(&[(&own, &task("F900.T11", "eleven"))], "T11 filed");
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let on = w.tasks_at(DEVELOP);
    assert!(on.contains("eleven"), "{}\n{on}", said.stdout);
    assert_eq!(held(DEVELOP), (false, true), "{}", said.stdout);
    assert!(w.promote());
    assert_eq!(held(DEVELOP), (true, false));
}

// A MEASUREMENT FILED WITH NO ENTRY, THEN WITH ONE. The filing is refused before `staging` moves, since on `staging` it would be promoted
// and stop a whole batch at the landing's first pass; the entry filed beside it, it goes through.
#[test]
fn a_measurement_no_entry_names_never_reaches_staging() {
    let w = World::new("flow-filing-register");
    let c = &w.coordinator;
    let figures = "docs/process/NO_POLLING/measurements/2026-12-18/trials/results.md";
    let commit = |path: &str, text: &str| {
        put(c, path, text);
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", "the trials"]);
        w.answered();
        karo_gate_land_filing::file_staged::file_committed(c, None)
    };
    let tip = w.tip(STAGING);
    let said = commit(figures, "48.2 min\n");
    assert_eq!(said.code, 1, "{}\n{}", said.stdout, said.stderr);
    assert_eq!(w.tip(STAGING), tip);
    let said = commit(
        "docs/process/process-decisions.md",
        &format!("The trials: adopted ({figures}).\n"),
    );
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let on = git(&w.root, &["show", &format!("{STAGING}:{figures}")]);
    assert_eq!(on, "48.2 min");
}

// The launcher and what it sources, as the repository holds them.
const LAUNCHER: &str = include_str!("../../../../../../../scripts/gates/karo-gate.sh");
const LIBS: &[(&str, &str)] = &[
    (
        "scripts/hooks/lib/tool-source.sh",
        include_str!("../../../../../../../scripts/hooks/lib/tool-source.sh"),
    ),
    (
        "scripts/hooks/lib/tool-refresh.sh",
        include_str!("../../../../../../../scripts/hooks/lib/tool-refresh.sh"),
    ),
    (
        "scripts/hooks/lib/tool-command.sh",
        include_str!("../../../../../../../scripts/hooks/lib/tool-command.sh"),
    ),
    (
        "scripts/hooks/lib/lld-path.sh",
        include_str!("../../../../../../../scripts/hooks/lib/lld-path.sh"),
    ),
    (
        "scripts/hooks/lib/build-slot.sh",
        include_str!("../../../../../../../scripts/hooks/lib/build-slot.sh"),
    ),
    (
        "scripts/hooks/lib/build-slot-pool.sh",
        include_str!("../../../../../../../scripts/hooks/lib/build-slot-pool.sh"),
    ),
    (
        "scripts/hooks/lib/tool-store.sh",
        include_str!("../../../../../../../scripts/hooks/lib/tool-store.sh"),
    ),
];

// A MERGE UNDER `staging` WHOSE TWO SIDES BOTH CHANGE A KEYED FILE STARTS NO CARGO. git runs the file's merge driver, the launcher,
// in a scratch tree, which has no build: asked for one there, cargo would build the whole gate, so the build that started the merge does it. The merge
// is that of a change put onto `develop` (`make develop-fix`) with a `staging` further on.
// The launcher stands beside the world's stand-in, under a name of its own, and its cargo is a fake that says it was called.
#[test]
fn a_merge_under_staging_of_a_keyed_file_compiles_nothing() {
    let w = World::new("flow-filing-merge");
    let c = &w.coordinator;
    let by = karo_lane::tiers::By {
        why: "the flow test starts trees at develop",
        who: "t",
        utc: "2026-12-19T00:00:00Z",
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    let out = w.root.with_file_name("tools");
    let at = |name: &str| out.join(name).to_string_lossy().into_owned();
    std::fs::create_dir_all(out.join("started")).unwrap();
    karo_gate_core::write_executable(
        &out.join("started/karo-gate"),
        &format!(
            "#!/bin/sh\necho \"$2\" >> '{}'\necho '{{\"tasks\": {{}}}}' > \"$4\"\n",
            at("merged")
        ),
    );
    karo_gate_core::write_executable(
        &out.join("cargo"),
        &format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 101\n", at("called")),
    );
    let launcher = "scripts/gates/launcher.sh";
    for &(path, text) in LIBS {
        put(c, path, text);
    }
    karo_gate_core::write_executable(&c.join(launcher), LAUNCHER);
    let record = "docs/process/claims-index.json";
    put(c, ".gitattributes", &format!("{record} merge=keyed\n"));
    let driver = format!(
        "KARO_GATE_STALE_OK=1 KARO_GATE_STARTED='{}' KARO_GATE_CARGO='{}' KARO_GATE_TARGET='{}' {launcher} land --merge-keyed %O %A %B %P",
        at("started/karo-gate"),
        at("cargo"),
        at("target")
    );
    git(&w.root, &["config", "merge.keyed.driver", driver.as_str()]);
    let commit = |row: &str| {
        put(c, record, &format!("{{\"tasks\": {{{row}}}}}\n"));
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", "a claim checked"]);
        git(c, &["rev-parse", "HEAD"])
    };
    let base = commit("");
    // `staging` holds a row the change lacks, and the change adds one, so the merge has two sides of the file
    let staged = commit("\"T08\": {\"verdict\": \"CLEAR\"}");
    git(&w.root, &["update-ref", STAGING, &staged]);
    git(&w.root, &["update-ref", DEVELOP, &base]);
    git(c, &["checkout", "-q", "--detach", &base]);
    let change = commit("\"T09\": {\"verdict\": \"CLEAR\"}");
    let aside = karo_gate_land_base::scratch_tree::standing(c, &change).unwrap();
    let put = karo_gate_land_filing::fast_track::put(aside.at(), &base, &change, &change);
    assert!(!out.join("called").exists(), "{put:?}");
    assert!(put.is_ok(), "{put:?}");
    let merged = std::fs::read_to_string(out.join("merged")).unwrap_or_default();
    assert!(merged.contains("--merge-keyed"), "{put:?}");
}

// A TASK TICKED IN A FEATURE WITH NO PLAN REVIEW, FILED: `staging` holds the feature back and `develop` never takes the tick, where the
// plan gate would refuse every batch after it. The same task withdrawn, which decides nothing, reaches
// `staging` at once and `develop` by the promotion.
#[test]
fn a_tick_with_no_plan_review_reaches_neither_branch_and_a_withdrawal_reaches_both_by_the_promotion(
) {
    let w = World::new("flow-filing-no-review");
    let c = &w.coordinator;
    let by = || karo_lane::tiers::By {
        why: "the flow test asks each builder's plan review",
        who: "t",
        utc: "2026-12-23T00:00:00Z",
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    karo_lane::tiers::set(&clone, karo_lane_facts::knobs::REVIEW_TIER, "builder", by()).unwrap();
    let file = || {
        git(c, &["add", "-A"]);
        git(c, &["commit", "-qm", "T02 closed"]);
        w.answered();
        let said = karo_gate_land_filing::file_staged::file_committed(c, None);
        assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
        said.stdout
    };
    karo_gate_core::ci::fixtures::tick(c, SPEC, &["T02"]);
    let said = file();
    assert!(
        said.contains("the plan gate refuses it: no plan review recorded"),
        "{said}"
    );
    for branch in [STAGING, DEVELOP] {
        assert!(!w.ticked_at(branch, "T02"), "{branch}");
    }
    let closed = c.join(format!("{SPEC}/tasks/closed/F900.T02.md"));
    let why = "2026-12-23: measured elsewhere";
    karo_records::features::task_view::set_field(&closed, "withdrawn", why).unwrap();
    file();
    assert!(!w.ticked_at(DEVELOP, "T02"));
    assert!(w.promote());
    for branch in [STAGING, DEVELOP] {
        assert!(
            w.tasks_at(branch).contains("Withdrawn 2026-12-23"),
            "{branch}"
        );
    }
}

// S1543's hand-in put an audit entry with three fields missing on `staging`, and every other tree's filing past specs/ was refused until
// a hand mended it. Catches a filing stopped by an entry a hand-in left faulty there, one that does not tell of it, and one that edits
// it and leaves it faulty let through.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.filing_asked.
#[test]
fn a_faulty_audit_entry_a_hand_in_left_stops_no_other_trees_filing_and_is_told() {
    let w = World::new("flow-filing-register");
    let entry = "docs/process/audits/task-time.md";
    let faulty = "---\nkind: adopted\ntitle: t\nfor: f\nmeasured: 2026-12-25\nmeasurement: m\ncommand: c\nfalsifier: f\ncost: c\n---\nWhy.\n";
    put(&w.tree, entry, faulty);
    super::handed(&w.hand_in());
    let c = &w.coordinator;
    git(c, &["checkout", "-q", "--detach", STAGING]);
    let home = w.home();
    let file = |path: &str, text: &str| {
        put(c, path, text);
        let files = [path.to_owned()];
        let home = home.to_string_lossy();
        karo_gate_land_filing::file_staged::file_from_home(c, &home, "a filing", &files, None)
    };
    let said = file("docs/records/other.md", "another tree's\n");
    assert_eq!(said.code, 0, "{}", said.stderr);
    for field in ["threshold", "last-audited", "cadence-days"] {
        let line = format!("told, not refused - {entry}: `{field}:` is missing or empty");
        assert!(said.stdout.contains(&line), "{field}: {}", said.stdout);
    }
    let tip = w.tip(STAGING);
    let at = format!("{STAGING}:docs/records/other.md");
    assert_eq!(git(&w.root, &["show", &at]), "another tree's");
    let said = file(entry, &faulty.replace("cost: c", "cost: d"));
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("`threshold:` is missing"));
    assert_eq!(w.tip(STAGING), tip);
}

// A FIND FILED FROM A RELEASED POOL TREE UNDER A FEATURE WHOSE SPEC NO ONE HAS REVIEWED (S2585): the door holds it back, and the tree's
// next handout drops the commit, so the door ends red. It said the clone kept it and ended green, and `make task-add` said it was filed.
// The same commit in the coordinator's tree is kept there, and its filing is good.
#[test]
fn a_find_held_back_from_a_pool_tree_ends_red_and_from_the_coordinator_s_is_kept() {
    let w = World::new("flow-filing-held");
    let draft = "specs/open/features/901-next";
    let spec = "# Feature 901\n\n**Status**: Draft\n**Affects**: tooling\n";
    let find = format!("{draft}/tasks/F901.T01.md");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.tree, &format!("{draft}/spec.md"), spec);
    put(&w.tree, &find, &task("F901.T01", "a find"));
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "F901.T01 filed"]);
    let mine = git(&w.tree, &["rev-parse", "HEAD"]);
    let said = file_from(&w.tree, "HEAD");
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains(draft), "{}", said.stderr);
    let on = git(&w.root, &["ls-tree", "--name-only", STAGING, "--", &find]);
    assert_eq!(on, "");
    git(&w.coordinator, &["merge", "-q", &mine]);
    let head = git(&w.coordinator, &["rev-parse", "HEAD"]);
    let said = file_beside(&w.coordinator, &head);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("The clone keeps it"),
        "{}",
        said.stdout
    );
}
