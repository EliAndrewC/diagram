// A BISECTION'S PREFIX THE GATE LOCK REFUSED IS NO RED PREFIX (feature 464 T88; `run/gate_lock.rs`): a snapshot batch red
// in a red placed on no change is bisected by prefix, and a prefix's landing - or its gate alone - refused by the lane's tree's
// gate lock while another live gate holds it waits that gate out and gates the prefix again, so only the bad change is ejected.
// WHY: batch lane-26 (2026-11-30, 01:29Z) halved on such a refusal, read as a red placed on no change.

use super::*;

// The gate lock's refusal as a stand-in step: with a counter file `<name>` in the common directory, each run takes one off it, and
// the run that finds it at 0 is refused as `l7r_gate_tree::lock` refuses one - first starting a live stand-in gate (`/bin/sh` run
// as `<common>/make -c <holder> done`, which the lock reads as a running `make done`), unless a `lock-dead` file says no gate is
// left to hold it. The stand-in names ITSELF in the tree's `gate.lock` once it runs as that make, and the refusal waits for the
// lock to name it; it lives until the lane's log holds one `again` line (the runner read it live) or `beside` line (the gate
// beside a review dropped) more than when it started, or 60 s. WHY (462 T637): it was started in the background, named by `$!` and given `sleep 2` to live, so under load the runner
// could read the lock before the forked shell had become the make - read 36 ms after the lock was written and not live, the
// test's one red of 16 whole-crate runs at 4 copies at once beside 8 busy loops (observed 2026-12-01) - and a read past 2 s would
// have found it gone.
fn lock_lines(name: &str) -> String {
    let holder = r#"a=$$(grep -cE "\"event\":\"(again|beside)\"" "$$2"); echo "{\"pid\": $$$$, \"t\": 0}" > "$$1.tmp" && mv "$$1.tmp" "$$1"; i=0; while [ "$$(grep -cE "\"event\":\"(again|beside)\"" "$$2")" = "$$a" ] && [ $$i -lt 600 ]; do sleep 0.1; i=$$((i+1)); done"#;
    let start = r#"g=$$(git rev-parse --absolute-git-dir); rm -f "$$g/gate.lock"; ln -sf /bin/sh "$$c/make"; "$$c/make" -c '@HOLDER@' done "$$g/gate.lock" "$$c/l7r-lane/lane.jsonl" >/dev/null 2>&1 & i=0; until [ -s "$$g/gate.lock" ] || [ $$i -ge 3000 ]; do sleep 0.01; i=$$((i+1)); done"#;
    format!(
        "\t{}\n",
        r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/@NAME@" ]; then n=$$(cat "$$c/@NAME@"); echo $$((n-1)) > "$$c/@NAME@"; if [ "$$n" -eq 0 ]; then if [ ! -f "$$c/lock-dead" ]; then @START@; fi; echo 'GATE REFUSED: a `make done` is already running in this clone (pid 1, started 01:24:48): two gates on one tree write the same maps and coverage files and fail together (feature 375 follow-up). Wait for its notification, or stop it first.' >&2; exit 1; fi; fi"#
            .replace("@START@", &start.replace("@HOLDER@", holder))
            .replace("@NAME@", name)
    )
}

// [`bad_world`] whose landing reads the `lock-at` counter and whose gate the `lock-done-at` one ([`lock_lines`]).
fn lock_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{BAD}{GAP}"));
    let makefile = makefile.replacen("else\n", &format!("else\n{}", lock_lines("lock-at")), 1);
    let done = lock_lines("lock-done-at");
    put(
        &w.clone,
        "Makefile",
        &format!("{makefile}done:\n{done}{BAD}"),
    );
    git(
        &w.clone,
        &[
            "commit",
            "-qam",
            "the bad paths' and the gate lock's stand-in",
        ],
    );
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

#[test]
fn a_prefix_whose_landing_and_gate_the_gate_lock_refused_waits_its_holder_out_and_only_the_bad_change_is_ejected(
) {
    let w = lock_world("lane-snapshot-gate-lock");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let four = w.on_develop("T04", "d.txt", "d\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    // the whole snapshot's landing is red before its lock step (the bad path), then the first prefix's landing is refused, then the
    // gate run in its place is refused too
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    std::fs::write(w.common.join("lock-done-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let again = of(&w, "again");
    assert_eq!(again.len(), 2, "{:?}", w.events());
    assert!(again.iter().all(|x| x["why"] == "gate"));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([t03]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([one, two, four]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
}
