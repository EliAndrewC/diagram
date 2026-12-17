// A RED AT THE DEVELOP-TO-MAIN TIER UNDER A SNAPSHOT end to end (feature 464 T02; 461 plan D22's reds): a red only in what one pass
// fixes waits for ONE fix-up on the candidate's ref and the batch lands whole; a placed red holds its change out of the candidate,
// fixed on top and never reverted (477 T644: develop holds it), `staging` keeping its code; one bad change among four, placed on none,
// is found by prefix, the green prefix pushed at once, the rest landing within ceil(log2 n) + 1 further runs and no ref rewritten;
// a prefix inside a span is gated with that ejection's revert applied and never pushed; a push that fails twice is one
// `integrate` entry with no `eject` line; and an older batch's `built-on-refused` line answered at its tree's hand-in.

use super::*;
use l7r_shared::builder_pool::{self, Started, Tree};

// The landing and the gate (`make done`) red while the tree holds any path the common directory's `bad` file names.
pub(super) const BAD: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/bad\" ]; then for p in $$(cat \"$$c/bad\"); do if [ -f \"$$p\" ]; then echo \"bad: $$p\"; exit 1; fi; done; fi\n";

// T120's stand-in cover step (`tests/fixup.rs`'s): red with the `gap` file's text while the tree holds no `fixed.txt`.
const GAP: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then cat \"$$c/gap\"; exit 1; fi\n";

// A staged world whose landing and gate read [`BAD`] and [`GAP`], on `origin/main` before `staging` and `develop` are made there.
fn bad_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{BAD}{GAP}"));
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{BAD}"));
    git(&w.clone, &["commit", "-qam", "the bad paths' stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

fn tip(w: &World, name: &str) -> String {
    git(&w.clone, &["rev-parse", name])
}

fn ancestor(w: &World, old: &str, new: &str) -> bool {
    l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.clone)
            .args(["merge-base", "--is-ancestor", old, new]),
    )
    .unwrap()
    .status
    .success()
}

fn tree_holds(w: &World, rev: &str, path: &str) -> bool {
    git(&w.clone, &["ls-tree", "--name-only", "-r", rev])
        .lines()
        .any(|p| p == path)
}

#[test]
fn a_red_only_in_what_one_pass_fixes_waits_for_one_fix_up_on_the_candidate_and_the_batch_lands_whole(
) {
    let w = bad_world("lane-snapshot-fixup");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let b = open(&w);
    assert_eq!(b.state.to_string(), "awaiting its fix-up");
    // the fix-up's tree starts at the candidate: develop's snapshot, its ref
    let name = "refs/l7r/batch/lane-1";
    assert_eq!(tip(&w, name), two);
    let owed = of(&w, "owed")[0]["line"].as_str().unwrap().to_owned();
    assert!(
        owed.contains("KIND=fixup") && owed.contains("REPAIR=r1"),
        "{owed}"
    );
    // its one commit on the ref is the batch's next attempt
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    git(
        &w.clone,
        &["update-ref", name, &git(&tree, &["rev-parse", "HEAD"])],
    );
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert!(of(&w, "eject").is_empty());
    assert!(w.holds_main("refs/heads/staging"));
}

