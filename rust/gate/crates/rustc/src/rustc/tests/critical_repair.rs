// A builder whose held repair promotion waits for takes the critical slot with every counted one held; an ordinary builder does
// not, nor one holding an integrate repair of main's conflict that nothing waits for, nor the awaited repair's own pre-warm.

use std::collections::BTreeMap;
use std::path::Path;

use l7r_base::env::Rooted;
use l7r_base::tempdir::{Held, TempDir};
use serde_json::{json, Value};

use super::critical::{all_held, world};
use super::World;
use crate::checks::scratch;
use crate::rustc::prewarm;
use crate::rustc::slot::{around, critical, Slots};

fn line(file: &Path, v: &Value) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, format!("{v}\n")).unwrap();
}

// A checkout held as a pool tree, its brief naming `repair`, whose entry's `why` is `why`.
fn held_tree(repair: Option<&str>, why: &str) -> TempDir {
    let dir = TempDir::new("critical-repair");
    let common = dir.path().join(".git");
    let since = "2026-12-18T15:31:24Z";
    let held = json!({"tree": dir.path(), "feature": "main", "tasks": ["r622"], "since": since});
    line(&common.join("builder-pool.json"), &json!({"trees": [held]}));
    let brief = json!({"utc": since, "event": "brief", "tree": dir.path(), "kind": "fix", "repair": repair});
    line(&common.join("builder-pool.log"), &brief);
    let entry = json!({"utc": since, "repair": "r622", "kind": "integrate", "why": why});
    line(&common.join("l7r-lane/repairs.jsonl"), &entry);
    dir
}

// The critical slots a run of `make` in `tree` has.
fn slots_of(tree: &Path, make: &str) -> Slots {
    let root = Rooted::with(tree, &[]);
    let env = critical::reader(&root, make);
    Slots::critical(&env, tree)
}

// Whether a check in `tree` takes the critical slot, every counted slot and the lane held by others.
fn takes(tree: &Path) -> bool {
    let (root, _) = super::alone::fixture();
    let dir = scratch("critical-repair-slots");
    let count = slots_of(tree, "builder-checks").count;
    let w: Held<World> = world(&root, &dir, count);
    let _others = all_held(&dir);
    let args = ["test", "--no-run"].map(str::to_owned);
    let got = around(&w, &args, &mut BTreeMap::new()).is_some();
    let signed = std::fs::read_to_string(dir.join("critical-0")).unwrap_or_default();
    assert_eq!(got, !signed.is_empty(), "{signed}");
    got
}

#[test]
fn a_repair_promotion_waits_for_takes_the_critical_slot_with_both_wide_ones_held() {
    let tree = held_tree(Some("r622"), "develop");
    assert!(takes(tree.path()));
    // the reserved tokens too, as any marked run
    let slots = slots_of(tree.path(), "builder-checks");
    assert_eq!(slots.pool.as_ref().map(|p| p.from), Some(0));
    assert_eq!(critical::answer(tree.path()).code, 0);
    // its own pre-warm, which yields to critical builds, stays off it
    assert_eq!(slots_of(tree.path(), prewarm::STEP).count, 0);
}

#[test]
fn an_ordinary_builder_and_an_integrate_repair_wait_for_a_counted_slot() {
    for tree in [held_tree(None, "develop"), held_tree(Some("r622"), "main")] {
        assert!(!takes(tree.path()));
        assert_eq!(critical::answer(tree.path()).code, 1);
    }
    // a tree in no repository holds no repair
    assert_eq!(critical::answer(Path::new("/proc")).code, 1);
}

// The verb asks it of the tree the run stands in, with no lock and nothing said.
#[test]
fn the_verb_answers_for_the_tree_it_runs_in() {
    let tree = std::env::var_os("L7R_GATE_TREE").map_or_else(crate::top, Into::into);
    let said = crate::rustc::cli(&[critical::STEP.to_owned()]);
    assert_eq!(said.code, critical::answer(&tree).code);
    assert!(said.stdout.is_empty() && said.stderr.is_empty());
}
