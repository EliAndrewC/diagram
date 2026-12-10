//! THE REVIEW'S REPLY AND THE FIX-UP OWED BESIDE IT (468 T30): a red reply's findings join the one fix-up the gate beside the owed
//! review already owed (moved out of `stream.rs` by 468 T180 at the 1,000-line bar).
//!
//! A CARRIED FINDING NEVER JOINS THE FIX-UP (feature 468 T180; lane-178, 2026-12-05): the batch's fix-up r236 was owed beside its
//! gate (lint, then cover-run), and its tier review's reply came in with one `edge` finding, f245 - a class 468 T165 carries as a
//! task, never fixed in place. The record wrote the finding (08:45:20Z), then filed it as 468 T179 (`make task-add`, the commit at
//! 08:45:26Z) and only then its `deferred` line; the runner's poll between the two read f245 red and appended `review f245 edge` to
//! r236 (its `owed` line 08:45:29Z, after it stopped and restarted the builder), so the fix-up mended it and T179 was briefed and
//! withdrawn as already built (0f1e7ca2b8).

use super::*;

/// The lane-178 sequence: the fix-up owed beside the gate, then the review's reply recorded with an `edge` finding while the
/// runner polls in the middle of its carry (the filing) - the finding joins neither the repair's units nor any `owed` line.
#[test]
fn a_carried_edge_finding_joins_no_fix_up_though_the_runner_polls_while_it_is_filed() {
    let w = streaming_later("lane-stream-carried", "done");
    std::fs::write(w.common.join("stream-wait"), "").unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    // the gate beside the owed review: lint owes the fix-up, the coverage red joins it while that gate runs
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "owed", "fixup", "owed", "owed", "beside"]
    );
    let before = w.lane().len();
    // the reply: one edge finding, the runner's poll run while it is being filed
    let reply = w.dir.path().join("reply-lane-1.md");
    std::fs::write(
        &reply,
        format!(
            "FINDING {} | edge | dependent: no | occurred: no | the held changes come back\nVERDICT: FINDINGS\n",
            &one[..10]
        ),
    )
    .unwrap();
    let polled = std::cell::RefCell::new(None);
    let file = |_: &std::path::Path, _: &str, _: &str, _: &[String]| {
        *polled.borrow_mut() = Some(step(&l));
        Ok(crate::review::Filed::bare("T9"))
    };
    let (said, code) = crate::review::record(
        &w.common,
        &w.clone,
        "2026-12-05T08:45:20Z",
        "lane-1",
        &reply,
        &[],
        &file,
    )
    .unwrap();
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("  carried: f1 filed as"), "{said}");
    assert_eq!(polled.into_inner(), Some(Ok(false)));
    // the poll in the filing's window and the one after it append nothing: the fix-up's units are its gate's alone
    assert_eq!(step(&l), Ok(false));
    let lines = w.lane();
    assert!(
        !lines[before..].iter().any(|x| !x["appended"].is_null()),
        "{:?}",
        &lines[before..]
    );
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0]["units"],
        json!(["lib lint", "lib/a.txt cover-run"])
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
}

#[test]
fn a_lint_red_then_a_coverage_red_then_a_red_review_reply_end_in_one_repair_naming_all_three() {
    let w = streaming_later("lane-stream-three", "done");
    std::fs::write(w.common.join("stream-wait"), "").unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    // the gate beside the owed review: lint owes the fix-up, the coverage red joins it while that gate runs
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    assert_eq!(seen2(&w), "early");
    assert_eq!(
        w.events(),
        ["batch", "owed", "fixup", "owed", "owed", "beside"]
    );
    // the reply comes in red while the builder works: its finding joins the same repair, with one wake
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(false));
    let lines = w.lane();
    let last = lines.last().unwrap();
    assert_eq!(last["event"], "owed");
    assert_eq!(last["appended"], json!(["review f1 scope"]));
    assert!(last["line"]
        .as_str()
        .unwrap()
        .contains("its tier review's reply recorded red"));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0]["units"],
        json!(["lib lint", "lib/a.txt cover-run", "review f1 scope"])
    );
    // the next poll says nothing again, and the batch still awaits its fix-up
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    // the fix-up builder's brief names all three
    let offered = l7r_shared::builder_queue::repairs::open(&w.common);
    assert_eq!(offered.len(), 1);
    assert_eq!(
        offered[0].units,
        ["lib lint", "lib/a.txt cover-run", "review f1 scope"]
    );
}

