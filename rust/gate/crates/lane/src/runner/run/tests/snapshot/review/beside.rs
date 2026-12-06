//! THE GATE BESIDE THE REVIEW (feature 464 T66; FR-012's "The order of a batch's steps" as amended 2026-11-29): the first gate runs
//! while the tier review is owed, pushing nothing, and the one fix-up is asked only once both have reported, with both sets of reds;
//! the second gate runs while the fix-up's check is owed, read as FR-004's red where the check's open findings eject a change and
//! dropped where the check stops the runner; a gate over a tree that has moved since is never read.

use super::*;

/// [`GAP`], each `make done` and `make land` (its gate, not its first pass) kept in the common directory's `gates` file by target.
const COUNTED: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); echo $@ >> "$$c/gates""#,
    "\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n",
);

fn gates(w: &World) -> String {
    std::fs::read_to_string(w.common.join("gates")).unwrap_or_default()
}

fn finding(two: &str) -> String {
    format!(
        "FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n",
        &two[..10]
    )
}

/// RED FIRST (464 T66): the owed review's step runs the gate beside it - one `beside` line, its red kept, no fix-up asked and
/// nothing pushed - and the red reply's step reads that gate, running no second, the one fix-up taking both sets of reds.
#[test]
fn the_first_gate_runs_beside_the_owed_review_and_the_red_reply_reads_it_with_no_second_gate() {
    let w = review_world_with("lane-beside-red", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    let beside = &of(&w, "beside")[0];
    assert_eq!(beside["n"], 1);
    assert_ne!(beside["done"], 0);
    let head = git(&w.common, &["rev-parse", "refs/l7r/batch/lane-1"]);
    assert_eq!(beside["head"], json!(head));
    assert_eq!(gates(&w), "done\n");
    assert!(of(&w, "fixup").is_empty() && of(&w, "push").is_empty());
    // still awaiting the review, and a step or a resume runs nothing more
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    assert_eq!(step(&l), Ok(false));
    assert_eq!(gates(&w), "done\n");
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\n");
    let runs = of(&w, "run");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["n"], 1);
    assert_eq!(
        runs[0]["red"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
    let fixups = of(&w, "fixup");
    assert_eq!(fixups.len(), 1);
    assert_eq!(
        fixups[0]["units"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
}

/// A CLEAR reply beside a red gate: the gate's red read as `make land`'s, no landing run; beside a green one, `make land` lands.
#[test]
fn a_clear_reply_beside_a_red_gate_reads_its_red_and_beside_a_green_one_lands() {
    let w = review_world_with("lane-beside-clear-red", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\n");
    assert_eq!(of(&w, "fixup")[0]["units"], json!(["a.txt cover-run"]));
    assert!(of(&w, "push").is_empty());
    let w = review_world_with("lane-beside-clear-green", COUNTED);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "beside")[0]["done"], 0);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\nland\n");
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

/// A gate beside the review over a tree that has moved since (main moved, the candidate merged again) is never read: the reply's
/// step gates the tree it would push.
#[test]
fn a_gate_beside_the_review_over_a_tree_since_moved_is_not_read() {
    let w = review_world_with("lane-beside-moved", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let other = w.dir.path().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&other, "z.txt", "z\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "another route"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\ndone\n");
    assert_eq!(of(&w, "fixup").len(), 1);
}

/// The SECOND gate runs beside the fix-up's check (464 T66): the check's open finding ejects its change, read off that gate with
/// no second run of it, and the rest lands.
#[test]
fn the_second_gate_runs_beside_the_fix_up_check_and_an_ejecting_reply_reads_it() {
    let w = review_world_with("lane-beside-check", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\ndone\n");
    let beside = of(&w, "beside");
    assert_eq!(beside.len(), 2);
    assert_eq!(beside[1]["n"], 2);
    assert_eq!(beside[1]["done"], 0);
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    let said = "OPEN f1 | stops: yes | the empty case still fails\nVERDICT: FINDINGS\nSTOPS: yes\n";
    assert_eq!(check(&w, "lane-1", &fixed, said), 1);
    assert_eq!(step(&l), Ok(true));
    // attempt 2 read off the second gate; the rest, attempt 3, gated and pushed by `make land`
    assert_eq!(gates(&w), "done\ndone\nland\n");
    let runs = of(&w, "run");
    assert_eq!(runs[1]["n"], 2);
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

/// [`COUNTED`] with what each gate was told: `<target>|<its attempt>|<what it keeps across a fix-up>`.
const TOLD: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); echo "$@|$$L7R_LANE_ATTEMPT|$$L7R_KEPT_ACROSS" >> "$$c/gates""#,
    "\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n",
);

/// RED FIRST (468 T203; batch lane-196, 2026-12-05: its fix-up touched one file of rust/gate/crates/measure, yet the attempt after
/// it kept nothing across the fix-up, 0 `kept across` lines, and ran 36 guard suites again): a snapshot batch's gates are told
/// their attempt too, the gate beside the review marking its greens at `<batch>-<n>`, and the gate after the fix-up told what it
/// keeps. Before it only `make land`'s attempt was told either, so the red attempt of a snapshot batch - the gate beside its
/// review - marked nothing for a fix-up's attempt to stand on. At `fixup-partial`: the review's finding and the coverage gap keep
/// the crate checks in the crates the fix-up does not touch (468 T253; before it the finding was of no class and every check kept
/// in `reach`), and every other check where the fix-up does not reach.
#[test]
fn a_snapshot_batch_s_gates_are_told_their_attempt_and_the_gate_after_its_fix_up_what_it_keeps() {
    let w = review_world_with("lane-beside-told", TOLD);
    let by = l7r_shared::tiers::By {
        why: "468 T203's test",
        who: "test",
        utc: "2026-12-05T18:30:00Z",
    };
    let knob = l7r_shared::tiers::LAND_TIER_CHECKS;
    l7r_shared::tiers::set(&w.clone, knob, "fixup-partial", by).unwrap();
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done|lane-1-1|\n");
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    let kept = format!(
        "done|lane-1-2|{} lane-1-1 test:untouched,test-counters:untouched,cover:untouched,lint:reach,dead:reach,format:reach,hooks:reach",
        &fixed[..10]
    );
    assert_eq!(gates(&w), format!("done|lane-1-1|\n{kept}\n"));
}

/// The gate's stand-in whose run main overtakes (468 T166): where the common directory names a commit in `main-takes`, it is pushed
/// to `origin/main` (the GM's direct route mid-gate) and the gate "runs" on for up to 20 s, writing `ran-out` if nothing stops it.
const OVERTAKEN: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/main-takes\" ]; then git push -q origin \"$$(cat \"$$c/main-takes\"):main\"; i=0; while [ $$i -lt 200 ]; do sleep 0.1; i=$$((i+1)); done; echo out > \"$$c/ran-out\"; fi\n";

/// The lane's environment: origin/main read every 0.1 s while a gate runs beside the review.
fn main_fast(key: &str) -> Option<String> {
    (key == crate::runner::run::stream::MAIN_KNOB).then(|| "0.1".to_owned())
}

/// RED FIRST (468 T166; lane-72, -73, -100 and -103 gated 2.3 to 11.2 minutes past main's move, 468 T162's report): main takes the
/// batch's every change while the gate beside its owed review runs - the gate is stopped and the batch ends as superseded, its
/// `beside` line dropped, no `run` line, nothing landed by the lane.
#[test]
fn a_gate_beside_the_review_stops_once_main_takes_every_change_and_the_batch_ends_superseded() {
    let w = review_world_with("lane-beside-overtaken", OVERTAKEN);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    std::fs::write(w.common.join("main-takes"), &two).unwrap();
    let l = Lane {
        env: &main_fast,
        ..lane_of(&w)
    };
    let began = std::time::Instant::now();
    assert_eq!(step(&l), Ok(true));
    assert!(
        began.elapsed().as_secs_f64() < 15.0,
        "{:?}",
        began.elapsed()
    );
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!w.common.join("ran-out").exists());
    assert_eq!(w.events(), ["batch", "owed", "beside", "landed", "owed"]);
    let beside = &of(&w, "beside")[0];
    assert_eq!(beside["dropped"], true);
    assert_eq!(beside["superseded"], true);
    let landed = &of(&w, "landed")[0];
    assert_eq!(landed["landed"], json!([]));
    assert_eq!(landed["ended"]["why"], "superseded");
    assert_eq!(landed["ended"]["on_main"], json!([one, two]));
    let owed = w.owed();
    let last = owed.last().unwrap();
    assert!(
        last.contains("ended by the lane's runner as superseded")
            && last.contains("its tier review is owed no more")
            && last.contains("its gate beside the review stopped"),
        "{owed:?}"
    );
    assert!(of(&w, "run").is_empty() && of(&w, "push").is_empty());
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
}

/// The gate's stand-in that runs 0.5 s and passes, main read beside it the while.
const SLOW: &str = "\t@sleep 0.5\n";

/// Main read while the gate beside the review runs, but holding none of the batch's changes: the gate runs to its end and is read,
/// the batch still awaiting its review (468 T166's other side).
#[test]
fn a_gate_beside_the_review_runs_on_while_main_holds_not_every_change() {
    let w = review_world_with("lane-beside-not-overtaken", SLOW);
    w.on_develop("T01", "a.txt", "a\n");
    let l = Lane {
        env: &main_fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    let beside = &of(&w, "beside")[0];
    assert_ne!(beside["dropped"], true);
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
}

/// The `beside` line's `minutes` of batch `id` set to `m` in the lane's log, so a run line that added them would show it.
fn beside_minutes(w: &World, m: f64) {
    let path = log::path(&w.common);
    let text = std::fs::read_to_string(&path).unwrap();
    let out: Vec<String> = text
        .lines()
        .map(|x| {
            let mut v: serde_json::Value = serde_json::from_str(x).unwrap();
            if v["event"] == "beside" {
                v["minutes"] = json!(m);
            }
            v.to_string()
        })
        .collect();
    std::fs::write(&path, out.join("\n") + "\n").unwrap();
}

/// RED FIRST (468 T215; lane-211, 2026-12-05: its run n=1 read 2.2 minutes, 1.9 of them its beside gate's, and was filed as a
/// second gate by 468 T214): a run line that took the gate beside its review names that gate's attempt in `took`, and its minutes
/// are its own - the beside's stay on the `beside` line. Both roads: a red reply's attempt read off a red beside gate, and the
/// landing after a CLEAR reply beside a green one (`make land` on the beside's stamp).
#[test]
fn a_run_line_that_took_the_gate_beside_its_review_says_so_and_keeps_its_minutes_off() {
    let w = review_world_with("lane-beside-took-red", COUNTED);
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    beside_minutes(&w, 1.9);
    record(&w, "lane-1", &finding(&two));
    assert_eq!(step(&l), Ok(true));
    let run = &of(&w, "run")[0];
    assert_eq!(run["took"], 1);
    assert!(run["minutes"].as_f64().unwrap() < 1.9, "{run}");
    let w = review_world_with("lane-beside-took-green", COUNTED);
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    beside_minutes(&w, 1.9);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    let run = &of(&w, "run")[0];
    assert_eq!(run["took"], 1);
    assert!(run["minutes"].as_f64().unwrap() < 1.9, "{run}");
}

/// A run line that gated its own tree - the gate beside the review over a tree since moved - names no `took` (468 T215).
#[test]
fn a_run_line_that_gated_afresh_names_no_beside() {
    let w = review_world_with("lane-beside-took-none", COUNTED);
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let other = w.dir.path().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&other, "z.txt", "z\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "another route"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\nland\n");
    assert!(of(&w, "run")[0].get("took").is_none());
}

/// RED FIRST (470 T138; the tier review's finding f266 on lane-217): main moved between the gate beside the review and the landing,
/// so the landing gated its own rebuilt tree afresh and its run line names no `took` - two gates ran, and the landed line counts
/// both, where it read 1 run while the beside was inferred taken.
#[test]
fn a_landing_that_gated_afresh_after_main_moved_counts_both_runs() {
    let w = review_world_with("lane-beside-afresh-counted", COUNTED);
    w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let other = w.dir.path().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&other, "z.txt", "z\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "another route"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(gates(&w), "done\nland\n");
    assert_eq!(of(&w, "landed")[0]["runs"], 2);
}
