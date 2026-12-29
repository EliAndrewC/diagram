// The tier review wired into the snapshot batch, on real git: at `review-tier` `develop-to-main` an owed review holds the batch open,
// its bundle written and one `owed` line naming the dispatch; a red review's findings join the gate's one-pass reds to one fix-up
// builder, whose commit's arrival owes its check; that check answered, the batch lands whole. No description stands in for the
// builder's commit read off the candidate's ref, for what each `make` is told, nor for the landing on the second gate's stamp. What
// each step decides, and every other end of a reviewed batch, is tested on values beside the code: `tests.rs`, `review/` and `spent/`
// of `rust/gate/crates/lane_snapshot/src/run/snapshot/`, and `rust/gate/crates/lane_batch/src/run/snapshot_base/step.rs`.

use super::*;
use karo_gate_lane_dispatch::review::cli as review_cli;
use karo_gate_reviews::reviews::tier_review::{self, State};

// A staged world at `review-tier` `develop-to-main` whose landing and gate run [`TOLD`].
fn review_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    // the landing's own branch, not its first pass alone (`FIRST_LINES`)
    let makefile = makefile.replacen("\nelse\n", &format!("\nelse\n{TOLD}"), 1);
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{TOLD}"));
    git(&w.clone, &["commit", "-qam", "the gap's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.reviewed();
    w
}

// The reviewer's `reply` recorded for batch `id`, as `make tier-review DO=record` records it.
fn record(w: &World, id: &str, reply: &str) {
    let file = w.dir.path().join(format!("reply-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = review_cli(
        &["record", id, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-11-29T03:00:00Z",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// The fix-up check's `reply` for batch `id`'s fix-up `commit`, as `make tier-review DO=fixed ... REPLY=` records it; its exit.
fn check(w: &World, id: &str, commit: &str, reply: &str) -> i32 {
    let file = w.dir.path().join(format!("check-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = review_cli(
        &["fixed", id, commit, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-11-29T04:00:00Z",
    );
    assert!(said.stderr.is_empty(), "{}", said.stderr);
    said.code
}

// The fix-up builder's one commit on the batch's ref, adding `fixed.txt`.
fn fix_up(w: &World, id: &str) -> String {
    let name = format!("refs/karo/batch/{id}");
    let tree = w.dir.path().join(format!("fix-{id}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &[
            "commit",
            "-qm",
            "the fix-up\n\nDecisions:\n- the gap covered",
        ],
    );
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

// A stand-in cover step, in the landing and in the gate (`make done`) alike: red with the `gap` file's text while the tree holds no
// `fixed.txt`. Each gate and what it was told is kept in the common directory's `gates` file as `<target>|<its attempt>|<what it
// keeps across a fix-up>`.
const TOLD: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); echo "$@|$$KARO_LANE_ATTEMPT|$$KARO_KEPT_ACROSS" >> "$$c/gates""#,
    "\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n",
);

fn gates(w: &World) -> String {
    std::fs::read_to_string(w.common.join("gates")).unwrap_or_default()
}

// Every `beside` line's `minutes` set to `m` in the lane's log, so a run line that added them would show it.
fn beside_minutes(w: &World, m: f64) {
    let path = log::path(&w.common);
    let mut out = String::new();
    for mut x in w.lane() {
        if x["event"] == "beside" {
            x["minutes"] = json!(m);
        }
        let _ = writeln!(out, "{x}");
    }
    std::fs::write(&path, out).unwrap();
}

// The check's `reply` under `other`, not the commit `fixed` the batch waits on, is refused, saying which.
fn refused_under(w: &World, other: &str, fixed: &str, reply: &str) {
    let file = w.dir.path().join("check-other.md");
    std::fs::write(&file, reply).unwrap();
    let path = file.to_string_lossy().into_owned();
    let said = review_cli(&["fixed", "lane-1", other, &path], &w.common, &w.clone, "t");
    assert_eq!(said.code, 1);
    let named = format!("waits on the check of its fix-up {fixed}, not {other}");
    assert!(said.stderr.contains(&named), "{}", said.stderr);
}

// A review and its fix-up from end to end: the gate beside the owed review and the one beside the fix-up's check, each told its
// attempt and read with no second gate, its minutes its own; the one fix-up for both sets of reds; its check asked of its own
// commit alone and recorded under that commit's first ten characters; the batch landed whole. What each step decides is tested in
// `rust/gate/crates/lane_batch/src/run/snapshot_base/step.rs`'s unit tests and `snapshot/review/gate.rs`'s.
#[test]
fn a_red_review_joins_the_gate_s_one_pass_reds_to_one_fix_up_whose_arrival_records_it_fixed_and_the_batch_lands_whole(
) {
    let w = review_world("lane-snapshot-review-red");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // held, the gate run beside the owed review, its red kept and nothing asked of it yet
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    assert_eq!(gates(&w), "done|lane-1-1|\n");
    beside_minutes(&w, 1.9);
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    assert_eq!(step(&l), Ok(true));
    // the gate alone (`make done`, nothing pushed), then ONE fix-up for its red and the review's
    let runs = of(&w, "run");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["gate"], "done");
    // read off the gate beside the review, no second run, that gate's minutes not its own
    assert_eq!(gates(&w), "done|lane-1-1|\n");
    assert_eq!(runs[0]["took"], 1);
    assert!(runs[0]["minutes"].as_f64().unwrap() < 1.9, "{runs:?}");
    let fixups = of(&w, "fixup");
    assert_eq!(fixups.len(), 1);
    assert_eq!(
        fixups[0]["units"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its fix-up");
    // the fix-up's tree starts at the candidate, develop's snapshot, at its ref; its builder is owed once, by its repair
    let candidate = git(&w.clone, &["rev-parse", "refs/karo/batch/lane-1"]);
    assert_eq!(candidate, two);
    let asked = w.owed().pop().unwrap();
    assert!(
        asked.contains("KIND=fixup") && asked.contains("REPAIR=r1"),
        "{asked}"
    );
    assert!(of(&w, "push").is_empty());
    assert!(of(&w, "eject").is_empty());
    let entry = &repairs::read(&w.common)[0];
    assert_eq!(entry["kind"], "fixup");
    assert_eq!(
        entry["units"],
        json!(["a.txt cover-run", "review f1 scope"])
    );
    // its commit arrives: its check owed, nothing recorded fixed and nothing run until its reply answers the finding
    let fixed = fix_up(&w, "lane-1");
    assert_eq!(step(&l), Ok(true));
    assert!(tier_review::read(&w.common)
        .iter()
        .all(|x| x["event"] != "fixed"));
    let owed = w.owed();
    assert!(
        owed.last().unwrap().contains("is owed its check"),
        "{owed:?}"
    );
    assert_eq!(of(&w, "owed").last().unwrap()["fixup"], json!(fixed));
    // its one dispatch is the tier-cycle agent's, the full commit in its prompt
    let check_at = karo_gate_lane_dispatch::review::check_path(&w.common, "lane-1");
    let prompt = format!(
        "its prompt `MODE check: TREE={} BATCH=lane-1 COMMIT={fixed} BUNDLE={}`",
        w.clone.display(),
        check_at.display()
    );
    assert!(owed.last().unwrap().contains(&prompt), "{owed:?}");
    assert_eq!(fixed.len(), 40, "{fixed}");
    let bundle = std::fs::read_to_string(karo_gate_lane_dispatch::review::check_path(
        &w.common, "lane-1",
    ))
    .unwrap();
    assert!(
        bundle.contains("- f1 (on ") && bundle.contains("- the gap covered"),
        "{bundle}"
    );
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
    // the second gate beside that check, told what it keeps across the fix-up
    let kept = format!(
        "done|lane-1-1|\ndone|lane-1-2|{} lane-1-1 test:untouched,test-counters:untouched,cover:untouched,lint:reach,dead:reach,format:reach,hooks:reach\n",
        &fixed[..10]
    );
    assert_eq!(gates(&w), kept);
    beside_minutes(&w, 1.9);
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    let said = "ANSWERED f1 | covered\nVERDICT: CLEAR\nSTOPS: no\n";
    refused_under(&w, &one, &fixed, said);
    assert_eq!(check(&w, "lane-1", &fixed[..10], said), 0);
    assert_eq!(step(&l), Ok(true));
    let log = tier_review::read(&w.common);
    let line = log.iter().find(|x| x["event"] == "fixed").unwrap();
    assert!(fixed.starts_with(line["commit"].as_str().unwrap()));
    assert_eq!(line["ids"], json!(["f1"]));
    assert_eq!(tier_review::state(&log, "lane-1"), State::Green);
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([]));
    assert!(of(&w, "eject").is_empty());
    assert!(w.holds_main("refs/heads/staging"));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    // the landing on the second gate's stamp, named in its `took`, that gate's minutes not its own
    let run = of(&w, "run").pop().unwrap();
    assert_eq!(run["took"], 2, "{run}");
    assert!(run["minutes"].as_f64().unwrap() < 1.9, "{run}");
    let told = gates(&w);
    let last = told.strip_prefix(&kept).unwrap();
    assert!(
        last.starts_with("land|lane-1-2|") && last.lines().count() == 1,
        "{told}"
    );
}
