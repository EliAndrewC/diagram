//! A FIX-UP NOBODY HANDS IN (feature 464 T158; the round arbiter's ruling `ask:lane-43-end`): lane-43's fix-up r80 stopped at its
//! builder's context cap, its changes reached `origin/main` by the direct route, and the live runner waited on the batch's ref for
//! about 12 hours, writing nothing. A waiting batch whose every change `origin/main` holds ends itself as superseded - its ref
//! deleted, its fix-up's pool tree kept held while its builder may be at work there (468 T38) - and a fix-up owed past the ceiling with no commit is said again each ceiling, never
//! silent.

use super::*;

/// The hand-ins `shas` landed on `origin/main` by another route (the coordinator's direct route): merged on the clone's `main` and
/// pushed.
fn land_by_hand(w: &World, shas: &[&str]) {
    for sha in shas {
        git(&w.clone, &["merge", "-q", "--no-edit", sha]);
    }
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

/// A line of the pool's log, appended.
fn pool_line(w: &World, line: &Value) {
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
}

/// The fix-up's builder briefed: a pool tree at the batch's ref held for its tasks, and the pool's `brief` line naming the repair.
fn briefed(w: &World, utc: &str) -> PathBuf {
    let tree = w.dir.path().join("fixup-tree");
    let at = tree.to_string_lossy().into_owned();
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &at,
            "refs/l7r/batch/lane-1",
        ],
    );
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: tree.clone(),
        feature: "461".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: utc.to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    pool_line(
        w,
        &json!({"utc": utc, "event": "brief", "tree": at, "detail": "461 T01,T02", "kind": "fixup", "repair": "r1"}),
    );
    tree
}

#[test]
fn a_waiting_batch_whose_every_change_is_on_origin_main_ends_itself_as_superseded_and_keeps_its_fix_up_s_tree_held(
) {
    let w = gapped("lane-fixup-superseded", BOTH);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    let tree = briefed(&w, "2026-11-28T00:00:02Z");
    // one change on main by another route: the batch still holds one main lacks, and waits
    land_by_hand(&w, &[&one]);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    // both: the batch ends itself, nothing landed by the lane, its ref gone and its fix-up's tree still held
    land_by_hand(&w, &[&two]);
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    let events: Vec<&str> = lines[before..]
        .iter()
        .map(|x| x["event"].as_str().unwrap())
        .collect();
    assert_eq!(events, ["landed", "owed"]);
    let ended = &lines[before];
    assert_eq!(ended["landed"], json!([]));
    assert_eq!(ended["ended"]["by"], "the lane's runner");
    assert_eq!(ended["ended"]["why"], "superseded");
    assert_eq!(ended["ended"]["on_main"], json!([one, two]));
    let owed = &lines[before + 1];
    assert_eq!(owed["why"], "superseded");
    let said = owed["line"].as_str().unwrap();
    assert!(said.starts_with("lane: batch lane-1 ended by the lane's runner as superseded - its 2 change(s) are all on origin/main (landed by another route), so its fix-up r1 is owed no more"), "{said}");
    // 468 T38 (lane-72, r112): the fix-up's builder may still be at work in its tree, so the end keeps the tree held and says how
    // its work is carried and the tree freed
    let at = tree.display();
    assert!(said.contains(&format!("its fix-up's tree: {at} stays held for 461 T01,T02 - its builder may still be at work there, and its work is kept for a carry (make carry COMMIT=<its commit>); free it by name once that builder has stopped: make builder-tree-release T=T01,T02 F=461")), "{said}");
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    assert!(git(&w.clone, &["for-each-ref", "refs/l7r/batch/"]).is_empty());
    let held = builder_pool::read_all(&w.common);
    assert!(
        held.iter()
            .any(|t| t.tree == tree && !t.free() && t.tasks == ["T01", "T02"]),
        "{held:?}"
    );
    // the next step forms no batch of them: main holds both
    assert_eq!(log::batches(&w.lane()).len(), 1);
}

