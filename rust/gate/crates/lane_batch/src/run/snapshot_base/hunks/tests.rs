// The fix-up taken hunk by hunk, decided on each call's outcome as given, and the readings of git's output as git wrote it. The
// carry of a stopped pick with its compile check is tested end to end in
// `rust/gate/crates/lane_snapshot/src/run/snapshot/red/tests/e2e.rs`.

use super::*;

// Walks the decider, with `answer` giving each call's outcome: the calls made, and whether the fix-up was carried.
fn walk(answer: impl Fn(&Do) -> Outcome) -> (Vec<Do>, bool) {
    walk_leaving(false, answer)
}

// [`walk`], with paths left out where `leaving`.
fn walk_leaving(leaving: bool, answer: impl Fn(&Do) -> Outcome) -> (Vec<Do>, bool) {
    let (mut outs, mut calls) = (Vec::new(), Vec::new());
    loop {
        match next(leaving, &outs) {
            Action::Do(d) => {
                outs.push(answer(&d));
                calls.push(d);
            }
            Action::End(end) => return (calls, end),
        }
    }
}

// A pick stopped on `stops`, each call but those `red` names ending clean.
fn stopped<'a>(stops: &'a [&str], red: &'a [Do]) -> impl Fn(&Do) -> Outcome + 'a {
    move |d| match d {
        Do::Pick => Outcome::Done(false),
        Do::Stops => Outcome::Stops(stops.iter().map(|s| (*s).to_owned()).collect()),
        d => Outcome::Done(!red.contains(d)),
    }
}

fn ours(p: &str) -> Do {
    Do::Ours(p.to_owned())
}

// A pick that goes through stands, and nothing else is asked.
#[test]
fn a_whole_pick_stands() {
    let (calls, end) = walk(|_| Outcome::Done(true));
    assert_eq!((calls, end), (vec![Do::Pick], true));
}

// A stopped pick takes each stopped path, compiles and commits.
#[test]
fn a_stopped_pick_is_taken_path_by_path_compiled_and_committed() {
    let (calls, end) = walk(stopped(&["a.rs", "b.md"], &[]));
    let all = [
        Do::Pick,
        Do::Stops,
        ours("a.rs"),
        ours("b.md"),
        Do::Compiles,
        Do::Commit,
    ];
    assert_eq!((calls, end), (all.to_vec(), true));
}

// Anything short of a commit puts the tree back: a pick that failed with no conflict, a path that cannot be taken (the rest are
// never asked), a red compile, and a commit refused, as by a hook.
#[test]
fn a_carry_short_of_its_commit_puts_the_tree_back() {
    let back = |stops: &[&str], red: &[Do]| {
        let (calls, end) = walk(stopped(stops, red));
        assert!(!end);
        assert_eq!(calls.last(), Some(&Do::Undo));
        calls
    };
    assert_eq!(back(&[], &[]), [Do::Pick, Do::Stops, Do::Undo]);
    let calls = back(&["a.rs", "b.md"], &[ours("a.rs")]);
    assert_eq!(calls, [Do::Pick, Do::Stops, ours("a.rs"), Do::Undo]);
    let calls = back(&["a.rs"], &[Do::Compiles]);
    assert_eq!(
        calls,
        [Do::Pick, Do::Stops, ours("a.rs"), Do::Compiles, Do::Undo]
    );
    let calls = back(&["a.rs"], &[Do::Commit]);
    assert_eq!(calls[4..], [Do::Commit, Do::Undo]);
    // a stray answer where the stops were asked reads as none
    let (calls, end) = walk(|d| match d {
        Do::Undo => Outcome::Done(true),
        _ => Outcome::Done(false),
    });
    assert_eq!((calls, end), (vec![Do::Pick, Do::Stops, Do::Undo], false));
}

