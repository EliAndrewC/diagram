// A batch's fix-up handed in (461 T155): one commit on the batch as carried, the batch's ref moved onto it - no done ref, no
// hand-in line - the first pass asked over its delta, an engine edit ruled on by it (461 T168), and each way it refuses with the work left in the
// tree.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::{write_executable, Reply};
use l7r_queue::builder_queue::repairs;

use super::phases::{named, steps};
use super::{
    at_hand_in, clear, commit, handed, has, held, holds, key, pass, pool, tool, Asked, DONE,
    SCRATCH,
};

pub(super) const AT: &str = "refs/l7r/batch/9001-1";

// [`pool`]'s world with batch 9001-1 awaiting its fix-up (repair r1), kept at [`AT`], the tree handed out there and briefed as
// `fixup` for it; the batch's base beside them.
pub(super) fn awaiting(tag: &str) -> (TempDir, PathBuf, PathBuf, String) {
    let (dir, root, tree) = pool(tag);
    // the batch as carried: a commit the clone's HEAD does not hold
    let files = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &files, "-p", "HEAD", "-m", "as carried"],
    );
    git(&root, &["update-ref", AT, &base]);
    git(&tree, &["checkout", "-q", "--detach", &base]);
    put(
        &root,
        ".git/l7r-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/a.log\"}\n",
    );
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{AT}\", \"carried\": [\"aaa\"]}}\n"),
    );
    // the batch's own hand-in, and the fix-up's brief
    put(
        &root,
        ".git/builder-pool.log",
        &format!("{{\"event\": \"done\", \"detail\": \"9001 T01\", \"commit\": \"aaa\", \"handed_in\": true}}\n{{\"event\": \"brief\", \"tree\": \"{}\", \"detail\": \"9001 T01\", \"kind\": \"fixup\", \"repair\": \"r1\"}}\n", tree.display()),
    );
    (dir, root, tree, base)
}

// The fix-up's test file: tooling, which no claim walks.
const REACH: &str = "rust/gate/crates/x/tests/reach.rs";

// A refusal with nothing handed in: the ref still at the base, no done ref, the tree held, its work uncommitted there.
fn refused(root: &Path, tree: &Path, base: &str, said: &Reply, code: i32, why: &str) {
    assert_eq!((said.code, said.stdout.as_str()), (code, ""));
    has(&said.stderr, why);
    assert_eq!(git(root, &["rev-parse", AT]), base);
    assert!(!holds(root, DONE) && held(root));
    assert!(!git(tree, &["status", "--porcelain"]).is_empty());
}

