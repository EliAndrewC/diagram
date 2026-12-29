// SC-009 (feature 498): a claim, a hold, a release and a change of the order write nothing that git keeps, for a feature's task and for
// a standalone one. HEAD is compared beside the status: a command that commits what it writes leaves the status clean.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;

use crate::told::layout_world;
use crate::world::env;

const UTC: &str = "2026-12-25T07:00:00Z";

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|w| (*w).to_owned()).collect()
}

// What git keeps of `root`: its commit and what of its tree differs from it.
fn kept(root: &Path) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    head + &git(root, &["status", "--porcelain"])
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_claim_a_hold_a_release_and_a_new_order_leave_git_as_it_was() {
    let (dir, root) = layout_world("status-out-of-git");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 the reader misreads a quoted path\n",
    );
    let own = "---\nid: S2\ntitle: a bath\ntype: Lane\nkind: local/tooling\n---\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S2.md", own);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S2: filed"]);
    karo_gate_task_tree::world::develops(&root);
    let before = kept(&root);
    for (task, feature) in [("T01", "9001"), ("S2", "standalone")] {
        let name = format!("{feature} {task}");
        let hold = |clear: bool| crate::pool_hold::run(&root, &name, "its own work", clear, UTC);
        let first = |clear: bool| {
            crate::pool_hold::run::prioritize::run(&root, (task, feature, clear), UTC)
        };
        let brief =
            || crate::builder_brief::run(&words(&[task, feature, "fix"]), &root, &env(&dir), "");
        let free = || {
            let release = words(&["release", task, feature]);
            crate::builder_tree::run(&release, &root, &env(&dir))
        };
        let steps: [(&str, &dyn Fn() -> Reply); 7] = [
            ("held", &|| hold(false)),
            ("let go", &|| hold(true)),
            ("put first", &|| first(false)),
            ("claimed", &brief),
            ("released", &free),
            ("put back", &|| first(true)),
            ("held again", &|| hold(false)),
        ];
        for (step, act) in steps {
            let r = act();
            assert_eq!(r.code, 0, "{name} {step}: {}{}", r.stdout, r.stderr);
            assert_eq!(kept(&root), before, "{name} {step}");
        }
    }
}