#[test]
fn a_placed_red_holds_its_change_out_fixed_on_top_and_staging_keeps_it() {
    let w = bad_world("lane-snapshot-placed");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    // a hand-in that reached staging after the snapshot: it stays there through the revert
    let staging_only = {
        let develop = tip(&w, "refs/heads/develop");
        let s = w.on_develop("T03", "c.txt", "c\n");
        git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
        s
    };
    std::fs::write(w.common.join("phase-T02"), super::super::PHASE).unwrap();
    // a builder's tree started on develop's tip, which holds the change
    let other = w.dir.path().join("pool-t09");
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: other.clone(),
        feature: "461".to_owned(),
        tasks: vec!["T09".to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let start = Started {
        start: "develop".to_owned(),
        base: two.clone(),
    };
    builder_pool::set_started(&w.common, &other, &start).unwrap();
    let staging_before = tip(&w, "refs/heads/staging");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1);
    assert_eq!(ejects[0]["change"], json!(two));
    // 477 T644: develop holds the change, so nothing is reverted on staging or the candidate - it is held out of the candidate and
    // fixed on top by its integrate repair
    assert_eq!(ejects[0]["why"], "red");
    assert!(of(&w, "revert").is_empty());
    assert_eq!(of(&w, "held-out")[0]["held"], json!([two]));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["why"], "on-top");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]));
    assert_eq!(landed[0]["ejected"], json!([two]));
    assert_eq!(w.origin_holds("a.txt"), "a");
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "lib/two/x.rs"));
    // staging moved forward only, the change's code still on it for the fix on top
    let staging = tip(&w, "refs/heads/staging");
    assert!(ancestor(&w, &staging_before, &staging));
    assert!(tree_holds(&w, &staging, "lib/two/x.rs"));
    assert!(tree_holds(&w, &staging, "c.txt"));
    assert!(ancestor(&w, &staging_only, &staging));
    // built on refused: an older batch's line at an ejection (none is written since 477 T644), answered at that tree's hand-in
    let pool = || log::lines_of(&w.common.join(l7r_shared::builder_queue::LOG));
    let refused = |at: &str| -> Vec<Value> {
        pool()
            .into_iter()
            .filter(|x| x["event"] == "built-on-refused" && x["at"] == at)
            .collect()
    };
    assert!(refused("eject").is_empty());
    let old = json!({"utc": "2026-11-29T00:30:00Z", "event": "built-on-refused", "at": "eject", "tree": other,
                     "detail": "461 T09", "base": two, "change": two, "batch": "lane-0"});
    let done = json!({"utc": "2026-11-29T01:00:00Z", "event": "done", "handed_in": true, "base": "start", "tree": other,
                      "detail": "461 T09", "commit": one});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{text}{old}\n{done}\n")).unwrap();
    step(&l).unwrap();
    step(&l).unwrap();
    let at_hand_in = refused("hand-in");
    assert_eq!(at_hand_in.len(), 1);
    assert_eq!(at_hand_in[0]["commit"], json!(one));
}

// A hold met beside an ejection (464 T10; a hold-out since 468 T176, the ejection one too since 477 T644): both changes held out
// of the candidate, so the rest lands without either.
#[test]
fn a_hold_beside_an_ejection_holds_both_out_and_the_rest_lands_without_the_ejected_change() {
    let w = bad_world("lane-snapshot-cut-revert");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    let t03 = w.on_develop("T03", "f/T03.txt", "3\n");
    std::fs::write(w.common.join("phase-T02"), super::super::PHASE).unwrap();
    w.held("T03");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
    assert!(of(&w, "snapshot").is_empty());
    // the ejected change held out (477 T644: fixed on top, nothing reverted) and the held one beside it
    let held: Vec<Value> = of(&w, "held-out")
        .iter()
        .map(|x| x["held"].clone())
        .collect();
    assert!(held.contains(&json!([two])), "{held:?}");
    assert!(held.contains(&json!([t03])), "{held:?}");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]));
    assert_eq!(landed[0]["ejected"], json!([two]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(tree_holds(&w, "origin/main", "a.txt"));
    assert!(!tree_holds(&w, "origin/main", "lib/two/x.rs"));
    assert!(!tree_holds(&w, "origin/main", "f/T03.txt"));
}

// A hold met after the batch's fix-up arrived keeps the fix-up's commit on the candidate it forms again (464 T10; a hold-out since
// 468 T176), so the rest lands fixed instead of going red again in what the one pass fixed.
#[test]
fn a_hold_after_the_fix_up_keeps_its_commit_and_the_rest_lands_fixed() {
    let w = bad_world("lane-snapshot-cut-fixup");
    std::fs::write(w.common.join("gap"), "a.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "f/T03.txt", "3\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&tree, "fixed.txt", "fixed\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    git(
        &w.clone,
        &["update-ref", name, &git(&tree, &["rev-parse", "HEAD"])],
    );
    let fixed = git(&tree, &["rev-parse", "HEAD"]);
    w.held("T03");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "held-out")[0]["held"], json!([t03]));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert_eq!(of(&w, "fixup").len(), 1);
    // its arrival recorded on the log (464 T21): read from there once the hold-out moved the ref off it, as a later run reads it
    let at = of(&w, "fixed");
    assert_eq!(at.len(), 1);
    assert_eq!(
        (&at[0]["commit"], &at[0]["code"]),
        (&json!(fixed), &json!(0))
    );
    let read = crate::runner::run::fixup::Fix::read(&l, "lane-1");
    assert_eq!(read.commit, Some(fixed));
    assert!(read.spent);
}

