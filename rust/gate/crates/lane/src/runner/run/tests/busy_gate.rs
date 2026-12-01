//! A GATE THE TREE'S LOCK REFUSED IS NO RED, end to end (feature 464 T88; `runner/run/gate_lock.rs`): a landing whose `make done` is
//! refused by the lane's tree's gate lock (`GATE REFUSED: a make done is already running`) while another live gate holds it waits
//! that gate out and runs the same set again - one push, nothing halved or ejected; with no live holder left, the runner stops with
//! the batch open. WHY: batch lane-26 attempt 2 (2026-11-30 01:29Z) read such a refusal as a red placed on no change (`red []`) and
//! bisected on it.

use super::*;

/// The gate lock's refusal as a stand-in step: with a counter file `<name>` in the common directory, each run takes one off it, and
/// the run that finds it at 0 is refused as `l7r_gate_tree::lock` refuses one - first starting a live stand-in gate (`/bin/sh` run
/// as `<common>/make -c 'sleep 2; :' done`, which the lock reads as a running `make done`) and naming it in the tree's
/// `gate.lock`, unless a `lock-dead` file says no gate is left to hold it.
pub(super) fn lock_lines(name: &str) -> String {
    format!(
        "\t{}\n",
        r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/@NAME@" ]; then n=$$(cat "$$c/@NAME@"); echo $$((n-1)) > "$$c/@NAME@"; if [ "$$n" -eq 0 ]; then if [ ! -f "$$c/lock-dead" ]; then ln -sf /bin/sh "$$c/make"; "$$c/make" -c 'sleep 2; :' done >/dev/null 2>&1 & echo "{\"pid\": $$!, \"t\": 0}" > "$$(git rev-parse --absolute-git-dir)/gate.lock"; fi; echo 'GATE REFUSED: a `make done` is already running in this clone (pid 1, started 01:24:48): two gates on one tree write the same maps and coverage files and fail together (feature 375 follow-up). Wait for its notification, or stop it first.' >&2; exit 1; fi; fi"#
            .replace("@NAME@", name)
    )
}

/// A world whose landing reads [`lock_lines`] over the `lock-at` counter.
fn lock_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replacen("else\n", &format!("else\n{}", lock_lines("lock-at")), 1);
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the gate lock's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

#[test]
fn a_landing_the_gate_lock_refused_waits_its_live_holder_out_and_lands_the_set_whole_in_one_push() {
    let w = lock_world("lane-gate-lock-wait");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let again = of(&w, "again");
    assert_eq!(again.len(), 1, "{:?}", w.events());
    assert_eq!(again[0]["why"], "gate");
    assert_eq!(again[0]["n"], 1);
    assert!(again[0]["pid"].as_u64().is_some_and(|p| p > 1));
    assert!(again[0]["line"]
        .as_str()
        .unwrap()
        .starts_with("GATE REFUSED: a `make done` is already running"));
    // the same set run again once its holder ended: one push, no halving, nothing ejected
    assert_eq!(of(&w, "push").len(), 1);
    assert!(of(&w, "attribute").is_empty());
    assert!(of(&w, "eject").is_empty());
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([]));
    assert_eq!(of(&w, "run").len(), 2);
}

#[test]
fn a_landing_the_gate_lock_refused_with_no_live_holder_stops_the_runner_with_the_batch_open() {
    let w = lock_world("lane-gate-lock-stop");
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    std::fs::write(w.common.join("lock-dead"), "").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(
        err.contains("refused by the lane's tree's gate lock at attempt 1"),
        "{err}"
    );
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0]["stopped"], true);
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "landed").is_empty());
    assert!(of(&w, "again").is_empty());
    assert!(open(&w).id == "lane-1");
}
