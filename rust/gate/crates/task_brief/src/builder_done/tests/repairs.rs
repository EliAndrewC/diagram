// The lane's repair entries at the builders' end (461 T16, T67, T95, T96; moved out of `tests.rs` at the 1,000-line bar): a repair
// briefed and answered by its done, an arbiter's repair's reading, an integrate repair's conflict left in the tree, a repair of
// several changes stacked and handed in as one, and a cold handout building on its done commits.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};

use super::{applier, done, held};
use crate::builder_tree::{self, Env};
use crate::world::{common_of, pool_of, words};

// The lane's files for one ejected change of T01: its repair entry and its `eject` line.
fn ejected(root: &Path, sha: &str) {
    let lane = common_of(root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{sha}\"], \"batch\": \"9001-1\", \"why\": \"red\", \"units\": [\"rust/x test\"], \"attempt\": \"/c/.git/l7r-lane/attempts/9001-1-1.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"batch\": \"9001-1\", \"change\": \"{sha}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
}

// 461 T16 (D7, US4): an ejected change's repair entry is the next dispatch, ahead of a READY queue entry; its brief names the
// gate's output and the change, its handout builds on the ejected commit, and its done answers the entry (`repair_of`) and
// supersedes the ejected ref - after which no command offers it again.
#[test]
fn a_repair_entry_is_dispatched_first_briefed_with_the_gate_s_output_and_answered_by_its_done() {
    let (dir, root, mut e, b1) = held("done-repair", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: the change", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    ejected(&root, &sha);
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T02 fix files=scripts/a.py\nT03 fix files=scripts/b.py\n",
    );
    // another builder's done: its step 1 names the repair before the queue's READY T03
    builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    put(&b1, "scripts/a.py", "a = 1\n");
    let said = done(&b1, &e, "T02", "9001 T02: two", "");
    assert_eq!(said.code, 0);
    let first = format!("  1. make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/x\" REPAIR=r1   (9001 T01 (repair r1), the lane ejected {} from batch 9001-1 (red); the gate's output /c/.git/l7r-lane/attempts/9001-1-1.log - a FRESH builder, never one kept past its report: the scheduling policy's pick - an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share))\n", &sha[..10]);
    assert!(said.stdout.contains(&first), "{}", said.stdout);
    let brief = |a: &[&str]| crate::builder_brief::run(&words(a), &root, &e, "");
    // a repair no open entry has, or briefed as another task's, is refused before any tree is taken
    let none = brief(&["T01", "9001", "fix", "", "", "", "", "", "", "r9"]);
    assert!(
        none.stderr
            .starts_with("builder-brief: refused - REPAIR=r9 is no open repair entry of the lane"),
        "{}",
        none.stderr
    );
    let other = brief(&["T03", "9001", "fix", "", "", "", "", "", "", "r1"]);
    assert!(other.stderr.contains("REPAIR=r1 is 9001 T01 (repair r1) of kind fix, not this brief's: brief it as filed\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/x\" REPAIR=r1\n"), "{}", other.stderr);
    // 499 T77: the repair's task briefed with no REPAIR=, alone or in a bundle, is refused with the entry's command (r673's b1);
    // a task no open entry names is not held by it
    for t in ["T01", "T03,T01"] {
        let bare = brief(&[t, "9001", "fix"]);
        assert_eq!(bare.code, 2, "{}", bare.stderr);
        assert!(bare.stderr.starts_with("builder-brief: refused - 9001 T01 is a task of the lane's open repair 9001 T01 (repair r1): brief it with its REPAIR=, or its tick is refused for the ejection the repair answers (499 T77). Brief the entry as filed, a task beside it in a brief of its own:\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/x\" REPAIR=r1\n"), "{}", bare.stderr);
    }
    assert!(crate::builder_brief::repair_of::unbriefed(
        "9001",
        &["T03".to_owned(), "9002:T01".to_owned()],
        &common_of(&root)
    )
    .is_none());
    assert!(crate::builder_brief::repair_of::unbriefed(
        "9002",
        &["9001:T01".to_owned()],
        &common_of(&root)
    )
    .is_some());
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 0);
    // the repair's brief: the gate's output and the change named, the ejected commit applied in the tree uncommitted
    let r = brief(&["T01", "9001", "fix", "", "", "rust/x", "", "", "", "r1"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = format!("REPAIR r1 (batch 9001-1, red): the lane ejected {}, applied in your tree uncommitted - fix it on top. Read first: the gate's output /c/.git/l7r-lane/attempts/9001-1-1.log\n", &sha[..10]);
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    assert!(
        r.stderr
            .contains("builder-tree: it builds on refs/l7r/done/9001-T01"),
        "{}",
        r.stderr
    );
    // 462 T599: a repair's shape is its REPAIR line's, so no SHAPE line
    assert!(!r.stdout.contains("SHAPE:"), "{}", r.stdout);
    // still under the prefix guard's 2,000 characters with the repair's line (the fixture's checkout read as `/diagram`)
    let n = r
        .stdout
        .replace(
            &*common_of(&root).parent().unwrap().to_string_lossy(),
            "/diagram",
        )
        .chars()
        .count();
    assert!(n < 2000, "{n}\n{}", r.stdout);
    let tree = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert!(git(&tree, &["status", "--porcelain"]).contains("scripts/n.py"));
    // its done answers the entry and supersedes the ejected ref
    put(&tree, "scripts/n.py", "n = 2\n");
    let fixed = done(&root, &e, "T01", "9001 T01: the repair", "");
    assert_eq!(fixed.code, 0, "{}", fixed.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let last = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    assert!(last.contains("\"repair_of\":\"r1\""), "{last}");
    assert_ne!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
    assert!(l7r_queue::builder_queue::repairs::open(&common_of(&root)).is_empty());
    assert!(!fixed.stdout.contains("REPAIR=r1"), "{}", fixed.stdout);
}

// 461 T67 (T18's `file_ruled`): a repair entry of why `arbiter` carries the trigger as its `attempt`, which is no file - its
// brief and its offer name the ruling's row in the clone's `specs/<spec>/arbiter.jsonl` and the batch `stop` line's two attempt
// files instead.
#[test]
fn an_arbiter_repair_is_briefed_with_its_ruling_s_row_and_the_two_red_attempts() {
    let (dir, root, mut e, b1) = held("done-arbiter", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: the change", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    let lane = common_of(&root).join("l7r-lane");
    let (a1, a2) = (
        lane.join("attempts/9001-1-2.log"),
        lane.join("attempts/9001-3-1.log"),
    );
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{sha}\"], \"batch\": \"9001-3\", \"why\": \"arbiter\", \"units\": [\"continue: fix the test\"], \"attempt\": \"ask:lane-T01\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-11-26T11:00:00Z\", \"event\": \"stop\", \"batch\": \"9001-3\", \"why\": \"arbiter\", \"trigger\": \"ask:lane-T01\", \"spec\": \"9001-x\", \"tasks\": [\"T01\"], \"held\": [\"{sha}\"], \"attempts\": \"{} {}\"}}\n{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"of_batch\": \"9001-3\", \"change\": \"{sha}\", \"repair\": \"r1\", \"why\": \"arbiter\"}}\n", a1.display(), a2.display()));
    put(&root, "specs/9001-x/arbiter.jsonl", "{\"trigger\": \"ask:other\", \"ruling\": \"accept\"}\n{\"trigger\": \"ask:lane-T01\", \"ruling\": \"continue\", \"what\": \"fix the test\"}\n");
    // named from the coordinator's tree, the first attempt by its path in the common directory, the second by its file name
    let ruled = format!("the ruling of ask:lane-T01 and the red attempts, in {}: specs/9001-x/arbiter.jsonl line 2, {} 9001-3-1.log", root.display(), a1.display());
    let next = crate::builder_queue::run("builder-next", &words(&["9001"]), &root, "", 3).stdout;
    // a ruling's unit names no crate, though its last word is a step's (`test`)
    let offered = format!("builder-next: 9001 T01 (repair r1), the lane ejected {} from batch 9001-3 (arbiter); {ruled} - a FRESH builder, never one kept past its report, the scheduling policy's pick (an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share)), overlapping no task in flight:\n  make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1\n", &sha[..10]);
    assert!(next.contains(&offered), "{next}");
    let r = crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let said = format!("REPAIR r1 (batch 9001-3, arbiter): the lane ejected {}, applied in your tree uncommitted - fix it on top. Read first: {ruled}\n", &sha[..10]);
    let out = &r.stdout;
    assert!(out.contains(&said), "{out}");
    assert!(!r.stdout.contains("output first: ask:"), "{}", r.stdout);
    // still under the prefix guard's 2,000 characters with the ruling's and the attempts' paths (read as a real tree's)
    let n = r
        .stdout
        .replace(
            &*common_of(&root).parent().unwrap().to_string_lossy(),
            "/diagram",
        )
        .chars()
        .count();
    assert!(n < 2000, "{n}\n{}", r.stdout);
}

// The no-commit carry's door as its contract stands (461 T96): refused where the tree holds staged paths and `--stacked` is not
// given, as `land --carry --no-commit` refuses them; then `git cherry-pick -n` of its last word.
pub(super) fn stacking(dir: &Path) -> Vec<String> {
    applier(
        dir,
        "eval last=\\${$#}\nif [ \"$4\" != --stacked ] && ! git diff --cached --quiet; then echo 'carry: refused - nothing applied: 1 staged path(s) stand uncommitted' >&2; exit 2; fi\nexec git cherry-pick -n \"$last\"",
    )
}

// T01 and T02 each with a done commit of its own (`scripts/n.py`, `scripts/m.py`), each built in `b1` and handed in apart.
pub(super) fn two_dones(root: &Path, e: &Env, b1: &Path) -> (String, String) {
    put(b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(root, e, "T01", "9001 T01: one", "").code, 0);
    builder_tree::run(&words(&["take", "T02", "9001"]), root, e);
    put(b1, "scripts/m.py", "m = 1\n");
    assert_eq!(done(root, e, "T02", "9001 T02: two", "").code, 0);
    let rev = |r: &str| git(root, &["rev-parse", r]);
    (rev("refs/l7r/done/9001-T01"), rev("refs/l7r/done/9001-T02"))
}

// 461 T96: a repair ejecting several changes is handed out with each applied in order, one over the other, uncommitted - the second
// `--stacked` - and its builder hands all of them in as ONE commit, which supersedes every ejected ref and answers the entry. The
// same stacking hands out a plain bundle whose tasks each have a done commit (`make builder-brief T="T550 T301"`, 2026-11-28).
#[test]
fn a_repair_of_two_changes_is_handed_out_stacked_and_handed_in_as_one_commit() {
    let (dir, root, mut e, b1) = held("done-repair-two", "T01");
    e.apply = stacking(&dir);
    let (one, two) = two_dones(&root, &e, &b1);
    let lane = common_of(&root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\", \"T02\"], \"kind\": \"fix\", \"ejected\": [\"{one}\", \"{two}\"], \"batch\": \"9001-1\", \"why\": \"unplaced\", \"units\": [], \"attempt\": \"/c/a.log\"}}\n"));
    put(&lane, "lane.jsonl", &[&one, &two].map(|c| format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"batch\": \"9001-1\", \"change\": \"{c}\", \"repair\": \"r1\", \"why\": \"unplaced\"}}\n")).concat());
    // RED FIRST: the second apply was refused for the first's staged path, the tree put back and no tree handed out
    let r = crate::builder_brief::run(
        &words(&["T01,T02", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let said = format!("REPAIR r1 (batch 9001-1, unplaced): the lane ejected {} {}, applied in your tree uncommitted in order, one over the other, handed in as ONE commit - fix it on top. Read first: the gate's output /c/a.log\n", &one[..10], &two[..10]);
    assert!(r.stdout.contains(&said), "{}", r.stdout);
    for t in ["T01", "T02"] {
        let built = format!("builder-tree: it builds on refs/l7r/done/9001-{t} (");
        assert!(r.stderr.contains(&built), "{}", r.stderr);
    }
    // the second asked stacked, the first not (oldest first by author time, the sha breaking the fixture's one-second tie)
    let args = std::fs::read_to_string(dir.join("apply.sh.args")).unwrap();
    let stacked = |c: &str| args.ends_with(&format!("--no-commit\n--stacked\n\n{c}\n"));
    assert!(stacked(&one) || stacked(&two), "{args}");
    assert_eq!(
        git(&b1, &["status", "--porcelain"]),
        "A  scripts/m.py\nA  scripts/n.py"
    );
    // handed in as one: one commit of both changes and the fix, both refs at it, the entry answered
    put(&b1, "scripts/n.py", "n = 2\n");
    let fixed = done(&root, &e, "T01,T02", "9001 T01 T02: the repair", "");
    assert_eq!(fixed.code, 0, "{}", fixed.stderr);
    let (a, b) = (
        git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]),
        git(&root, &["rev-parse", "refs/l7r/done/9001-T02"]),
    );
    assert_eq!(a, b);
    assert!(a != one && a != two);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &a]),
        "scripts/m.py\nscripts/n.py"
    );
    assert!(l7r_queue::builder_queue::repairs::open(&common_of(&root)).is_empty());
}

