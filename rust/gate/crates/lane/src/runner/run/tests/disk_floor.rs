// A GATE THE DISK FLOOR REFUSED IS NO RED, end to end (feature 477 T664 repair r604; `runner/run/disk_floor.rs`): a landing whose
// `make land` is refused by the build cache's disk floor (`scratch_sweep_hooks/disk.rs`'s `REFUSED: <n> GB free on the build
// cache's disk, below the <m> GB floor`) stops the runner with the batch open - nothing halved, nothing ejected. WHY: batch lane-569
// (2026-12-17 15:07Z to 15:20Z) read four such refusals as reds placed on no change (`red []`), halved its 24 changes on them down
// to 477 T664's 93e0d72ace and ejected it (r604), a change no gate had judged.

use super::*;

// The disk floor's refusal as a stand-in step: with a counter file `<name>` in the common directory, each run takes one off it, and
// the run that finds it at 0 is refused as `make land` refuses one below the floor.
pub(super) fn floor_lines(name: &str) -> String {
    format!(
        "\t{}\n",
        r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/@NAME@" ]; then n=$$(cat "$$c/@NAME@"); echo $$((n-1)) > "$$c/@NAME@"; if [ "$$n" -eq 0 ]; then echo "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor (L7R_DISK_FLOOR_GB, a GUESS knob; 451 T158)." >&2; exit 1; fi; fi"#
            .replace("@NAME@", name)
    )
}

#[test]
fn a_landing_the_disk_floor_refused_stops_the_runner_with_the_batch_open_and_halves_nothing() {
    let w = world("lane-disk-floor-stop");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replacen("else\n", &format!("else\n{}", floor_lines("floor-at")), 1);
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the disk floor's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(err.contains("disk floor at attempt 1"), "{err}");
    let events = w.lane();
    let of = |e: &str| events.iter().filter(|x| x["event"] == e).count();
    assert_eq!((of("run"), of("eject"), of("landed")), (1, 0, 0));
    assert!(open(&w).id == "lane-1");
}
