// A batch's fix-up in conflict with `staging`, its merge resolved by the builder who wrote it while the batch lands: the taking of main
// then finds nothing to resolve and files no repair. Left to the landing, main would stop on the same conflict and `staging` would lack
// main until another builder had mended it.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_lane::lane_log::write::repairs;
use karo_text::builder_pool;

use super::{handed, World, DEVELOP, FEATURE, GATES, STAGING, WORK};

const AT: &str = "refs/karo/batch/lane-1";

fn fix_up(w: &World) -> Reply {
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| match name {
        "MSG" => "900 T01: the fix-up\n\nDecisions: none".to_owned(),
        _ => String::new(),
    };
    karo_gate_land::hand_in_with(&args, &w.tree, &var)
}

// Asserts FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders.
#[test]
fn a_fix_up_s_conflict_resolved_by_its_builder_leaves_the_taking_of_main_none() {
    let w = World::new("flow-fixup-merge");
    // the landing's gates, from the fix-up's own tree: stand-ins that refuse, since its hand-in asks none of them
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for &gate in GATES {
        let at = lane.join("scripts/gates").join(gate);
        karo_gate_core::write_executable(&at, "#!/bin/sh\nexit 1\n");
    }
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "the gates"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    w.review_t01();
    handed(&w.hand_in());
    assert!(w.promote());
    // the batch as carried: develop's snapshot, red, its fix-up owed
    let base = w.tip(DEVELOP);
    git(&w.root, &["update-ref", AT, &base]);
    let add = |file: &str, text: &str| {
        let at = w.common.join(file);
        let had = std::fs::read_to_string(&at).unwrap_or_default();
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, format!("{had}{text}\n")).unwrap();
    };
    add("karo-lane/repairs.jsonl", &format!("{{\"repair\": \"r1\", \"feature\": \"{FEATURE}-flow\", \"tasks\": [\"T01\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"lane-1\", \"why\": \"fixup\", \"units\": [\"a lint\"], \"attempt\": \"/a.log\"}}"));
    add(
        "karo-lane/lane.jsonl",
        "{\"event\": \"batch\", \"batch\": \"lane-1\", \"changes\": [\"a\"]}",
    );
    add("karo-lane/lane.jsonl", &format!("{{\"event\":\"fixup\", \"batch\": \"lane-1\", \"n\": 1, \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{AT}\", \"carried\": [\"a\"]}}"));
    let filed = repairs(&w.common).len();
    // its builder's tree, at the batch
    let mut trees = builder_pool::read_all(&w.common);
    let mine = trees.iter_mut().find(|t| t.tree == w.tree).unwrap();
    mine.feature = FEATURE.to_owned();
    mine.tasks = vec!["T01".to_owned()];
    let since = mine.since.clone();
    builder_pool::write(&w.common, &trees).unwrap();
    let tree = w.tree.display();
    add(
        "builder-pool.log",
        &format!("{{\"event\": \"take\", \"tree\": \"{tree}\", \"detail\": \"{FEATURE} T01\"}}"),
    );
    add("builder-pool.log", &format!("{{\"utc\": \"{since}\", \"event\": \"brief\", \"tree\": \"{tree}\", \"detail\": \"{FEATURE} T01\", \"kind\": \"fixup\", \"repair\": \"r1\"}}"));
    git(&w.tree, &["checkout", "-q", "-f", "--detach", &base]);
    // the batch waits for it, so its builder's builds are on the critical path
    let awaited = karo_lane::lane_log::promotion::awaited(&w.common, &w.tree);
    assert_eq!(awaited.as_deref(), Some("r1"));
    // another hand-in changes the line the fix-up changes
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&lane, WORK, "staging's line\n");
    git(&lane, &["commit", "-qam", "900 T02: the line"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    put(&w.tree, WORK, "the fix-up's line\n");
    let stopped = fix_up(&w);
    assert_eq!(stopped.code, 4, "{}", stopped.stderr);
    // the batch goes on and lands while the merge is resolved
    let fix = w.tip(AT);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{AT}^")]), base);
    let push = format!("{fix}:refs/heads/main");
    git(&lane, &["push", "-q", "origin", &push]);
    git(&w.root, &["fetch", "-q", "origin"]);
    put(&w.tree, WORK, "both lines\n");
    git(&w.tree, &["add", "--", WORK]);
    let said = fix_up(&w);
    assert_eq!(said.code, 0, "{}", said.stderr);
    w.promote();
    assert_eq!(repairs(&w.common).len(), filed, "main's taking filed one");
    let main = "origin/main";
    git(&w.root, &["merge-base", "--is-ancestor", main, STAGING]);
    let text = git(&w.root, &["show", &format!("{STAGING}:{WORK}")]);
    assert_eq!(text, "both lines");
}
