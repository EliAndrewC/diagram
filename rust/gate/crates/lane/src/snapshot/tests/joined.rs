//! ONE REPAIR FOR PROMOTION'S EJECTIONS (468 T200; the GM 2026-12-05, `docs/process/process-decisions.md`, "One repair builder for
//! promotion's ejected commits"): a snapshot ejecting two unrelated changes files ONE repair entry - the second ejection joins the
//! first's open entry, its units appended - whose brief names both tasks; each task's hand-in answers its own task, the entry open
//! until both are in; and once it is closed a later ejection opens a new one.

use super::*;

/// A world whose base holds the feature's spec directory.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    commit(&w.root, "specs/461-x/spec.md", "spec\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

/// A line appended to the pool's log.
fn pool_line(w: &World, line: &Value) {
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&line.to_string());
    text.push('\n');
    std::fs::write(&log, text).unwrap();
}

/// `file` handed in as 461 `task`: the commit on `staging` and its pool log's `done` line.
fn hand_in_as(w: &World, task: &str, file: &str) -> String {
    let sha = w.hand_in(file);
    pool_line(
        w,
        &serde_json::json!({"event": "done", "handed_in": true, "detail": format!("461 {task}"), "commit": sha,
            "utc": l7r_gate_core::record::repo::utc_now()}),
    );
    sha
}

/// The repair's builder handing in `task` for repair `r`: its done line, answering that task of the entry.
fn repaired(w: &World, r: &str, task: &str) {
    pool_line(
        w,
        &serde_json::json!({"event": "done", "handed_in": true, "detail": format!("461 {task}"), "commit": format!("fix-{task}"),
            "repair_of": r, "utc": l7r_gate_core::record::repo::utc_now()}),
    );
}

#[test]
fn a_snapshot_ejecting_two_unrelated_changes_files_one_repair_whose_brief_names_both() {
    let w = world("check-joined");
    let m = ByFile::new(&["bad.txt", "bad2.txt"]);
    let one = hand_in_as(&w, "T02", "bad.txt");
    w.hand_in("fine.txt");
    let two = hand_in_as(&w, "T03", "bad2.txt");
    assert!(step_by(&w, &m, &mut None));
    // both ejected, the second under the first's repair
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 2, "{ejects:?}");
    assert_eq!(ejects[0]["change"], one.as_str());
    assert_eq!(ejects[1]["change"], two.as_str());
    assert_eq!(ejects[0]["repair"], ejects[1]["repair"]);
    let r = ejects[0]["repair"].as_str().unwrap();
    // ONE repair entry, its units the two snapshots' reds
    let filed = crate::repairs::read(&w.common);
    assert_eq!(filed.len(), 1, "{filed:?}");
    assert_eq!(filed[0]["repair"], r);
    // ONE builder: the entry offered once, its brief naming both tasks
    let open = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].tasks, ["T02", "T03"]);
    assert_eq!(open[0].changes, [one.clone(), two.clone()]);
    assert!(
        open[0].command().contains("T=T02,T03 F=461 KIND=fix"),
        "{}",
        open[0].command()
    );
    // the second ejection's owed line says it joined the open repair
    let owed = of(&w, "owed");
    let joined = owed.iter().find(|l| l["change"] == two.as_str()).unwrap();
    assert_eq!(joined["repair"], r);
    let said = joined["line"].as_str().unwrap();
    assert!(said.contains(&format!("joined repair {r}")), "{said}");
    // TWO HAND-INS: the first answers T02 alone, the entry open for T03; the second closes it
    repaired(&w, r, "T02");
    let open = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].tasks, ["T03"]);
    repaired(&w, r, "T03");
    assert!(l7r_shared::builder_queue::repairs::open(&w.common).is_empty());
    // a later ejection, the repair closed: a new repair opens
    let three = hand_in_as(&w, "T04", "bad.txt");
    assert!(step_by(&w, &m, &mut None));
    let last = of(&w, "eject").pop().unwrap();
    assert_eq!(last["change"], three.as_str());
    assert_ne!(last["repair"], r);
    assert_eq!(crate::repairs::read(&w.common).len(), 2);
}
