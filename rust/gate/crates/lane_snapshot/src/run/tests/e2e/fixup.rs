// The one fix-up test on real git. No description stands in for what it shows: the batch as carried kept at its ref by git, the
// builder's one commit on that ref read back as its next attempt, the commit carried by `make carry` on top of the set and landed
// whole, and what the real landing is told to keep across it. What the fix-up decides is tested on
// descriptions held in memory, in the tests of `rust/gate/crates/lane_batch/src/run/fixup/` and
// `rust/gate/crates/lane_batch/src/run/red.rs`.

use super::super::super::fixup::{self, Fix};
use super::*;

const NAME: &str = "refs/karo/batch/lane-1";

// The landing red with the common directory's `gap` file's text while the tree holds no `fixed.txt` - the file a fix-up adds: the
// text printed first, so a task's Phase line is written beside it, and the landing ended ([`GAP_ENDS`]) before its own `red` check.
const GAP: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; fi\n";
const RED_CHECK: &str = "\t@if [ -f \"$$(git rev-parse --git-common-dir)/red\" ]";
const GAP_ENDS: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then exit 1; fi\n";

// A world whose `origin/main` holds that landing, its gate red with `gap`: the cover step's own lines.
fn gapped(tag: &str, gap: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", GAP);
    assert!(makefile.contains(RED_CHECK));
    let ended = format!("{GAP_ENDS}{RED_CHECK}");
    put(&w.clone, "Makefile", &makefile.replace(RED_CHECK, &ended));
    git(&w.clone, &["commit", "-qam", "the gap's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("gap"), gap).unwrap();
    w
}

// A fix-up builder's one commit on top of batch `id` as carried, adding `file`, kept at the batch's ref.
fn fix(w: &World, id: &str, file: &str) -> String {
    let name = format!("{}{id}", fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-{file}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, file, "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

// The landing's stand-in writes what each attempt was told to the common directory's `told`: its attempt.
fn telling(w: &World) {
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let told = "land:\n\t@echo \"$$KARO_LANE_ATTEMPT\" >> \"$$(git rev-parse --path-format=absolute --git-common-dir)/told\"\n";
    put(&w.clone, "Makefile", &makefile.replacen("land:\n", told, 1));
    git(&w.clone, &["commit", "-qam", "the told stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

fn told(w: &World) -> Vec<String> {
    let text = std::fs::read_to_string(w.common.join("told")).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

// The red attempt's lines: the `fixup` line, the one `owed` line and the one entry, over the changes `set`.
fn asked_once(w: &World, set: [&str; 2], base: &str) {
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "owed"]);
    let lines = w.lane();
    let attempt = lines[2]["attempt"].as_str().unwrap().to_owned();
    let units = json!(["a.txt cover-run", "b.txt cover-run"]);
    assert_eq!(lines[2]["red"], units);
    assert_eq!(
        lines[3],
        json!({"utc": lines[3]["utc"], "event": "fixup", "batch": "lane-1", "n": 1, "repair": "r1", "base": base, "ref": NAME,
            "units": units, "carried": set})
    );
    // no CRATE= offered: `a.txt` and `b.txt` are files at the root, no crate's (`crate_of`)
    assert_eq!(
        lines[4]["line"],
        format!("lane: batch lane-1 red at attempt 1 only in what one pass fixes (a.txt cover-run, b.txt cover-run) - nothing ejected, the batch open with its 2 change(s) carried at {NAME}: ONE fix-up builder is owed (repair r1, kind fixup), its one commit on top of that ref the batch's next attempt: {attempt} - brief it: make builder-brief T=T01,T02 F=461 KIND=fixup REPAIR=r1")
    );
    let mut entry = repairs::read(&w.common)[0].clone();
    entry.as_object_mut().unwrap().remove("utc");
    assert_eq!(
        entry,
        json!({"repair": "r1", "feature": "461-x", "tasks": ["T01", "T02"], "kind": "fixup", "ejected": [], "batch": "lane-1",
            "why": "fixup", "units": units, "attempt": attempt})
    );
}

// The freeze: a hand-in that arrives while the batch waits forms no batch, neither a step nor a resume runs it, and a ref moved to
// what is not one commit on the base is no fix-up's commit. Returns the late hand-in's commit.
fn waits_frozen(w: &World, l: &Lane, base: &str, main: &str) -> String {
    let b = open(w);
    assert_eq!(b.state.to_string(), "awaiting its fix-up");
    let late = w.hand_in("462", "T01", "late.txt", "late\n");
    assert_eq!(step(l), Ok(false));
    resume(l, &b, &b.changes).unwrap();
    git(&w.clone, &["update-ref", NAME, main]);
    assert_eq!(step(l), Ok(false));
    git(&w.clone, &["update-ref", NAME, base]);
    assert_eq!(w.lane().len(), 5);
    late
}

// The fix-up's carry refused on the lane's own tree: the runner stops, the batch open and the commit `fixed` kept.
fn refused_keeps_it(w: &World, l: &Lane, fixed: &str) {
    let refused = w.common.join(format!("carry-refused-{fixed}"));
    std::fs::write(&refused, "").unwrap();
    let stopped = step(l).unwrap_err();
    assert!(
        stopped.contains("the carry of its fix-up") && stopped.contains("on the lane's own tree"),
        "{stopped}"
    );
    assert_eq!(w.lane().pop().unwrap()["fixup"], json!(fixed));
    assert!(of(w, "fixed").is_empty() && of(w, "eject").is_empty());
    assert_eq!(Fix::read(l, "lane-1").commit.as_deref(), Some(fixed));
    std::fs::remove_file(&refused).unwrap();
}

// The batch after it, for what git alone shows of one: `late`, kept on its handout's task branch with no done ref, carried and
// landed and the branch deleted; a change in conflict with it ejected as an `integrate` repair, the lane's tree put back; a hand-in
// `main` already holds by a hand push read landed with no batch, its done ref deleted; no box ticked; and the tree's lock held
// under the batch's name while it lands.
fn the_next_batch(w: &World, l: &Lane, late: &str) {
    git(&w.clone, &["update-ref", "-d", "refs/karo/done/462-T01"]);
    git(&w.clone, &["update-ref", "refs/heads/task/462-T01", late]);
    let clash = w.hand_in("461", "T03", "late.txt", "other\n");
    let pushed = w.hand_in("461", "T04", "pushed.txt", "p\n");
    git(
        &w.clone,
        &["push", "-q", "origin", &format!("{pushed}:main")],
    );
    std::fs::write(w.common.join("probe-lock"), "").unwrap();
    assert_eq!(step(l), Ok(true));
    let batches = log::batches(&w.lane());
    assert_eq!(batches[1].changes, [late, clash.as_str()]);
    let landed = of(w, "landed").pop().unwrap();
    assert_eq!(
        (&landed["landed"], &landed["ejected"]),
        (&json!([late]), &json!([clash]))
    );
    let entry = repairs::read(&w.common).last().unwrap().clone();
    assert_eq!(
        (&entry["kind"], &entry["why"], &entry["units"]),
        (
            &json!("integrate"),
            &json!("conflict"),
            &json!(["late.txt"])
        )
    );
    assert_eq!(git(&w.land(), &["status", "--porcelain"]), "");
    assert_eq!(w.origin_holds("late.txt"), "late");
    assert_eq!(w.refs(), "refs/karo/done/461-T03");
    assert_eq!(git(&w.clone, &["for-each-ref", "refs/heads/task/"]), "");
    let boxes = main_boxes(w);
    assert!(!boxes.contains("- [x]"), "{boxes}");
    let probed = std::fs::read_to_string(w.common.join("probed")).unwrap();
    let pid = std::process::id();
    assert_eq!(
        probed.trim(),
        format!("held\nthe lane's batch lane-2 (runner pid {pid})")
    );
    assert_eq!(step(l), Ok(false));
}

// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_batch_red_only_in_lines_no_test_reaches_ejects_nothing_waits_frozen_and_lands_whole_on_its_fix_up(
) {
    let gaps = "a.txt - lines no test reaches: 3-4\nb.txt - lines no test reaches: 9\n";
    let w = gapped("lane-fixup-whole", gaps);
    telling(&w);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let base = git(&w.clone, &["rev-parse", NAME]);
    asked_once(&w, [&one, &two], &base);
    // the batch as carried: both changes, on the base the lane carried them onto
    assert_eq!(git(&w.clone, &["show", &format!("{NAME}:a.txt")]), "a");
    assert_eq!(git(&w.clone, &["show", &format!("{NAME}:b.txt")]), "b");
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{NAME}~2")]), main);
    let late = waits_frozen(&w, &l, &base, &main);
    // the fix-up's commit is the batch's next attempt: taken by the live runner's step, then, its carry refused, by a start's
    // resume
    let fixed = fix(&w, "lane-1", "fixed.txt");
    refused_keeps_it(&w, &l, &fixed);
    let b = open(&w);
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(of(&w, "taken")[0]["why"], "fixup");
    let carried = of(&w, "fixed");
    assert_eq!(carried.len(), 1);
    assert_eq!(
        (&carried[0]["commit"], &carried[0]["code"]),
        (&json!(fixed), &json!(0))
    );
    let runs = of(&w, "run");
    assert_eq!((runs.len(), &runs[1]["n"]), (2, &json!(2)));
    assert_eq!(runs[1]["set"], json!([&one[..10], &two[..10]]));
    let landed = &of(&w, "landed")[0];
    assert_eq!(
        (&landed["landed"], &landed["ejected"]),
        (&json!([one, two]), &json!([]))
    );
    assert_eq!(of(&w, "fixup").len(), 1);
    assert_eq!(
        w.lane().pop().unwrap()["line"],
        "lane: batch lane-1 landed - 461 T01 T02 (2 change(s), 2 run(s), 0 minutes beside the builders)"
    );
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert_eq!(w.origin_holds("a.txt"), "a");
    // what each landing was told: which attempt it is
    let kept = "lane-1-2";
    assert_eq!(told(&w), ["lane-1-1", kept]);
    // the batch's ref is gone with it, and the late hand-in is the next batch's
    assert!(git(&w.clone, &["for-each-ref", fixup::REF]).is_empty());
    the_next_batch(&w, &l, &late);
}