#[test]
fn one_bad_change_among_four_is_found_by_prefix_the_green_prefix_pushed_at_once_and_the_rest_lands_in_log2_n_plus_one_runs(
) {
    let w = bad_world("lane-snapshot-bisect");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let four = w.on_develop("T04", "d.txt", "d\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    let (staging, develop, main) = (
        tip(&w, "refs/heads/staging"),
        tip(&w, "refs/heads/develop"),
        tip(&w, "origin/main"),
    );
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let runs = of(&w, "run");
    // the first red, then at most ceil(log2 4) + 1 = 3 further runs
    assert!(runs.len() - 1 <= 3, "{runs:?}");
    let pushes = of(&w, "push");
    assert_eq!(pushes.len(), 2);
    assert_eq!(pushes[0]["set"], json!([&one[..10], &two[..10]]));
    assert_eq!(pushes[1]["set"], json!([&four[..10]]));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two, four]));
    assert_eq!(landed[0]["ejected"], json!([t03]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    for f in ["a.txt", "b.txt", "d.txt"] {
        assert!(tree_holds(&w, "origin/main", f), "{f}");
    }
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n"));
    // no ref rewritten: each moved forward
    assert!(ancestor(&w, &staging, &tip(&w, "refs/heads/staging")));
    assert!(ancestor(&w, &develop, &tip(&w, "refs/heads/develop")));
    assert!(ancestor(&w, &main, &tip(&w, "origin/main")));
    assert!(w.holds_main("refs/heads/staging"));
}

// A bisection that ends on a commit no change of the batch owns - a coordinator's filing on `develop` - ejects nothing: the batch
// ends with what landed, saying why.
#[test]
fn a_bisection_ending_on_a_filing_ejects_nothing_and_ends_the_batch() {
    let w = bad_world("lane-snapshot-bisect-filing");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let filing = w.filing("z.txt", "z\n");
    w.on_develop("T02", "b.txt", "b\n");
    std::fs::write(w.common.join("bad"), "z.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let said = w.owed().join("\n");
    let ends = format!(
        "its bisection ends on {}, which it cannot eject",
        &filing[..10]
    );
    assert!(said.contains(&ends), "{said}");
    assert!(of(&w, "eject").is_empty(), "{said}");
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]), "{said}");
}

#[test]
fn a_prefix_inside_a_span_is_gated_with_that_ejection_s_revert_applied_and_never_pushed() {
    let w = bad_world("lane-snapshot-span");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let e = w.on_develop("T02", "e.txt", "e\n");
    // an earlier ejection of T02: its revert on staging and develop, its lines on the lane's log
    let tree = w.dir.path().join("revert-t02");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &e]);
    git(&tree, &["revert", "--no-edit", &e]);
    let r = git(&tree, &["rev-parse", "HEAD"]);
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &r]);
    }
    log::append(
        &w.common,
        "2026-11-29T00:00:02Z",
        "revert",
        &json!({"branch": "refs/heads/staging", "reverted": e, "to": r, "snapshot": e, "with": []}),
    )
    .unwrap();
    log::append(
        &w.common,
        "2026-11-29T00:00:02Z",
        "eject",
        &json!({"batch": "check-1", "change": e, "repair": "r9", "why": "red", "revert": r}),
    )
    .unwrap();
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let four = w.on_develop("T04", "d.txt", "d\n");
    std::fs::write(w.common.join("bad"), "e.txt c.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // the chain [T01, T02, revert, T03, T04]: prefix 2 lies inside the span, gated with the revert applied, green, not pushed
    let runs = of(&w, "run");
    let inside: Vec<&Value> = runs.iter().filter(|x| x["k"] == 2).collect();
    assert_eq!(inside.len(), 1);
    assert_eq!(inside[0]["reverted"], json!([r]));
    assert_eq!(inside[0]["gate"], "done");
    assert_eq!(inside[0]["code"], 0);
    let pushes = of(&w, "push");
    assert_eq!(pushes[0]["set"], json!([&one[..10]]));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, four]));
    assert_eq!(landed[0]["ejected"], json!([t03]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "e.txt"));
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
    assert!(tree_holds(&w, "origin/main", "d.txt"));
}