// Found by 461 T96: a COLD handout - no pool tree free, a new one made - builds on its tasks' done commits as a warm one does;
// it applied none, so its builder started without the work its brief said stood applied.
#[test]
fn a_cold_handout_builds_on_its_task_s_done_commit_as_a_warm_one_does() {
    let (dir, root, mut e, b1) = held("done-cold-builds-on", "T01");
    e.apply = stacking(&dir);
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: one", "").code, 0);
    builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    let cold = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    let b2 = PathBuf::from(cold.stdout.trim());
    assert_ne!(b2, b1);
    assert!(cold.stderr.contains("is NEW and held by 9001 T01: COLD"));
    assert!(cold
        .stderr
        .contains("builder-tree: it builds on refs/l7r/done/9001-T01 ("));
    assert_eq!(git(&b2, &["status", "--porcelain"]), "A  scripts/n.py");
}

// ...and a cold handout whose apply does not end verified hands its new tree out to no one.
#[test]
fn a_cold_handout_whose_apply_does_not_end_verified_is_refused_and_released() {
    let (dir, root, mut e, b1) = held("done-cold-refused", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: one", "").code, 0);
    builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    e.apply = applier(&dir, "exit 1");
    let refused = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(refused.code, 2);
    assert!(
        refused.stderr.contains("is NEW and held by 9001 T01: COLD"),
        "{}",
        refused.stderr
    );
    assert!(refused
        .stderr
        .contains("the handout could not build on refs/l7r/done/9001-T01"));
    assert!(!pool_of(&root)
        .iter()
        .any(|t| t.tasks.iter().any(|x| x == "T01")));
}

// 461 T95: an `integrate` repair (T25's carry stopped in conflict) is offered and briefed as a fix with its carry's log and its
// conflicting files; its handout leaves the conflict in the tree, unmerged, for its builder; resolved and added, its done answers
// the entry. A plain handout over the same conflict is refused, the tree put back.
#[test]
fn an_integrate_repair_is_briefed_as_a_fix_its_conflict_left_in_the_tree() {
    let (dir, root, mut e, b1) = held("done-integrate", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: the change", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // main moved under it: the change no longer applies clean
    commit(&root, "scripts/n.py", "n = 3\n");
    let lane = common_of(&root).join("l7r-lane");
    // the carry's log where the lane keeps it, so the block's length is measured with a real tree's path
    let log = format!(
        "{}/l7r-lane/attempts/9001-1-carry-{}.log",
        common_of(&root).display(),
        &sha[..10]
    );
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"integrate\", \"ejected\": [\"{sha}\"], \"batch\": \"9001-1\", \"why\": \"conflict\", \"units\": [\"scripts/n.py\"], \"attempt\": \"{log}\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"batch\": \"9001-1\", \"change\": \"{sha}\", \"repair\": \"r1\", \"why\": \"conflict\"}}\n"));
    let read = format!("the carry's log {log}; in conflict: scripts/n.py");
    // RED FIRST: passed over as "no kind make builder-brief takes yet: brief its builder by hand"
    let next = crate::builder_queue::run("builder-next", &words(&["9001"]), &root, "", 3).stdout;
    let offered = format!("builder-next: 9001 T01 (repair r1), the lane ejected {} from batch 9001-1 (conflict); {read} - a FRESH builder, never one kept past its report, the scheduling policy's pick (an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share)), overlapping no task in flight:\n  make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1\n", &sha[..10]);
    assert!(next.contains(&offered), "{next}");
    // a plain handout over the conflict: refused, the tree put back free
    let plain = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(plain.code, 2, "{}", plain.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    let brief = || {
        crate::builder_brief::run(
            &words(&["T01", "9001", "fix", "", "", "", "", "", "", "r1"]),
            &root,
            &e,
            "",
        )
    };
    // an owed repair's brief is never a departure (461 T234, reversing T82 on T95's handout): with the record giving feature 9002
    // every builder, the integrate repair's brief is still taken with no SCHED_OK ground - its batch's critical path first of all
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n",
    );
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let r = brief();
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("departs"), "{}", r.stderr);
    std::fs::remove_dir_all(root.join("specs/9002-y")).unwrap();
    std::fs::remove_file(root.join("docs/settings/builder-policy.txt")).unwrap();
    let said = format!("REPAIR r1 (batch 9001-1, integrate: carry in conflict): the lane ejected {}, applied in your tree uncommitted - resolve what stands unmerged, `git add` it, make it green. Read first: {read}\n", &sha[..10]);
    assert!(r.stdout.contains(&said), "{}", r.stdout);
    // 462 T589: a fix's block names no consult and no coverage-as-you-go line
    assert!(r.stdout.contains("\nMake no advisor (consult) call.\n"));
    assert!(!r.stdout.contains("as if coverage ran"));
    // 464 T86: an integrate repair names no red, so no coverage note
    assert!(!r.stdout.contains("coverage repair"), "{}", r.stdout);
    assert!(r.stderr.contains("not yet carried: applied onto the clone's HEAD uncommitted, IN CONFLICT - left unmerged for the builder: scripts/n.py (resolve each, `git add` it; the builder's done supersedes it)\n"), "{}", r.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "AA scripts/n.py");
    let n = r
        .stdout
        .replace(
            &*common_of(&root).parent().unwrap().to_string_lossy(),
            "/diagram",
        )
        .chars()
        .count();
    assert!(n < 2000, "{n}\n{}", r.stdout);
    // resolved and added, its done answers the entry and supersedes the ejected ref
    put(&b1, "scripts/n.py", "n = 4\n");
    git(&b1, &["add", "--", "scripts/n.py"]);
    let fixed = done(&root, &e, "T01", "9001 T01: integrated", "");
    assert_eq!(fixed.code, 0, "{}", fixed.stderr);
    assert_ne!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
    assert!(l7r_queue::builder_queue::repairs::open(&common_of(&root)).is_empty());
}