#[test]
fn a_fix_up_s_hand_in_is_one_commit_on_the_batch_moved_onto_its_ref() {
    let (_dir, root, tree, base) = awaiting("fixup-hand-in");
    put(&tree, REACH, "fn reach() {}\n");
    // the first pass is asked once, of the fix-up's delta against the batch's base, as a fix-up
    let asked = std::cell::RefCell::new(Vec::new());
    let said = handed(&tree, "origin", &|a: &Asked| {
        let staged = git(a.tree, &["diff", "--cached", "--name-only", a.base]);
        let (base, kind, note) = (a.base.to_owned(), a.kind.to_owned(), a.note.to_owned());
        asked.borrow_mut().push((base, kind, note, staged));
        Vec::new()
    });
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let once = (
        base.clone(),
        "fixup".to_owned(),
        "9001 T01: the work".to_owned(),
        REACH.to_owned(),
    );
    assert_eq!(*asked.borrow(), [once]);
    // exactly what the lane's `fixup::arrived` reads: ONE commit on the ref whose first parent is the base
    let tip = git(&root, &["rev-parse", AT]);
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", AT]),
        "9001 T01: the work"
    );
    assert_eq!(git(&root, &["show", "--name-only", "--format=", AT]), REACH);
    let first = format!("hand-in: the batch's fix-up (repair r1, batch 9001-1) committed as ONE commit on the batch as carried, {}\nbuilder-done: {} committed as {} (\"9001 T01: the work\"), the batch's ONE fix-up: {AT} moved onto it", &base[..10], tree.display(), &tip[..10]);
    assert!(said.stdout.starts_with(&first), "{}", said.stdout);
    // no hand-in of the queue: no done ref, no scratch ref, no `handed_in` line - and the entry is answered, the tree free
    assert!(!holds(&root, DONE) && !holds(&root, SCRATCH));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let done = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    let want = format!("\"commit\":\"{tip}\",\"repair_of\":\"r1\"}}");
    assert!(done.ends_with(&want) && !done.contains("handed_in"));
    assert!(repairs::open(&root.join(".git")).is_empty());
    assert!(!held(&root));
    // 462 T610: a fix-up's steps are lined as a hand-in's are (464 T05 wrote only found and end, 15.6 s between)
    assert_eq!(
        steps(&root),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("settle", 0),
            ("first-pass", 0),
            ("commit", 0),
            ("swap", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
}

#[test]
fn a_fix_up_s_hand_in_refuses_with_the_work_left_in_the_tree() {
    let (_dir, root, tree, base) = awaiting("fixup-refused");
    // nothing to commit: the tree's own refusal
    let empty = handed(&tree, "origin", &clear);
    assert_eq!(empty.code, 2);
    has(&empty.stderr, "refused - nothing to commit in ");
    put(&tree, REACH, "fn reach() {}\n");
    // a commit git refuses: nothing committed, nothing left staged
    let hook = root.join(".git/hooks/pre-commit");
    write_executable(&hook, "#!/bin/sh\necho no >&2\nexit 1\n");
    let said = handed(&tree, "origin", &clear);
    refused(
        &root,
        &tree,
        &base,
        &said,
        1,
        "hand-in: git commit failed in ",
    );
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    std::fs::remove_file(&hook).unwrap();
    // a ref git will not move: the commit left unreferenced, the work back uncommitted on the base
    let hook = root.join(".git/hooks/reference-transaction");
    write_executable(
        &hook,
        "#!/bin/sh\n[ \"$1\" = prepared ] || exit 0\nwhile read -r old new name; do case \"$name\" in refs/l7r/batch/*) exit 1 ;; esac; done\nexit 0\n",
    );
    let said = handed(&tree, "origin", &clear);
    let why = format!(
        "hand-in: refused - nothing handed in: {AT} could not be moved from the batch's base "
    );
    refused(&root, &tree, &base, &said, 2, &why);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    std::fs::remove_file(&hook).unwrap();
    // a commit made by hand: HEAD is not the base
    commit(
        &tree,
        "by hand",
        &[("rust/x/tests/hand.rs", "fn hand() {}\n")],
    );
    put(&tree, "rust/x/tests/more.rs", "fn more() {}\n");
    let said = handed(&tree, "origin", &clear);
    let why = format!("a commit made by hand stands there. Put its work back uncommitted on the base (git -C {} reset -q --soft {base})", tree.display());
    refused(&root, &tree, &base, &said, 2, &why);
    // the batch's ref moved off its base: the entry is no longer open
    git(&tree, &["reset", "-q", "--soft", &base]);
    let other = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", AT, &other]);
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(
        &said.stderr,
        "was briefed as a batch's fix-up (repair r1), and that entry is no longer open",
    );
    has(
        &said.stderr,
        "make builder-tree-release T=T01 F=9001 frees it",
    );
    assert!(held(&root) && !holds(&root, DONE));
}

// FR-002: the fix-up's hand-in asks the first pass, and a commit it refuses is not moved onto the ref; answered, it is.
#[test]
fn a_fix_up_the_first_pass_refuses_is_not_moved_onto_the_ref() {
    let (_dir, root, tree, base) = awaiting("fixup-first-pass");
    put(&tree, REACH, "fn reach() {}\n");
    let said = handed(&tree, "origin", &|_: &Asked| {
        vec!["push-checks: file-scale: a file past the bar".to_owned()]
    });
    let why = format!("hand-in: refused by the first pass - nothing committed, {AT} still at the batch's base {}, the work left in {} uncommitted; answer each, then run it again (", &base[..10], tree.display());
    refused(&root, &tree, &base, &said, 2, &why);
    has(
        &said.stderr,
        "):\n  push-checks: file-scale: a file past the bar\n",
    );
    // nothing committed, nothing left staged, the entry still open
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(repairs::open(&root.join(".git")).len(), 1);
    // a pass that clears moves it
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    assert_eq!(git(&root, &["show", "--name-only", "--format=", AT]), REACH);
}

// 461 T168: a fix-up's engine edit - a test reaching an engine crate's lines, a lint fixed in its code - is no longer refused by its
// path: the first pass is asked over it as over any other edit, its claims and review gates ruling on what it owes (an owed claim,
// a declaration), a refusal said with the work left in the tree, a clear pass committed and moved onto the ref.
#[test]
fn a_fix_up_s_engine_edit_is_ruled_on_by_the_first_pass_not_refused_by_its_path() {
    let (_dir, root, tree, base) = awaiting("fixup-engine");
    let engine = ["rust/mode_a/tests/plan.rs", "rust/phases/src/seat.rs"];
    for path in engine {
        put(&tree, path, "fn moved() {}\n");
    }
    let owed =
        "claims-gate.sh: a claim owed (rust/phases/src/seat.rs::moved#seat): make claims-owed";
    let asked = std::cell::RefCell::new(Vec::new());
    let said = handed(&tree, "origin", &|a: &Asked| {
        asked
            .borrow_mut()
            .push(git(a.tree, &["diff", "--cached", "--name-only", a.base]));
        vec![owed.to_owned()]
    });
    let why = format!(
        "hand-in: refused by the first pass - nothing committed, {AT} still at the batch's base {}",
        &base[..10]
    );
    refused(&root, &tree, &base, &said, 2, &why);
    has(&said.stderr, &format!("\n  {owed}\n"));
    assert_eq!(asked.into_inner(), [engine.join("\n")]);
    // answered, it is committed whole and the ref moved onto it
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    let names = git(&root, &["show", "--name-only", "--format=", AT]);
    assert_eq!(names, engine.join("\n"));
}

// The REAL first pass asked as a fix-up (`pass`, `Land::fixup_refusals`): the delta-wide part alone - a task token no tasks file
// of the feature holds (a mixed batch's) refuses nothing, where a hand-in of that token cannot be asked at all; a gate's refusal
// over the delta against the batch's base is said; and a round arbiter's fix is none of a fix-up's.
#[test]
fn the_real_first_pass_asks_a_fix_up_the_delta_wide_part_and_no_task_s_rows() {
    let (fx, tree) = at_hand_in("fixup-real-pass");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    let tasks = ["T1".to_owned(), "462:T99".to_owned()];
    let asked = |kind: &'static str| Asked {
        tree: &tree,
        base: &base,
        feature: "449",
        tasks: &tasks,
        note: "449 T1: the fix-up",
        message: "449 T1: the fix-up",
        kind,
        staged: false,
    };
    assert_eq!(pass(&fx.land, &asked("fixup")), Vec::<String>::new());
    assert!(!pass(&fx.land, &asked("")).is_empty());
    // the gates and the push's table were asked, each over the delta against the base
    let log = fx.log();
    has(&log, &format!("{} {base}", tool("gates/plan-gate.sh")));
    has(&log, "push-checks");
    let line = format!("{} {base}", tool("gates/plan-gate.sh"));
    fx.answer(&line, "rc", "1");
    fx.answer(&line, "out", "a plan section moved - run make land again\n");
    assert_eq!(
        pass(&fx.land, &asked("fixup")),
        ["plan-gate.sh: a plan section moved - run make builder-done again"]
    );
    std::fs::remove_file(fx.stub.join(format!("{}.rc", key(&line)))).unwrap();
    let fix = super::super::Fix {
        triggers: " cap-3 ".to_owned(),
        note: "n".to_owned(),
        test: "t".to_owned(),
    };
    let why = super::super::pass_with(&fx.land, Some(&fix), &asked("fixup")).join("\n");
    has(
        &why,
        "ARBITER_FIX=cap-3: a batch's fix-up carries no round arbiter's fix",
    );
}

