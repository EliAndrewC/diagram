// What a batch formed alone does and writes, on a bare directory: every git call fails there, and what is then written is the case.
// Its log, its review and its gate's reading are written by hand.

use std::path::PathBuf;

use l7r_os::tempdir::TempDir;

use super::super::red::Snap;
use super::*;
use crate::run::bare::{lane, lane_at, of, strings};

const D: &str = "0123456789abcdef";

// A clone's directory with the one feature the gate and the repairs are filed under, its `review-tier` `at`, and its common directory.
fn home(tag: &str, at: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(tag);
    let put = |p: &str, text: &str| {
        let at = dir.path().join(p);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    l7r_gate_core::ci::fixtures::tasks(dir.path(), "specs/open/features/464-z", &["T01 one"]);
    let record = json!({"hand-in-base": {"state": "staged"}, "review-tier": {"state": at}});
    put("docs/settings/switches.json", &record.to_string());
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    (dir, common)
}

// Batch lane-1 formed alone over [`D`].
fn formed(l: &Lane) {
    let fields = json!({"batch": "lane-1", "mode": MODE, "snapshot": D, "changes": [], ALONE: true, REVIEW_ONLY: ["c1"]});
    l.append("batch", &fields).unwrap();
}

fn snap(tree: &Path) -> Snap<'_> {
    Snap {
        id: "lane-1",
        d: D,
        tree,
    }
}

fn ran(code: i32, output: &str) -> Ran {
    Ran {
        code,
        at: "/a/lane-1-1.log".to_owned(),
        output: output.to_owned(),
        red: Vec::new(),
    }
}