// A carry that leaves paths out puts them back even where its pick went through, then compiles and commits; a stopped one puts
// them back after its stopped paths; where they cannot be put back, the whole tree is put back at HEAD. This catches a fix-up
// whose clean pick laid a file into a directory that only a held change made.
#[test]
fn a_carry_leaving_paths_out_puts_them_back_compiles_and_commits() {
    let (calls, end) = walk_leaving(true, |_| Outcome::Done(true));
    let all = [Do::Pick, Do::Leave, Do::Compiles, Do::Commit];
    assert_eq!((calls, end), (all.to_vec(), true));
    let (calls, end) = walk_leaving(true, stopped(&["a.rs"], &[]));
    let all = [
        Do::Pick,
        Do::Stops,
        ours("a.rs"),
        Do::Leave,
        Do::Compiles,
        Do::Commit,
    ];
    assert_eq!((calls, end), (all.to_vec(), true));
    let (calls, end) = walk_leaving(true, |d| Outcome::Done(*d != Do::Leave));
    let all = [Do::Pick, Do::Leave, Do::Undo];
    assert_eq!((calls, end), (all.to_vec(), false));
}

// `git ls-files -u`'s lines for one path, as git 2.53.0 writes them: each stage's blob, and none for an absent stage. A path that
// HEAD deleted and the fix-up changed has no stage 2.
#[test]
fn a_path_s_stages_are_read_from_ls_files() {
    let listed = "100644 78981922613b2afb6025042ff6bd878ac1994e85 1\tf.txt\n100644 a60909074553d0ecd39d88b379884d5139f7a28e 3\tf.txt\n";
    let [base, mine, theirs] = stages(listed);
    assert_eq!(
        base.as_deref(),
        Some("78981922613b2afb6025042ff6bd878ac1994e85")
    );
    assert_eq!(mine, None);
    assert_eq!(
        theirs.as_deref(),
        Some("a60909074553d0ecd39d88b379884d5139f7a28e")
    );
    assert_eq!(stages(""), [None, None, None]);
    // HEAD lacking the path: it stays absent, no blob read
    let nowhere = Path::new("/nonexistent");
    assert!(matches!(
        take(nowhere, base.as_deref(), None, theirs.as_deref()),
        Some(Taken::Absent)
    ));
}

// The carry over a real repository: a file both sides added is HEAD's whole, a path left out is as the tree's tip has it, and the
// rest is the fix-up's.
#[test]
fn a_carry_takes_head_s_side_of_a_conflict_and_leaves_a_path_as_it_was() {
    let told = karo_gate_task_tree::told::dir("lane-hunks-carry");
    let d = &told.join("tree");
    std::fs::create_dir_all(d).unwrap();
    let run = |args: &[&str]| {
        let (code, out, err) = git(d, args);
        assert_eq!(code, Some(0), "{args:?}: {err}");
        out.trim().to_owned()
    };
    let commit = |files: &[(&str, &str)]| {
        for (p, text) in files {
            std::fs::write(d.join(p), text).unwrap();
        }
        run(&["add", "-A"]);
        run(&["commit", "-qm", "c"]);
        run(&["rev-parse", "HEAD"])
    };
    run(&["init", "-q"]);
    run(&["config", "user.name", "t"]);
    run(&["config", "user.email", "t@example.invalid"]);
    let base = commit(&[("left.txt", "base\n"), ("own.txt", "base\n")]);
    let fix = commit(&[
        ("left.txt", "fix\n"),
        ("own.txt", "fix\n"),
        ("both.txt", "fix\n"),
    ]);
    run(&["checkout", "-q", "--detach", &base]);
    commit(&[("both.txt", "head\n")]);
    assert!(carry_leaving(d, &fix, &["left.txt".to_owned()]));
    let read = |p: &str| std::fs::read_to_string(d.join(p)).unwrap();
    assert_eq!(read("both.txt"), "head\n");
    assert_eq!(read("left.txt"), "base\n");
    assert_eq!(read("own.txt"), "fix\n");
    assert_eq!(run(&["status", "--porcelain"]), "");
}