#[test]
fn a_fix_up_s_first_pass_says_each_delta_wide_refusal_and_a_pass_that_cannot_be_asked() {
    let (fx, tree) = at_hand_in("fixup-real-refusals");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    let tasks = ["T1".to_owned()];
    let asked = Asked {
        tree: &tree,
        base: &base,
        feature: "449",
        tasks: &tasks,
        note: "449 T1: the fix-up",
        message: "449 T1: the fix-up",
        kind: "fixup",
        staged: false,
    };
    // a stale exempt entry and the push's table, each said
    let stale = format!("{} coverage-exempt stale", tool("gates/l7r-gate.sh"));
    fx.answer(&stale, "out", "a.py\n");
    let push = format!(
        "{} push-checks {} --every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed",
        tool("gates/l7r-gate.sh"),
        tree.display()
    );
    fx.answer(&push, "rc", "1");
    fx.answer(&push, "err", "file-scale: a file past the bar\n");
    let said = pass(&fx.land, &asked);
    let both = [
        "docs/settings/coverage-exempt.json names 1 stale entry (a.py) - make coverage-exempt PRUNE=1"
            .to_owned(),
        "push-checks: file-scale: a file past the bar".to_owned(),
    ];
    assert_eq!(said, both);
    // a pass that cannot be asked (the stale check's words no UTF-8): said as a reason, never a clear
    fx.answer(&stale, "sh", "printf '\\377'; exit 0");
    let said = pass(&fx.land, &asked);
    assert_eq!(said.len(), 1);
    has(
        &said[0],
        "the first pass could not be asked: UnicodeDecodeError",
    );
    // a tree on a history main no longer shares: said alone
    git(&tree, &["checkout", "-q", "--orphan", "old"]);
    git(&tree, &["commit", "-qm", "the old history"]);
    let said = pass(&fx.land, &asked);
    assert_eq!(said.len(), 1);
    has(&said[0], "this tree's history shares no commit with main's");
}

