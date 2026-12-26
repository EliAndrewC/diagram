// THE COORDINATOR'S TICK OF A FEATURE'S LAST BUILDING TASK, a lookup of its own left open.

use l7r_gate_core::ci::fixtures::{git, put};

use super::tick::tick;
use super::{World, SPEC, STAGING};

// The tick of a feature's last building task closes the feature though it holds a lookup, which goes to the standalone tasks: `staging` holds
// the feature among the closed ones and the lookup's new file, and nothing is left for the session to move.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_tick_that_leaves_only_a_lookup_closes_its_feature_and_makes_it_standalone() {
    let w = World::new("flow-tick-lookup");
    let open = "specs/open/features/900-flow";
    std::fs::create_dir_all(w.coordinator.join("specs/open/features")).unwrap();
    git(&w.coordinator, &["mv", SPEC, open]);
    let list = std::fs::read_to_string(w.coordinator.join(open).join("tasks.md")).unwrap();
    let list = list.replace("- [ ] T01", "- [x] T01");
    put(&w.coordinator, &format!("{open}/tasks.md"), &list);
    put(&w.coordinator, &format!("{open}/report.md"), "# r\n");
    let lookup = "---\nid: F900.T03\ntitle: how long a hut ran\ntype: Research\nresearch: physical\n---\n\nWhy.\n";
    put(&w.coordinator, &format!("{open}/tasks/F900.T03.md"), lookup);
    git(&w.coordinator, &["add", "-A"]);
    git(&w.coordinator, &["commit", "-qm", "T03 filed"]);
    let tip = git(&w.coordinator, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, tip.trim()]);
    let said = tick(&w.coordinator, "T02");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let all = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", STAGING, "specs/"],
    );
    assert!(!all.contains(open), "{all}");
    assert!(
        all.contains("specs/closed/features/900-flow/report.md"),
        "{all}"
    );
    let moved = git(
        &w.root,
        &[
            "show",
            &format!("{STAGING}:specs/open/standalone-tasks/S1.md"),
        ],
    );
    assert!(moved.contains("moved-from: F900.T03"), "{moved}");
}