// 461 T193: a hand-in before the rest is applied is refused, nothing done - its done would supersede the rest's ref and drop its
// change; the refusal names the change, its file untouched and the line to run.
fn early_hand_in_refused(root: &Path, e: &Env, (rest, sha, later): (&Path, &str, &str), two: &str) {
    let early = done(root, e, "T01,T02", "9001 T01 T02: integrated", "");
    assert_eq!(early.code, 2, "{}", early.stderr);
    let refusal = format!(
        "the integrate repair's rest {} stands and its change {} is not in the tree ({later} unchanged)",
        rest.display(),
        &sha[..10]
    );
    assert!(early.stderr.contains(&refusal), "{}", early.stderr);
    let line = format!("make carry-stacked COMMIT={sha}");
    assert!(early.stderr.contains(&line), "{}", early.stderr);
    assert_eq!(git(root, &["rev-parse", "refs/l7r/done/9001-T02"]), two);
}

// 461 T102: an integrate repair of two changes whose FIRST apply conflicts (main moved under both) is handed out, not refused -
// the apply stops at that change, its paths left unmerged, and the rest named for the builder to apply stacked once it is
// resolved (a file of one command a change, which the block names); every change is logged `builds-on`, so the one done
// supersedes both refs. Before, only the LAST change's conflict was kept and an earlier one refused the handout.
#[test]
fn an_integrate_repair_whose_earlier_change_conflicts_is_handed_out_with_the_rest_to_apply() {
    let (dir, root, mut e, b1) = held("done-integrate-two", "T01");
    e.apply = stacking(&dir);
    let (one, two) = two_dones(&root, &e, &b1);
    // main moved under both changes: whichever is applied first stops in conflict
    commit(&root, "scripts/n.py", "n = 3\n");
    commit(&root, "scripts/m.py", "m = 3\n");
    let lane = common_of(&root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\", \"T02\"], \"kind\": \"integrate\", \"ejected\": [\"{one}\", \"{two}\"], \"batch\": \"9001-1\", \"why\": \"push\", \"units\": [\"scripts/n.py\"], \"attempt\": \"/c/a.log\"}}\n"));
    put(&lane, "lane.jsonl", &[&one, &two].map(|c| format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"batch\": \"9001-1\", \"change\": \"{c}\", \"repair\": \"r1\", \"why\": \"push\"}}\n")).concat());
    // RED FIRST: the first change's conflict refused the handout, the tree put back
    let brief = crate::builder_brief::run(
        &words(&["T01,T02", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(brief.code, 0, "{}", brief.stderr);
    for t in ["T01", "T02"] {
        let built = format!("builder-tree: it builds on refs/l7r/done/9001-{t} (");
        assert!(brief.stderr.contains(&built), "{}", brief.stderr);
    }
    assert!(
        brief
            .stderr
            .contains("IN CONFLICT - left unmerged for the builder: scripts/"),
        "{}",
        brief.stderr
    );
    let rest = builder_tree::tree_git_dir(&b1).unwrap().join("l7r-rest");
    let cmds = std::fs::read_to_string(&rest).unwrap();
    let (first, later) = if cmds.ends_with(&format!("={two}\n")) {
        ("scripts/n.py", "scripts/m.py")
    } else {
        ("scripts/m.py", "scripts/n.py")
    };
    assert_eq!(cmds.lines().count(), 1, "{cmds}");
    // through make, never the gate binary itself, which the make-only guard refuses (batch lane-23's review)
    let rest_sha = if cmds.ends_with(&format!("={two}\n")) {
        &two
    } else {
        &one
    };
    assert_eq!(cmds, format!("make carry-stacked COMMIT={rest_sha}\n"));
    let named = format!(
        "not applied yet, to apply stacked once the conflict is resolved and added: {} (",
        rest.display()
    );
    assert!(brief.stderr.contains(&named), "{}", brief.stderr);
    let todo = format!("resolve what stands unmerged, `git add` it, then run each line of {} in the tree in order, each the same way, make it green.", rest.display());
    assert!(brief.stdout.contains(&todo), "{}", brief.stdout);
    // under the prefix guard's 2,000 characters with a real tree's paths
    let count = brief
        .stdout
        .replace(
            &*common_of(&root).parent().unwrap().to_string_lossy(),
            "/diagram",
        )
        .chars()
        .count();
    assert!(count < 2000, "{count}\n{}", brief.stdout);
    assert_eq!(git(&b1, &["status", "--porcelain"]), format!("AA {first}"));
    // resolved and added, the rest applied stacked (in conflict too) and resolved: one done of both, both refs superseded
    put(&b1, first, "x = 4\n");
    git(&b1, &["add", "--", first]);
    early_hand_in_refused(&root, &e, (rest.as_path(), rest_sha.as_str(), later), &two);
    // the target the line names, a stand-in of the Makefile's: the door stacked, as `make carry-stacked` runs it
    let mk = dir.join("rest.mk");
    let door = e.apply.join(" ");
    put(
        &dir,
        "rest.mk",
        &format!("carry-stacked:\n\t{door} --stacked \"\" $(COMMIT)\n"),
    );
    let ran = std::process::Command::new("sh")
        .args(["-c", &cmds])
        .env("MAKEFILES", &mk)
        .current_dir(&b1)
        .output()
        .unwrap();
    assert!(!ran.status.success());
    // the line's target ran the door: the later change applied stacked, in conflict
    assert!(
        git(&b1, &["status", "--porcelain"]).contains(&format!("AA {later}")),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    put(&b1, later, "y = 4\n");
    git(&b1, &["add", "--", later]);
    let fixed = done(&root, &e, "T01,T02", "9001 T01 T02: integrated", "");
    assert_eq!(fixed.code, 0, "{}", fixed.stderr);
    let (t01, t02) = (
        git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]),
        git(&root, &["rev-parse", "refs/l7r/done/9001-T02"]),
    );
    assert_eq!(t01, t02);
    assert!(t01 != one && t01 != two);
    assert!(l7r_queue::builder_queue::repairs::open(&common_of(&root)).is_empty());
    // the next handout of the tree clears the file: a stale one would name another repair's changes
    builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    assert!(!rest.exists());
}

// 464 T129: a repair spanning features handed in as `T=T01,9002:T02 F=9001` (464 T111's brief) keeps each task's done ref under
// its own feature - `9002-T02`, never `9001-9002:T02`, a name git refuses, so the second task had no ref at all - the done line's
// detail as written, read by its own feature downstream.
#[test]
fn a_task_of_another_feature_is_kept_under_its_own_feature_s_done_ref() {
    let (_dir, root, e, b1) = held("done-spanning", "T01,9002:T02");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(
            &b1,
            &e,
            "T01,9002:T02",
            "9001 T01, 9002 T02: the repair",
            ""
        )
        .code,
        0
    );
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9002-T02"]), sha);
    assert_eq!(
        super::refs(&root),
        "refs/l7r/done/9001-T01\nrefs/l7r/done/9002-T02"
    );
}