// 461 T194: the first pass of a fix-up runs before its commit exists, so the review gate is told the message the commit will carry
// (`l7r_gate_core::pending_message::VAR`): an `Occasion:` line in `MSG` answers drawing or placement code the fix-up moved.
#[test]
fn a_fix_up_s_first_pass_tells_the_gates_the_message_its_commit_will_carry() {
    let (fx, tree) = at_hand_in("fixup-pending-message");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    let tasks = ["T1".to_owned()];
    let message = "449 T1: the fix-up\n\nOccasion: none: a test closing a gap\n";
    let asked = Asked {
        tree: &tree,
        base: &base,
        feature: "449",
        tasks: &tasks,
        note: "449 T1: the fix-up",
        message,
        kind: "fixup",
        staged: false,
    };
    let told = fx.dir.join("told");
    let line = format!("{} {base}", tool("gates/review-gate.sh"));
    let keep = format!(
        "printf '%s' \"${}\" > '{}'",
        l7r_gate_core::pending_message::VAR,
        told.display()
    );
    fx.answer(&line, "sh", &keep);
    assert_eq!(pass(&fx.land, &asked), Vec::<String>::new());
    assert_eq!(std::fs::read_to_string(&told).unwrap(), message);
}

// 468 T39 (lane-72, repair r112, 2026-12-01): the lane ended the batch as superseded - its changes all on origin/main by another
// route, its ref deleted - while its fix-up's builder still worked in the tree (held since 468 T38). The hand-in keeps that work:
// ONE commit on the tree's HEAD, kept under the tasks' done refs for a carry, the tree released - no first pass (the carry's
// landing asks it wherever the commit goes), no `handed_in` line (no batch is left to take it), the closed entry named answered.
#[test]
fn a_superseded_batch_s_fix_up_hand_in_keeps_its_work_for_a_carry_and_frees_the_tree() {
    let (_dir, root, tree, base) = awaiting("fixup-superseded");
    let ended = "{\"event\": \"landed\", \"batch\": \"9001-1\", \"landed\": [], \"ended\": {\"by\": \"the lane's runner\", \"why\": \"superseded\", \"on_main\": [\"aaa\"]}}\n";
    let lane = root.join(".git/l7r-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap();
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{text}{ended}"));
    git(&root, &["update-ref", "-d", AT]);
    put(&tree, REACH, "fn reach() {}\n");
    let asked = std::cell::Cell::new(0);
    let said = handed(&tree, "origin", &|_: &Asked| {
        asked.set(asked.get() + 1);
        Vec::new()
    });
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(asked.get(), 0);
    // the work is one commit on the batch as carried, kept at the task's done ref, its carry named
    let sha = git(&root, &["rev-parse", DONE]);
    assert_eq!(git(&root, &["rev-parse", &format!("{DONE}^")]), base);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", DONE]),
        REACH
    );
    let first = format!("hand-in: batch 9001-1 was ended by the lane as superseded (its changes all on origin/main by another route), so fix-up r1's work goes onto no batch: committed as {} on the batch as carried, {}, and kept for a carry\n", &sha[..10], &base[..10]);
    assert!(said.stdout.starts_with(&first), "{}", said.stdout);
    has(&said.stdout, &format!("kept at {DONE} for a carry"));
    has(&said.stdout, &format!("make carry COMMIT={sha}"));
    // no batch ref made again, no `handed_in` line, the tree free and clean
    assert!(!holds(&root, AT) && !held(&root));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let done = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    let want = format!("\"commit\":\"{sha}\",\"repair_of\":\"r1\"}}");
    assert!(
        done.ends_with(&want) && !done.contains("handed_in"),
        "{done}"
    );
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert_eq!(
        steps(&root),
        named(&[
            ("found", 0),
            ("ready", 0),
            ("settle", 0),
            ("commit", 0),
            ("keep", 0),
            ("end", 0)
        ])
    );
}

