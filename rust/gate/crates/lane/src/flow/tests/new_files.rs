// FILINGS MADE SIDE BY SIDE: a new feature, a new standalone task and a new task of a feature that stands, each pair filed by `make
// file-staged`'s own code from two trees that stand at one commit. Both are on `develop` before any promotion, two new files' commits,
// with `staging` a hand-in ahead; and the promotion after them meets no conflict.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_filing::file_staged::file_committed;
use std::path::{Path, PathBuf};

use super::{handed, World, DEVELOP, SPEC, STAGING, WORK};

type Files = Vec<(String, String)>;

// A world where trees start at `develop`, with a second tree beside the coordinator's that files as it does (`make paperwork-tree`).
fn two_trees(tag: &str) -> (World, PathBuf) {
    let w = World::new(tag);
    let by = l7r_lane::tiers::By {
        why: "the flow test starts trees at develop",
        who: "t",
        utc: "2026-12-25T00:00:00Z",
    };
    let clone = l7r_lane_facts::knobs::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::START_BASE, "develop", by).unwrap();
    let other = w.root.join(l7r_text::layout::WORKTREES).join("paperwork-t");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    l7r_gate_task_base::paperwork_tree::mark(&other, "t", "2026-12-25T00:00:00Z").unwrap();
    (w, other)
}

fn task(id: &str) -> String {
    format!("---\nid: {id}\ntitle: filed\ntype: Lane\nkind: local/tooling\nresearch: rendering\n---\n\nWhy.\n")
}

// The `n`th filing of a kind: a new feature, a new standalone task, a new task of feature 900.
fn filing(kind: &str, n: usize) -> Files {
    let one = |path: String, text: String| vec![(path, text)];
    match kind {
        "feature" => ["spec.md", "request.md", "tasks.md", "plan.md"]
            .map(|f| {
                let text = match f {
                    "spec.md" => super::SPEC_MD.replace("900", &format!("9{n}")).replace(
                        "tooling\n",
                        "tooling\n**Approved**: the GM, 2026-12-25, \"yes, file it now\"\n",
                    ),
                    _ => format!("# 9{n}\n"),
                };
                (format!("specs/open/features/9{n}-new/{f}"), text)
            })
            .to_vec(),
        "standalone" => one(
            format!("specs/open/standalone-tasks/S{n}.md"),
            task(&format!("S{n}")),
        ),
        _ => one(
            format!("{SPEC}/tasks/F900.T{n}.md"),
            task(&format!("F900.T{n}")),
        ),
    }
}