#[test]
fn a_fix_up_owed_past_the_ceiling_with_no_commit_is_said_again_each_ceiling_and_a_new_brief_restarts_its_clock(
) {
    let w = gapped("lane-fixup-unbuilt", "a.txt - lines no test reaches: 3\n");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let asked = of(&w, "fixup")[0]["utc"].as_str().unwrap().to_owned();
    let t0 = l7r_shared::iso::parse(&asked).unwrap();
    let unbuilt = |w: &World| -> Vec<Value> {
        let own = |x: &&Value| x["event"] == "owed" && x["why"] == "fixup-unbuilt";
        w.lane().iter().filter(own).cloned().collect()
    };
    let at = |s: f64| {
        let t = Box::leak(Box::new(move || t0 + s));
        Lane {
            common: &w.common,
            now: t,
            env: &no_env,
            moved: Box::leak(Box::default()),
        }
    };
    // under the ceiling (45 minutes): quiet
    assert_eq!(step(&at(44.0 * 60.0)), Ok(false));
    assert!(unbuilt(&w).is_empty());
    // past it: one line, the batch still open and waiting
    assert_eq!(step(&at(46.0 * 60.0)), Ok(false));
    let said = unbuilt(&w);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0]["batch"], "lane-1");
    let line = said[0]["line"].as_str().unwrap();
    assert!(line.starts_with("lane: batch lane-1's fix-up r1 is owed 46 minutes with no commit on refs/l7r/batch/lane-1, never briefed - past the 45-minute ceiling no fix-up builder is read as alive:"), "{line}");
    assert!(
        line.contains("brief a fresh one: make builder-brief T=T01 F=461 KIND=fixup"),
        "{line}"
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    // not again within the ceiling of the last line, again past it
    assert_eq!(step(&at(80.0 * 60.0)), Ok(false));
    assert_eq!(unbuilt(&w).len(), 1);
    assert_eq!(step(&at(92.0 * 60.0)), Ok(false));
    assert_eq!(unbuilt(&w).len(), 2);
    // a brief naming the repair restarts the clock: its builder is read as alive for the ceiling
    let brief = "2099-01-01T00:00:00Z";
    let b0 = l7r_shared::iso::parse(brief).unwrap() - t0;
    briefed(&w, brief);
    assert_eq!(step(&at(b0 + 40.0 * 60.0)), Ok(false));
    assert_eq!(unbuilt(&w).len(), 2);
    assert_eq!(step(&at(b0 + 50.0 * 60.0)), Ok(false));
    let said = unbuilt(&w);
    assert_eq!(said.len(), 3);
    let line = said[2]["line"].as_str().unwrap();
    assert!(
        line.contains(", briefed 50 minutes ago (2099-01-01T00:00:00Z) - past"),
        "{line}"
    );
}

/// 464 T166 (lane-45's f81): a batch that ejected one change before it asked its fix-up, its remaining change then landed on
/// `origin/main` by another route, ends as superseded naming the ejection that stands - and, its fix-up never briefed, says so of
/// its tree.
#[test]
fn a_superseded_batch_names_its_earlier_ejection_and_a_fix_up_never_briefed() {
    let w = gapped(
        "lane-fixup-superseded-ejected",
        "a.txt - lines no test reaches: 3\n",
    );
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), PHASE).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "eject").len(), 1);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    land_by_hand(&w, &[&one]);
    assert_eq!(step(&l), Ok(true));
    let owed = w.lane().pop().unwrap();
    assert_eq!(owed["why"], "superseded");
    let said = owed["line"].as_str().unwrap();
    assert!(
        said.contains("nothing landed by the lane, its 1 earlier ejection(s) standing"),
        "{said}"
    );
    assert!(
        said.contains("its fix-up's tree: no pool tree was briefed for it"),
        "{said}"
    );
}

/// 463 T051, the develop branch layout (`super::super::layout`): the superseded batch is read against `origin/main` and its fix-up's
/// tree kept held, read from the coordinator's tree, a linked worktree, as the resolver names it - the same end as today's.
#[test]
fn in_the_new_layout_a_superseded_batch_ends_itself_and_keeps_its_fix_up_s_tree_held_from_the_coordinator_s_tree(
) {
    let w = gapped("lane-fixup-superseded-layout", BOTH);
    super::super::layout::coordinated(&w);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    let tree = briefed(&w, "2026-11-28T00:00:02Z");
    land_by_hand(&w, &[&one, &two]);
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert_eq!(lines[before]["ended"]["why"], "superseded");
    assert_eq!(lines[before]["ended"]["on_main"], json!([one, two]));
    let said = lines[before + 1]["line"].as_str().unwrap();
    assert!(said.contains(" stays held for 461 T01,T02 - "), "{said}");
    let held = builder_pool::read_all(&w.common);
    assert!(held.iter().any(|t| t.tree == tree && !t.free()), "{held:?}");
    assert!(held.iter().any(builder_pool::Tree::coordinator), "{held:?}");
}

/// 468 T38: a fix-up whose tree the pool no longer holds for it (its builder released it, or the tree was taken again) is said so
/// at the end, and the pool is left as it stands.
#[test]
fn a_superseded_batch_whose_fix_up_s_tree_is_no_longer_held_for_it_says_so() {
    let w = gapped("lane-fixup-superseded-released", BOTH);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let tree = briefed(&w, "2026-11-28T00:00:02Z");
    let mut trees = builder_pool::read_all(&w.common);
    trees.retain(|t| t.tree != tree);
    builder_pool::write(&w.common, &trees).unwrap();
    land_by_hand(&w, &[&one, &two]);
    assert_eq!(step(&l), Ok(true));
    let said = w.lane().pop().unwrap()["line"].as_str().unwrap().to_owned();
    assert!(said.contains(&format!("its fix-up's tree: {} is no longer held for 461 T01,T02 (its builder handed in or released it) - nothing to free", tree.display())), "{said}");
}