// 468 T58 (lane-79's r126 kept 13 s before lane-80's r127 was asked for the same reds, 2026-12-02): a superseded batch's fix-up
// the lane has FOLDED into a later batch's fix-up is kept off the done refs a carry spends - parked at `refs/l7r/fixup-ended/`
// under its batch, named as the later builder's head start - so no hand carry of it meets that builder's fix of the same reds.
#[test]
fn a_folded_fix_up_s_hand_in_is_parked_for_the_later_fix_up_never_left_to_a_carry() {
    let (_dir, root, tree, base) = awaiting("fixup-folded");
    lane_line(
        &root,
        "{\"event\": \"landed\", \"batch\": \"9001-1\", \"ended\": {\"why\": \"superseded\"}}",
    );
    lane_line(&root, "{\"event\": \"folded\", \"repair\": \"r1\", \"batch\": \"9001-1\", \"into\": \"r2\", \"into_batch\": \"9001-2\"}");
    git(&root, &["update-ref", "-d", AT]);
    put(&tree, REACH, "fn reach() {}\n");
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let kept = "refs/l7r/fixup-ended/9001-1";
    let sha = git(&root, &["rev-parse", kept]);
    assert_eq!(git(&root, &["rev-parse", &format!("{kept}^")]), base);
    assert!(!holds(&root, DONE) && !held(&root));
    has(&said.stdout, &format!("folded into fix-up r2 (batch 9001-2), which owes its reds now: parked at {kept}, off the done refs a carry spends ({DONE}) - no carry; r2's builder takes it as a head start: git cherry-pick -n {sha}"));
}

// 468 T39: a superseded batch's fix-up the tree cannot commit - nothing there, or a commit git refuses - is refused as any tree is,
// the tree held, the way to free it named.
#[test]
fn a_superseded_batch_s_fix_up_the_tree_cannot_commit_is_refused_the_tree_held() {
    let (_dir, root, tree, _base) = awaiting("fixup-superseded-empty");
    let lane = root.join(".git/l7r-lane/lane.jsonl");
    let text = std::fs::read_to_string(&lane).unwrap();
    let ended =
        "{\"event\": \"landed\", \"batch\": \"9001-1\", \"ended\": {\"why\": \"superseded\"}}\n";
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{text}{ended}"));
    git(&root, &["update-ref", "-d", AT]);
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(
        &said.stderr,
        "hand-in: batch 9001-1 was ended by the lane as superseded",
    );
    has(&said.stderr, "refused - nothing to commit in ");
    has(
        &said.stderr,
        "make builder-tree-release T=T01 F=9001 frees the tree",
    );
    assert!(held(&root) && !holds(&root, DONE));
    // a commit git refuses: nothing committed, nothing left staged, the tree still held
    put(&tree, REACH, "fn reach() {}\n");
    let hook = root.join(".git/hooks/pre-commit");
    write_executable(&hook, "#!/bin/sh\nexit 1\n");
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "so fix-up r1's work goes onto no batch; git commit failed in ",
    );
    assert_eq!(git(&tree, &["diff", "--cached", "--name-only"]), "");
    assert!(held(&root) && !holds(&root, DONE));
}

// [`awaiting`]'s world with its fix-up owed while the gate of attempt 1 (`/a.log`) runs (468 T18): the `fixup` line marked early,
// and `appended` later reds of the same attempt on one `owed` wake (468 T20) - the lane's runner alive while `lock` is held.
fn owed_early(tag: &str, appended: &[&str]) -> (TempDir, PathBuf, PathBuf, String, std::fs::File) {
    let (dir, root, tree, base) = awaiting(tag);
    let wake = serde_json::json!({"event": "owed", "batch": "9001-1", "repair": "r1", "appended": appended}).to_string();
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
        // the attempt's own runner: this process, holding the lane's lock (477 T625)
        &format!("{{\"event\": \"start\", \"pid\": {}}}\n{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"n\": 1, \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{AT}\", \"carried\": [\"aaa\"], \"early\": true, \"attempt\": \"/a.log\"}}\n{wake}\n", std::process::id()),
    );
    let lock = std::fs::File::create(root.join(".git/l7r-lane/lane.lock")).unwrap();
    std::fs::write(
        root.join(".git/l7r-lane/lane.lock"),
        std::process::id().to_string(),
    )
    .unwrap();
    assert!(l7r_base::tool::flock(&lock, "-x"));
    (dir, root, tree, base, lock)
}