// The batch's end on a red `why`: one integrate repair of that why, nothing landed, the tip held.
fn ended_on(common: &Path, why: &str) -> Value {
    let entries = crate::repairs::read(common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(
        (&entries[0]["kind"], &entries[0]["why"]),
        (&json!("integrate"), &json!(why))
    );
    assert_eq!(entries[0]["feature"], "464-z");
    assert_eq!(of(common, "landed")[0]["landed"], json!([]));
    let owed = of(common, "owed");
    assert_eq!(owed.len(), 1);
    assert_eq!(
        (&owed[0]["why"], &owed[0]["snapshot"]),
        (&json!(filings::HELD), &json!(D))
    );
    let line = owed[0]["line"].as_str().unwrap();
    let said = format!("ended {why} (");
    assert!(line.contains(&said) && line.contains("integrate repair r1"));
    entries[0].clone()
}

#[test]
fn main_not_merging_clean_into_the_candidate_files_one_integrate_repair_why_main() {
    let (dir, common) = home("lane-alone-main", "develop-to-main");
    let l = lane(&common);
    formed(&l);
    assert_eq!(attempt(&l, ("lane-1", D), dir.path(), &mut 0), Ok(true));
    let units = ended_on(&common, "main")["units"].to_string();
    assert!(units.contains("git merge of origin/main into develop 0123456789"));
    // no gate ran
    assert!(of(&common, "run").is_empty());
}

#[test]
fn a_review_owed_before_is_waited_for_and_a_red_one_files_its_findings_with_no_gate() {
    let (dir, common) = home("lane-alone-review", "develop-to-main");
    let l = lane(&common);
    formed(&l);
    let s = snap(dir.path());
    // not asked for before: it is asked for, and making its bundle fails because no git answers here for the commits
    let err = asked(&l, &s, &mut 0, true).unwrap_err();
    assert!(err.contains("c1 is no commit here"), "{err}");
    let fields = json!({"batch": "lane-1", "line": "owed", crate::lines::FIELD: "bundle.md"});
    l.append("owed", &fields).unwrap();
    // asked for before: waited for, with no second line
    assert_eq!(asked(&l, &s, &mut 0, true), Ok(true));
    assert_eq!(of(&common, "owed").len(), 1);
    let at = tier_review::path(&common);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let lines = [
        json!({"event": "finding", "batch": "lane-1", "id": "f1", "class": "scope", "commit": "c1", "text": "x"}),
        json!({"event": "reviewed", "batch": "lane-1", "verdict": "FINDINGS"}),
    ];
    std::fs::write(&at, format!("{}\n{}\n", lines[0], lines[1])).unwrap();
    assert_eq!(asked(&l, &s, &mut 0, true), Ok(true));
    let entries = crate::repairs::read(&common);
    assert_eq!(entries[0]["why"], "review");
    assert_eq!(entries[0]["units"], json!(["review f1 scope"]));
    // the units are read where the review's findings are, in the tier review's log
    assert_eq!(entries[0]["attempt"], json!(at.to_string_lossy()));
    assert!(of(&common, "run").is_empty());
}

// The gate's red, `make done` having exited 2 (the exit is given and no make is run), and its one `run` line.
#[test]
fn a_red_gate_writes_its_run_line_and_files_one_integrate_repair_the_tip_held_under_the_bound() {
    let (dir, common) = home("lane-alone-red", "builder");
    let now = || 1000.0;
    let l = lane_at(&common, &now);
    formed(&l);
    let (s, at) = (snap(dir.path()), common.join("lane-1-1.log"));
    std::fs::write(&at, "make: *** [done] Error 1\n").unwrap();
    let red = read_gate(&l, &s, 1, (2, &at), (940.0, "")).unwrap();
    assert_eq!(gated(&l, &s, 1, &red), Ok(true));
    let run = &of(&common, "run")[0];
    assert_eq!((&run["gate"], &run["n"]), (&json!("done"), &json!(1)));
    assert_eq!((&run["code"], &run["minutes"]), (&json!(2), &json!(1.0)));
    let entry = ended_on(&common, "red");
    assert_eq!(entry["attempt"], run["attempt"]);
    // the queue offers it, and the next step holds the tip by it
    let lane = log::read(&common);
    let (id, why) = unfixed(&l, &lane, "another tip").unwrap();
    assert_eq!(id, "lane-1");
    assert!(why.contains("integrate repair r1 is unanswered"), "{why}");
    let held = step(&l, "another tip", &lane, (&[], &[]), true);
    assert_eq!(held, Ok(true));
    assert_eq!(log::batches(&log::read(&common)).len(), 1);
    assert_eq!(of(&common, "owed").len(), 2);
    // answered by a hand-in develop does not hold yet: held still
    let done = json!({"event": "done", "repair_of": "r1", "commit": "c9"});
    std::fs::write(common.join(l7r_text::names::POOL_LOG), format!("{done}\n")).unwrap();
    let (_, why) = unfixed(&l, &lane, "another tip").unwrap();
    let said = "handed in, its commit not on develop yet";
    assert!(why.contains(said), "{why}");
}

#[test]
fn a_gate_killed_or_refused_by_the_disk_floor_stops_the_runner_with_the_batch_open() {
    let floor = format!("REFUSED: 1 GiB {} 5", crate::run::disk_floor::FLOOR_REFUSED);
    for (code, output, said) in [
        (-1, "", "make done ended with no exit code at attempt 1"),
        (2, floor.as_str(), "disk floor"),
    ] {
        let (dir, common) = home("lane-alone-stop", "builder");
        let l = lane(&common);
        formed(&l);
        let err = gated(&l, &snap(dir.path()), 1, &ran(code, output)).unwrap_err();
        assert!(err.contains(said), "{err}");
        assert_eq!(of(&common, "owed")[0][crate::lines::STOPPED], true);
        assert!(crate::repairs::read(&common).is_empty());
        assert!(log::batches(&log::read(&common))[0].open());
    }
}

// Space given by a dropped tree, or the lock's holder ended, has the candidate gated again. That trees are dropped is tested in the
// task crate's `builder_tree/tests/shed.rs`.
#[test]
fn a_gate_refused_and_answered_is_run_again_and_one_not_answered_stops() {
    assert_eq!(answered(Ok(Attempt::Waited)), Ok(false));
    assert_eq!(
        answered(Err("no tree".to_owned())),
        Err("no tree".to_owned())
    );
}

// The green candidate's push refused, here for want of a repository.
#[test]
fn a_push_of_the_green_candidate_refused_files_one_integrate_repair_why_push() {
    let (dir, common) = home("lane-alone-push", "builder");
    let l = lane(&common);
    formed(&l);
    assert_eq!(gated(&l, &snap(dir.path()), 1, &ran(0, "")), Ok(true));
    assert_eq!(of(&common, "push")[0]["failed"], true);
    let attempt = ended_on(&common, "push")["attempt"].to_string();
    assert!(attempt.contains("git push of the candidate"), "{attempt}");
}

// Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
#[test]
fn a_candidate_pushed_ends_its_batch_alone_owing_the_session_nothing() {
    let (dir, common) = home("lane-alone-landed", "builder");
    let l = lane(&common);
    formed(&l);
    assert_eq!(pushed(&l, &snap(dir.path()), 1, Ok(())), Ok(true));
    let push = &of(&common, "push")[0];
    assert_eq!((&push["code"], &push["failed"]), (&json!(0), &Value::Null));
    let landed = &of(&common, "landed")[0];
    assert_eq!(
        (&landed[ALONE], &landed["landed"]),
        (&json!(true), &json!([]))
    );
    // no script here refreshes the mirror, and no `staging` takes main: each said
    assert_eq!(landed["mirror"], false);
    assert!(landed["mirror_why"].is_string());
    let owed = of(&common, "owed");
    let last = owed.last().unwrap();
    let line = last["line"].as_str().unwrap();
    assert!(line.contains("no hand-in, reviewed and gated (1 run(s)"));
    assert_eq!(last["info"], true);
    assert!(crate::repairs::read(&common).is_empty());
}

// The batch's line as formed, then the lane's tree it runs in not brought here, which stops the step with the batch open.
#[test]
fn a_batch_formed_alone_names_its_engine_paths_and_changes_none() {
    let (_dir, common) = home("lane-alone-form", "builder");
    let l = lane(&common);
    let code = strings(&["rust/x/src/lib.rs"]);
    assert!(step(&l, D, &[], (&[], &code), true).is_err());
    let line = &of(&common, "batch")[0];
    assert_eq!((&line["mode"], &line[ALONE]), (&json!(MODE), &json!(true)));
    assert_eq!(
        (&line["engine"], &line["changes"]),
        (&json!(code), &json!([]))
    );
    assert_eq!(line["snapshot"], D);
}

// Catches develop's own code gated by a runner that is no longer its tree's build.
#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_batch_alone() {
    let (_dir, common) = home("lane-alone-moved", "builder");
    let l = lane(&common);
    let code = strings(&["rust/x/src/lib.rs"]);
    assert_eq!(form(&l, D, "lane-1", (&[], &code), true), Ok(false));
    assert!(log::read(&common).is_empty());
}
