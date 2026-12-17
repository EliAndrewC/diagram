// A TAKING OF MAIN STALLED (477 T476): `staging` holds `origin/main` and `develop` does not, the snapshot does not merge clean with
// main, and no open repair names that taking - the lane's own integrate entry (r489) was closed once `staging` held both its ends.
// The decline stood 75+ minutes on 2026-12-13 with 15 hand-ins waiting and nothing to brief: past [`declines::OWED_S`] the step
// files ONE integrate entry, closed only once `develop` holds that main, and one `owed` line naming it.

use super::*;
use crate::runner::run::declines;

// The world of `a_snapshot_waits_while_staging_holds_a_taken_main_develop_does_not_yet`: develop's snapshot and main both write
// `a.txt`, and `staging` holds a take-main merge `develop` does not. Answers the merge and main's tip.
fn taken(w: &World) -> (String, String) {
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    put(&w.clone, "a.txt", "z\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main writes a.txt too"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let taken = git(
        &w.clone,
        &[
            "commit-tree",
            &format!("{one}^{{tree}}"),
            "-p",
            &one,
            "-p",
            "origin/main",
            "-m",
            "take main",
        ],
    );
    let taken = taken.trim().to_owned();
    git(&w.clone, &["update-ref", "refs/heads/staging", &taken]);
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    (taken, main.trim().to_owned())
}

// RED FIRST (477 T476): the taking stands past the bound with no repair naming it - ONE entry filed and said, filed once, closed
// once `develop` holds main, where the batch forms and lands.
#[test]
fn a_taking_of_main_stalled_past_the_bound_with_no_repair_naming_it_files_one_and_says_it() {
    let w = world("lane-snapshot-take-main-stalled");
    let (taken, main) = taken(&w);
    let d = git(&w.clone, &["rev-parse", "develop"]);
    let d = d.trim().to_owned();
    // under the bound: the decline alone, as 468 T136 has it
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert!(repairs::read(&w.common).is_empty());
    // past it: one integrate entry `why` main, both ends named, and one owed line naming it
    let past = || 1000.0 + declines::OWED_S + 1.0;
    assert_eq!(step(&lane_at(&w, &past)), Ok(false));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["kind"], "integrate");
    assert_eq!(entries[0]["why"], "main");
    assert_eq!(entries[0]["snapshot"], d.as_str());
    assert_eq!(entries[0]["main"], main.as_str());
    assert_eq!(entries[0]["units"], json!(["a.txt"]));
    let open = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1, "staging holds both ends, yet it stays open");
    let owed = w.owed();
    assert!(
        owed.iter()
            .any(|o| o.contains("filed as integrate repair r1")),
        "{owed:?}"
    );
    // filed once, said once
    let later = || 1000.0 + 3.0 * declines::OWED_S;
    let n = w.owed().len();
    assert_eq!(step(&lane_at(&w, &later)), Ok(false));
    assert_eq!(repairs::read(&w.common).len(), 1);
    assert_eq!(w.owed().len(), n);
    // a builder holds it: one `stalled-held` line, nothing said; held still, nothing more
    let pool = l7r_shared::builder_pool::read_all(&w.common);
    hold(&w, "r1");
    assert_eq!(step(&lane_at(&w, &later)), Ok(false));
    assert_eq!(step(&lane_at(&w, &later)), Ok(false));
    assert_eq!(
        w.lane()
            .iter()
            .filter(|x| x["event"] == "stalled-held")
            .count(),
        1
    );
    assert_eq!(w.owed().len(), n);
    // its builder releases the tree, the repair still open: said again, once - a new unheld spell
    l7r_shared::builder_pool::write(&w.common, &pool).unwrap();
    assert_eq!(step(&lane_at(&w, &later)), Ok(false));
    assert_eq!(step(&lane_at(&w, &later)), Ok(false));
    assert_eq!(w.owed().len(), n + 1);
    assert_eq!(repairs::read(&w.common).len(), 1);
    // the entry answered moot while the decline stands: never filed again, nothing said (the arbiter's ruling: no re-file)
    let moot = json!({"utc": "2026-12-13T13:00:00Z", "event": "moot", "repair_of": "r1", "moot": "the GM's word"});
    let pool = w.common.join(l7r_shared::builder_queue::LOG);
    let kept = std::fs::read_to_string(&pool).unwrap_or_default();
    std::fs::write(&pool, format!("{kept}{moot}\n")).unwrap();
    assert!(l7r_shared::builder_queue::repairs::open(&w.common).is_empty());
    assert_eq!(step(&lane_at(&w, &later)), Ok(false));
    assert_eq!(repairs::read(&w.common).len(), 1);
    assert_eq!(w.owed().len(), n + 1);
    // develop moves past the taken main: the entry closes, the batch forms and lands
    git(&w.clone, &["update-ref", "refs/heads/develop", &taken]);
    assert!(l7r_shared::builder_queue::repairs::open(&w.common).is_empty());
    assert_eq!(step(&lane_at(&w, &later)), Ok(true));
    assert_eq!(repairs::read(&w.common).len(), 1);
}