// The lane's line `line` appended to the world of `root`.
fn lane_line(root: &Path, line: &str) {
    let file = root.join(".git/l7r-lane/lane.jsonl");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{text}{line}\n")).unwrap();
}

#[test]
fn a_fix_up_owed_while_its_gate_runs_is_handed_in_only_once_that_gate_ends_and_each_red_appended_was_shown(
) {
    // 468 T28 (lane-71's review finding f111): the reds T20 appends to the repair after the builder handed in reached no builder,
    // and the next attempt read them with the fix-up spent - placed ejects, unplaced halves
    let (_dir, root, tree, base, lock) = owed_early("fixup-early-runs", &["rust/y lint"]);
    put(&tree, REACH, "fn reach() {}\n");
    let running = handed(&tree, "origin", &clear);
    refused(&root, &tree, &base, &running, 2, "its gate still runs");
    has(&running.stderr, "rust/x lint, rust/y lint");
    // the gate ends: its `ended` line, but a cover red was appended at its last reading - shown, and nothing handed in
    lane_line(
        &root,
        r#"{"event": "owed", "batch": "9001-1", "repair": "r1", "appended": ["rust/x/src/a.rs cover-run"]}"#,
    );
    lane_line(
        &root,
        &format!(
            r#"{{"event": "fixup", "batch": "9001-1", "n": 1, "repair": "r1", "base": "{base}", "ref": "{AT}", "carried": ["aaa"], "attempt": "/a.log", "ended": true}}"#
        ),
    );
    let late = handed(&tree, "origin", &clear);
    refused(&root, &tree, &base, &late, 2, "rust/x/src/a.rs cover-run");
    assert!(!late.stderr.contains("rust/y lint"), "{}", late.stderr);
    // every red shown: handed in
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
    drop(lock);
}

#[test]
fn a_fix_up_owed_early_is_handed_in_where_no_runner_lives_to_append_to_it() {
    // a runner gone mid-gate appends nothing more: no wait for a gate no line will end, the reds appended still shown first
    let (_dir, root, tree, base, lock) = owed_early("fixup-early-dead", &[]);
    drop(lock);
    put(&tree, REACH, "fn reach() {}\n");
    let said = handed(&tree, "origin", &clear);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
}

// 468 T154: a fix-up ticks no task, so a message claiming one closed is refused with the work left in the tree (lane-125's
// 48c4a2da2d said `closes 472 T36's warning` and T36 stayed open on staging and develop until a tier review asked it); the
// claim dropped, it hands in.
#[test]
fn a_fix_up_whose_message_claims_a_task_closed_is_refused() {
    let (_dir, root, tree, base) = awaiting("fixup-closes");
    put(&tree, REACH, "fn reach() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let at = l7r_base::builder_pool::hand_in_base(Some("origin"));
    for (msg, claim) in [
        (
            "lane-125 fix-up r1: lint; closes 472 T36's warning",
            "closes 472 T36",
        ),
        ("lane fix-up r1\n\nCloses T7.", "Closes T7"),
        ("lane fix-up r1: lint (closes 472 T36)", "closes 472 T36"),
        ("lane fix-up r1\n\nCloses: T7", "Closes T7"),
        ("lane fix-up r1: closes, T7", "closes T7"),
    ] {
        let said = super::run(&args, &tree, (msg, "", ""), &at, &clear);
        let why = format!("a fix-up ticks no task, and its message says `{claim}`");
        refused(&root, &tree, &base, &said, 2, &why);
        has(&said.stderr, "name it in the report's FOR THE SESSION");
    }
    // a word that only starts like it, or `closes` naming no task, is no claim
    let msg = "lane fix-up r1: the closest T36 case; closes the gap in T2x";
    let said = super::run(&args, &tree, (msg, "", ""), &at, &clear);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&root, &["rev-parse", &format!("{AT}^")]), base);
}

// 468 T209: the lane's own head start asked the first pass as a fix-up's hand-in asks it, the tree's own tools; a tree with no spec
// directory for the repair's feature is a reason, never a clear.
#[test]
fn the_lanes_head_start_is_asked_the_fix_up_s_first_pass() {
    let dir = TempDir::new("fixup-lane-pass");
    let tree = dir.path();
    git(tree, &["init", "-q", "-b", "main"]);
    let said = super::super::lane_pass(tree, "HEAD", "9001", "lane: the head start\n\nmore");
    assert_eq!(said.len(), 1);
    has(
        &said[0],
        "no single specs/9001* directory with a tasks.md in",
    );
}