// `files` committed in `tree` on `at`.
fn committed(tree: &Path, at: &str, files: &Files) {
    git(tree, &["checkout", "-q", "--detach", at]);
    for (path, text) in files {
        put(tree, path, text);
        git(tree, &["add", path]);
    }
    git(tree, &["commit", "-qm", "a filing"]);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
#[test]
fn each_pair_of_filings_side_by_side_is_on_develop_at_once_and_the_promotion_meets_no_conflict() {
    let (w, other) = two_trees("flow-new-files");
    handed(&w.hand_in());
    let pairs = [
        ("feature", "feature"),
        ("feature", "standalone"),
        ("feature", "task"),
        ("standalone", "standalone"),
        ("standalone", "task"),
        ("task", "task"),
    ];
    let mut all = Files::new();
    for (i, (a, b)) in pairs.into_iter().enumerate() {
        let start = w.tip(DEVELOP);
        let files = [filing(a, 10 + 2 * i), filing(b, 11 + 2 * i)];
        committed(&w.coordinator, &start, &files[0]);
        committed(&other, &start, &files[1]);
        // every other pair at the same moment: the second filed whole before the first has moved `staging`
        let went = std::cell::Cell::new(false);
        let second = || {
            // the first's swap, lost to it, is made again
            if went.replace(true) {
                return;
            }
            let said = file_committed(&other, None);
            assert!(
                said.stdout.contains("so put onto develop at once"),
                "{b}: {said:?}"
            );
        };
        let said = file_committed(&w.coordinator, (i % 2 == 0).then_some(&second as &dyn Fn()));
        assert!(
            said.stdout.contains("so put onto develop at once"),
            "{a}: {said:?}"
        );
        second();
        let mut want: Vec<String> = files
            .iter()
            .flatten()
            .map(|(p, _)| format!("A\t{p}"))
            .collect();
        want.sort();
        let got = git(
            &w.root,
            &["diff", "--no-renames", "--name-status", &start, DEVELOP],
        );
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{a} beside {b}");
        all.extend(files.into_iter().flatten());
    }
    // one promotion over the twelve filings and the hand-in
    assert!(w.promote());
    assert_eq!(git(&w.root, &["diff", "--name-only", DEVELOP, STAGING]), "");
    for (path, text) in &all {
        let on = git(&w.root, &["show", &format!("{DEVELOP}:{path}")]);
        assert_eq!(on, text.trim_end());
    }
    assert_eq!(
        git(&w.root, &["show", &format!("{DEVELOP}:{WORK}")]),
        "the flow's work"
    );
}

// A CHANGE OF WHAT STANDS: a spec, a plan and a task's own file, each on `develop` as it is filed, no promotion between.
// Asserts FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once.
#[test]
fn a_changed_spec_plan_and_task_each_reach_develop_as_they_are_filed() {
    let (w, _) = two_trees("flow-changed-files");
    let own = format!("{SPEC}/tasks/F900.T10.md");
    committed(&w.coordinator, DEVELOP, &filing("task", 10));
    let said = file_committed(&w.coordinator, None);
    assert!(
        said.stdout.contains("so put onto develop at once"),
        "{said:?}"
    );
    handed(&w.hand_in());
    for path in [format!("{SPEC}/spec.md"), format!("{SPEC}/plan.md"), own] {
        let show = |rev: &str| git(&w.root, &["show", &format!("{rev}:{path}")]);
        let now = format!("{}\n\nmore words", show(STAGING));
        committed(
            &w.coordinator,
            STAGING,
            &vec![(path.clone(), format!("{now}\n"))],
        );
        let said = file_committed(&w.coordinator, None);
        assert!(
            said.stdout.contains("so put onto develop at once"),
            "{path}: {said:?}"
        );
        assert_eq!([show(STAGING), show(DEVELOP)], [now.clone(), now]);
    }
    // the hand-in's code waits for the promotion, which meets no conflict
    let code = |rev: &str| git(&w.root, &["diff", "--name-only", rev, STAGING]);
    assert!(code(DEVELOP).contains(WORK));
    assert!(w.promote());
    assert_eq!(code(DEVELOP), "");
}

// A CLOSE FILED WHILE A BATCH RUNS: the feature's report went to `staging` beside a ledger row before the snapshot, and its close comes
// during the check. It is on `develop` at once, report and all, and the batch's green is promoted over it.
// Asserts FILING_STRAIGHT_TO_DEVELOP.move_laid_whole, FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_feature_closed_while_a_batch_runs_is_on_develop_at_once_and_the_batch_is_promoted() {
    let (w, _) = two_trees("flow-close-during");
    let [open, closed] = ["open", "closed"].map(|f| format!("specs/{f}/features/901-old"));
    let spec = super::SPEC_MD.replace("900", "901");
    let start = w.tip(DEVELOP);
    committed(
        &w.coordinator,
        &start,
        &vec![(format!("{open}/spec.md"), spec.clone())],
    );
    let at = git(&w.coordinator, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &at]);
    git(&w.root, &["update-ref", DEVELOP, &at]);
    let files = vec![
        (
            format!("{open}/report.md"),
            "# Report\n\nDone.\n".to_owned(),
        ),
        (
            ".tooling/logs/review-ledger/2026-12.md".to_owned(),
            "| a row |\n".to_owned(),
        ),
    ];
    committed(&w.coordinator, &at, &files);
    let said = file_committed(&w.coordinator, None);
    assert!(
        said.stdout
            .contains("not put onto develop at once: it carries"),
        "{said:?}"
    );
    handed(&w.hand_in());
    let under =
        |rev: &str, home: &str| git(&w.root, &["ls-tree", "-r", rev, "--", &format!("{home}/")]);
    let close = || {
        git(&w.coordinator, &["checkout", "-q", "--detach", STAGING]);
        std::fs::create_dir_all(w.coordinator.join("specs/closed/features")).unwrap();
        git(&w.coordinator, &["mv", &open, &closed]);
        put(
            &w.coordinator,
            &format!("{closed}/spec.md"),
            &spec.replace("**Status**: Draft", "**Status**: Withdrawn - no need"),
        );
        git(&w.coordinator, &["add", &closed]);
        git(&w.coordinator, &["commit", "-qm", "901 closed"]);
        let said = file_committed(&w.coordinator, None);
        assert!(
            said.stdout.contains("so put onto develop at once"),
            "{said:?}"
        );
        assert_eq!(under(DEVELOP, &open), "");
        assert!(under(DEVELOP, &closed).contains("report.md"));
    };
    assert!(w.promote_during(&close));
    assert_eq!(
        git(&w.root, &["show", &format!("{DEVELOP}:{WORK}")]),
        "the flow's work"
    );
    assert_eq!(git(&w.root, &["diff", "--name-only", DEVELOP, STAGING]), "");
    assert_eq!(under(DEVELOP, &closed), under(STAGING, &closed));
}