// An open taking of main (the correctness tier's, here of an earlier tip staging lacks: 477 T136), filed as `r1`: answers its id.
fn open_taking(w: &World, taken: &str) -> String {
    let earlier = git(
        &w.clone,
        &[
            "commit-tree",
            &format!("{taken}^{{tree}}"),
            "-m",
            "an earlier main",
        ],
    );
    let earlier = earlier.trim();
    let e = l7r_shared::lane_log::write::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: format!("main-{earlier}"),
        why: "main".to_owned(),
        units: vec!["a.txt (both sides)".to_owned()],
        attempt: "git merge of origin/main into staging, aborted".to_owned(),
    };
    let now = "2026-12-13T11:33:00Z";
    let r = l7r_shared::lane_log::write::file(&w.common, now, &e).unwrap();
    let took = json!({"main": earlier, "conflict": ["a.txt"], "repair": r});
    l7r_shared::lane_log::write::append(&w.common, now, "take-main", &took).unwrap();
    r
}

// The `owed` lines a stalled taking wrote.
fn stalled_lines(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "owed" && x["why"] == "main-stalled")
        .collect()
}

// An open taking NO BUILDER HOLDS (r489's state: open from 11:33Z, no builder dispatched since 11:22Z): past the bound nothing
// is filed beside it, but ONE `owed` line names it, said once.
#[test]
fn a_taking_of_main_an_unheld_open_repair_names_is_said_once_past_the_bound() {
    let w = world("lane-snapshot-take-main-unheld");
    let (taken, _) = taken(&w);
    let r = open_taking(&w, &taken);
    let past = || 1000.0 + declines::OWED_S + 1.0;
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert_eq!(step(&lane_at(&w, &past)), Ok(false));
    assert_eq!(repairs::read(&w.common).len(), 1);
    let said = stalled_lines(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["repair"], r.as_str());
    let line = said[0]["line"].as_str().unwrap();
    assert!(
        line.contains(&format!("naming it, {r}, no builder holds")),
        "{line}"
    );
    assert_eq!(step(&lane_at(&w, &past)), Ok(false));
    assert_eq!(stalled_lines(&w).len(), 1);
}

// An open taking A BUILDER HOLDS (a pool tree holds its id under `main`) keeps the step silent past the bound: nothing filed or said.
#[test]
fn a_taking_of_main_a_held_open_repair_names_files_and_says_nothing_past_the_bound() {
    let w = world("lane-snapshot-take-main-held");
    let (taken, _) = taken(&w);
    let r = open_taking(&w, &taken);
    hold(&w, &r);
    let past = || 1000.0 + declines::OWED_S + 1.0;
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert_eq!(step(&lane_at(&w, &past)), Ok(false));
    assert_eq!(repairs::read(&w.common).len(), 1);
    assert!(stalled_lines(&w).is_empty(), "{:?}", stalled_lines(&w));
}

// A pool tree holding repair `id` under `main`, as `make builder-brief REPAIR=` holds one, beside the world's trees.
fn hold(w: &World, id: &str) {
    let tree = l7r_shared::builder_pool::Tree {
        tree: w.common.join("b9"),
        feature: "main".to_owned(),
        tasks: vec![id.to_owned()],
        since: "2026-12-13T11:40:00Z".to_owned(),
    };
    let mut trees = l7r_shared::builder_pool::read_all(&w.common);
    trees.push(tree);
    l7r_shared::builder_pool::write(&w.common, &trees).unwrap();
}

// RED FIRST (477 T652): THE TAKING'S OWN CONFLICT REPAIR ANSWERED (r577 on 2026-12-16: the tier's taking of 19b2472aa2 stopped in
// conflict at 17:10Z, its hand-in reached `staging` at 17:28Z and closed it, and at 17:29Z the rule filed r578 beside it, whose
// builders found nothing to hand in four times) - past the bound nothing is filed: ONE `owed` line names that repair, said once.
#[test]
fn a_taking_of_main_whose_conflict_repair_staging_answered_files_no_second_and_names_it_once() {
    let w = world("lane-snapshot-take-main-answered");
    let (_, main) = taken(&w);
    let e = l7r_shared::lane_log::write::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: format!("main-{main}"),
        why: "main".to_owned(),
        units: vec!["a.txt (both sides)".to_owned()],
        attempt: "git merge of origin/main into staging, aborted".to_owned(),
    };
    let now = "2026-12-16T17:10:14Z";
    let r = l7r_shared::lane_log::write::file(&w.common, now, &e).unwrap();
    let took = json!({"main": main, "conflict": ["a.txt"], "repair": r});
    l7r_shared::lane_log::write::append(&w.common, now, "take-main", &took).unwrap();
    // staging holds that main: the repair is answered
    assert!(l7r_shared::builder_queue::repairs::open(&w.common).is_empty());
    let past = || 1000.0 + declines::OWED_S + 1.0;
    assert_eq!(step(&lane_of(&w)), Ok(false));
    assert_eq!(step(&lane_at(&w, &past)), Ok(false));
    assert_eq!(
        repairs::read(&w.common).len(),
        1,
        "{:?}",
        repairs::read(&w.common)
    );
    let said = stalled_lines(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["repair"], r.as_str());
    let line = said[0]["line"].as_str().unwrap();
    assert!(
        line.contains(&format!("its conflict repair {r} answered")),
        "{line}"
    );
    // said once
    assert_eq!(step(&lane_at(&w, &past)), Ok(false));
    assert_eq!(stalled_lines(&w).len(), 1);
    assert_eq!(repairs::read(&w.common).len(), 1);
}