#[test]
fn a_push_that_fails_twice_is_one_integrate_entry_with_no_eject_line_and_the_batch_ends() {
    let w = bad_world("lane-snapshot-push");
    w.on_develop("T01", "a.txt", "a\n");
    std::fs::write(w.common.join("push-fail"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["kind"], "integrate");
    assert_eq!(entries[0]["why"], "push");
    assert!(of(&w, "eject").is_empty());
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
    assert!(of(&w, "owed").last().unwrap()["line"]
        .as_str()
        .unwrap()
        .contains("push failed twice"));
}

// A first-pass hold of the task the `waits` file names first unless the landing's set also holds the one it names second (464 T12):
// `waits-text` printed, the landing red - the hold a prefix meets that cuts off the task its change waits for.
const WAITS: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/waits\" ]; then a=$$(cut -d' ' -f1 \"$$c/waits\"); b=$$(cut -d' ' -f2 \"$$c/waits\"); case \" $(T) \" in *\" $$a \"*) case \" $(T) \" in *\" $$b \"*) ;; *) cat \"$$c/waits-text\"; exit 1;; esac;; esac; fi\n";

// A prefix whose landing the first pass holds is no red prefix (464 T12): it is gated alone, never pushed, and the bisection ejects
// the bad change - not the held one at the chain's head.
#[test]
fn a_prefix_the_first_pass_holds_is_gated_alone_not_read_red_and_the_bad_change_is_ejected() {
    let w = bad_world("lane-snapshot-bisect-held");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(
        &w.clone,
        "Makefile",
        &makefile.replace("land:\n", &format!("land:\n{WAITS}")),
    );
    git(&w.clone, &["commit", "-qam", "the waits stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "c.txt", "c\n");
    let four = w.on_develop("T04", "d.txt", "d\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    // T01 is held wherever the set lacks T04: every prefix shorter than the chain
    std::fs::write(w.common.join("waits"), "T01 T04\n").unwrap();
    std::fs::write(w.common.join("waits-text"), HOLD.replace("@T@", "T01")).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{ejects:?}");
    assert_eq!(ejects[0]["change"], json!(t03));
    // each held prefix gated alone (make done), green at k = 2, red at k = 3
    let gated: Vec<(Value, Value)> = of(&w, "run")
        .into_iter()
        .filter(|x| x["gate"] == "done")
        .map(|x| (x["k"].clone(), x["code"].clone()))
        .collect();
    assert_eq!(gated, [(json!(2), json!(0)), (json!(3), json!(2))]);
    let pushes = of(&w, "push");
    assert_eq!(pushes.len(), 1, "{pushes:?}");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two, four]));
    assert_eq!(landed[0]["ejected"], json!([t03]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", "c.txt"));
    assert!(tree_holds(&w, "origin/main", "f/T01.txt"));
}

// A candidate that cannot merge `origin/main` files its ONE `integrate` entry and ends its batch; the next poll forms no batch while
// neither `develop` nor `origin/main` has moved (464 T11: a batch formed and ended on every poll), and forms one as soon as main moves.
#[test]
fn a_snapshot_that_cannot_merge_main_waits_until_develop_or_main_moves() {
    let w = world("lane-snapshot-unmerged");
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    put(&w.clone, "a.txt", "z\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main writes a.txt too"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "main");
    // 464 T51: both ends named, a conflict's files and its merge, so the queue closes it once staging holds both
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let d = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    assert_eq!(entries[0]["main"], json!(main.trim()), "{entries:?}");
    assert_eq!(entries[0]["snapshot"], json!(d.trim()), "{entries:?}");
    assert_eq!(entries[0]["units"], json!(["a.txt"]));
    assert!(
        entries[0]["attempt"]
            .as_str()
            .unwrap()
            .starts_with("git merge of origin/main "),
        "{entries:?}"
    );
    assert!(
        w.owed()[0].contains("does not merge clean with origin/main"),
        "{:?}",
        w.owed()
    );
    // neither tip moved: no batch, one `declines` line naming the wait (477 T314), said once
    let lines = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), lines + 1);
    let why = w.lane().pop().unwrap()["why"].as_str().unwrap().to_owned();
    assert!(
        why.contains("does not merge clean with origin/main"),
        "{why}"
    );
    // main moves (still in conflict): the next snapshot forms at once and files its own entry
    put(&w.clone, "b.txt", "b\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main moves"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(repairs::read(&w.common).len(), 2);
    assert_eq!(step(&l), Ok(false));
}

// A TAKE-MAIN IN FLIGHT (468 T136): `staging` has taken `origin/main` (a merge settling the conflict) and `develop` has not yet - the
// correctness tier has not moved it - so no batch is formed, no repair filed and no line written (lane-138 r189, lane-140 r192,
// lane-141 r193 on 2026-12-03, each a dead batch and a wake); once `develop` holds the taken main its snapshot lands.
#[test]
fn a_snapshot_waits_while_staging_holds_a_taken_main_develop_does_not_yet() {
    let w = world("lane-snapshot-take-main-in-flight");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    put(&w.clone, "a.txt", "z\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main writes a.txt too"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    // the take-main: main merged into staging, the conflict settled as develop has it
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
    git(
        &w.clone,
        &["update-ref", "refs/heads/staging", taken.trim()],
    );
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert!(
        repairs::read(&w.common).is_empty(),
        "{:?}",
        repairs::read(&w.common)
    );
    // 477 T314: its one line the decline's, the taking in flight
    assert_eq!(w.lane().len(), 1, "{:?}", w.lane());
    let why = w.lane()[0]["why"].as_str().unwrap().to_owned();
    assert!(why.starts_with("a taking of origin/main "), "{why}");
    assert!(why.ends_with("(468 T136, T150)"), "{why}");
    // the correctness tier moves develop to the taken main: the snapshot forms and lands
    git(
        &w.clone,
        &["update-ref", "refs/heads/develop", taken.trim()],
    );
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
    assert!(repairs::read(&w.common).is_empty());
}

// A TAKE-MAIN CONFLICT OPEN (468 T150): the correctness tier's taking of `origin/main` stopped in a conflict and filed its repair
// (2026-12-04 r204), so `staging` lacks main; `develop`'s snapshot, which does not merge clean with main either, forms no batch and
// files no integrate repair behind it (r205) while that repair is open - once it is answered, the lane's own reading stands again.
#[test]
fn a_snapshot_files_no_integrate_repair_while_a_take_main_conflict_is_open() {
    let w = world("lane-snapshot-take-main-open");
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    put(&w.clone, "a.txt", "z\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main writes a.txt too"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    let main = main.trim();
    // the tier's taking filed its conflict: the entry and its take-main line, as take_main's `filed` writes them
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
    let now = "2026-12-04T06:36:15Z";
    let r = l7r_shared::lane_log::write::file(&w.common, now, &e).unwrap();
    let took = json!({"main": main, "conflict": ["a.txt"], "repair": r});
    l7r_shared::lane_log::write::append(&w.common, now, "take-main", &took).unwrap();
    let l = lane_of(&w);
    let lines = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(step(&l), Ok(false));
    assert_eq!(
        repairs::read(&w.common).len(),
        1,
        "{:?}",
        repairs::read(&w.common)
    );
    // 477 T314: one `declines` line, said once
    assert_eq!(w.lane().len(), lines + 1, "{:?}", w.lane());
    // the repair answered (mooted): the lane files its own entry as before
    let moot = json!({"utc": now, "event": "moot", "repair_of": r});
    let pool = w.common.join("builder-pool.log");
    let text = std::fs::read_to_string(&pool).unwrap_or_default();
    std::fs::write(&pool, format!("{text}{moot}\n")).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(repairs::read(&w.common).len(), 2);
}

// RED FIRST (477 T136): the correctness tier's taking of an EARLIER tip of main stopped in conflict and its repair is open (r337,
// main 06ee6ac80d), then main moved (7518ab69c0) before the tier took it again - `develop`'s snapshot met the same conflict and
// filed r339 at 18:32:30Z, 24 s before the tier's own r340 for the new tip, and a builder spent 13 minutes on it. Any open taking
// holds the batch, whichever tip of main it took.
#[test]
fn a_snapshot_files_no_integrate_repair_while_a_taking_of_an_earlier_main_is_open() {
    let w = world("lane-snapshot-take-earlier-main-open");
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    put(&w.clone, "a.txt", "z\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main writes a.txt too"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let earlier = git(&w.clone, &["rev-parse", "origin/main"]);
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
    let now = "2026-12-07T18:26:05Z";
    let r = l7r_shared::lane_log::write::file(&w.common, now, &e).unwrap();
    let took = json!({"main": earlier, "conflict": ["a.txt"], "repair": r});
    l7r_shared::lane_log::write::append(&w.common, now, "take-main", &took).unwrap();
    // main moves on, still in conflict, before the tier takes it again
    put(&w.clone, "b.txt", "b\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main moves"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let l = lane_of(&w);
    let lines = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(
        repairs::read(&w.common).len(),
        1,
        "{:?}",
        repairs::read(&w.common)
    );
    // 477 T314: one `declines` line
    assert_eq!(w.lane().len(), lines + 1, "{:?}", w.lane());
    assert_eq!(w.lane().pop().unwrap()["event"], "declines");
}

// A change that merges with `origin/main` only beside a held one is held out with it (468 T176; until then 464 T29's cut prefix that
// could not merge main, an `integrate` entry and the quiet rule's own recheck): its pick onto main stops without the held change, so
// it is read as built on it, the batch ends as the hold's with nothing landed and no entry filed, and once the hold clears develop's
// whole snapshot - which merges clean - lands.
#[test]
fn a_change_that_merges_main_only_beside_a_held_one_is_held_out_with_it_until_the_hold_clears() {
    let w = world("lane-snapshot-cut-unmerged");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "a.txt", "z\n");
    // main writes a.txt as T02 leaves it: develop's tip merges clean, T01 alone does not
    put(&w.clone, "a.txt", "z\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "main writes a.txt too"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.held("T02");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let out = of(&w, "held-out");
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[0]["built_on"], json!([one]));
    assert!(repairs::read(&w.common).is_empty());
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([]));
    // the held change first, then the one built on it: the hold's line names T02 as held
    assert_eq!(landed[0]["hold"]["held"], json!([two, one]));
    assert!(
        w.owed()[0].contains("its first change, 461 T02, is held"),
        "{:?}",
        w.owed()
    );
    // neither tip moved and the recheck not yet due: no batch, one `declines` line (477 T314)
    let lines = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), lines + 1);
    // the recheck, the hold cleared: develop's whole snapshot lands
    std::fs::remove_file(w.common.join("refuse-T02")).unwrap();
    let later = || 1000.0 + crate::runner::run::snapshot::HOLD_RECHECK_S + 1.0;
    assert_eq!(step(&lane_at(&w, &later)), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[1]["landed"], json!([one, two]));
    assert_eq!(w.origin_holds("a.txt"), "z");
    assert!(repairs::read(&w.common).is_empty());
}

mod base;
mod busy_gate;
mod disk_floor;
mod edges;
mod ejected;
mod gm_cut;
mod hunks;
mod own;
mod recheck;
mod rides;
mod spec_cut;
mod superseded;