/// 468 T182 (T180's crash window): a record KILLED between writing its carried finding and filing it - the filing panics here, its
/// unwinding the process's death - leaves the finding red on the next poll, joining the fix-up, never read answered with no task.
#[test]
fn a_record_killed_between_its_carried_finding_and_its_filing_leaves_the_finding_red() {
    let w = streaming_later("lane-stream-killed", "done");
    std::fs::write(w.common.join("stream-wait"), "").unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let reply = w.dir.path().join("reply-lane-1.md");
    std::fs::write(
        &reply,
        format!(
            "FINDING {} | edge | dependent: no | occurred: no | the held changes come back\nVERDICT: FINDINGS\n",
            &one[..10]
        ),
    )
    .unwrap();
    let file = |_: &std::path::Path,
                _: &str,
                _: &str,
                _: &[String]|
     -> Result<crate::review::Filed, crate::review::Refused> {
        panic!("killed between the finding and its filing")
    };
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::review::record(
            &w.common,
            &w.clone,
            "2026-12-05T08:45:20Z",
            "lane-1",
            &reply,
            &[],
            &file,
        )
    }));
    assert!(killed.is_err());
    // the record's lock, dropped by the unwinding, free once no child another test's thread forked still holds its file
    let lock = w.common.join("l7r-lane/carrying/lane-1.lock");
    assert!(l7r_shared::tool::flock_within(&lock, 10.0)
        .unwrap()
        .is_some());
    assert_eq!(step(&l), Ok(false));
    let lines = w.lane();
    assert_eq!(lines.last().unwrap()["appended"], json!(["review f1 edge"]));
    assert_eq!(
        repairs::read(&w.common)[0]["units"],
        json!(["lib lint", "lib/a.txt cover-run", "review f1 edge"])
    );
}

/// 468 T224 (found by 468 T205; lane-214, 215 and 216 on 2026-12-05): the gate beside the owed review red - the fix-up owed while
/// it ran, so the batch's attempt is still 1 - and the gate beside the fix-up's check, attempt 1 again, keep two logs: the red
/// one's, which its `fixup` line names, is never written over by the re-run on the fix-up's commit.
#[test]
fn the_gate_beside_the_fix_up_check_keeps_the_red_gate_beside_the_review_its_own_log() {
    let of = |w: &World, e: &str| -> Vec<serde_json::Value> {
        w.lane().into_iter().filter(|x| x["event"] == e).collect()
    };
    let w = reviewed_streaming("lane-stream-two-logs");
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    let one = w.on_develop("T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let first = of(&w, "beside")[0]["attempt"].as_str().unwrap().to_owned();
    assert_eq!(of(&w, "fixup")[0]["attempt"], first.as_str());
    let red = std::fs::read_to_string(&first).unwrap();
    assert!(!red.is_empty());
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &one[..10]),
    );
    assert_eq!(step(&l), Ok(false));
    // the fix-up arrives with the gate green: its check owed, the second gate beside it
    std::fs::remove_file(w.common.join("stream-red")).unwrap();
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    let beside = of(&w, "beside");
    assert_eq!(beside.len(), 2, "{:?}", w.lane());
    assert_eq!(beside[1]["n"], beside[0]["n"]);
    let second = beside[1]["attempt"].as_str().unwrap();
    assert_ne!(second, first);
    assert!(second.contains(&fixed[..10]), "{second}");
    assert_eq!(std::fs::read_to_string(&first).unwrap(), red);
    assert!(std::path::Path::new(second).exists());
}
