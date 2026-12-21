// The carry onto `staging`'s decider (491 T17, plan D1) on outcomes as given: where it cannot be made - no `staging`, a merge or a
// commit git refuses, a conflict left to a hand, a red compile, a swap lost on every try - and the road of a clean one and a
// conflicted one to the swap. Its calls against a repository are [`super::e2e`]'s.

use l7r_gate_land_base::branches::Swap;

use super::super::onto::{merged, next, Call, Carry, Outcome, Step};
use super::super::{STAGING, TRIES};

// A carry of delta `d` with `hunks`, its message `m\n`.
fn carry(hunks: bool) -> Carry<'static> {
    Carry {
        delta: "d",
        hunks,
        message: "m\n".to_owned(),
    }
}

// The outcomes of one try to the commit, merge-tree giving `rc` and `out`: tip `t`, the delta narrowed to `n` with nothing left out.
fn to_merge(rc: i32, out: &str) -> Vec<Outcome> {
    vec![
        Outcome::Tip(Ok(Some("t".to_owned()))),
        Outcome::Narrowed("n".to_owned(), Vec::new()),
        Outcome::Merged(Some(rc), out.to_owned()),
    ]
}

// The commit of tree `tree` on tip `t` with message `m\n`.
fn commit(tree: &str) -> Step {
    Step::Do(Call::Commit {
        tree: tree.to_owned(),
        tip: "t".to_owned(),
        message: "m\n".to_owned(),
    })
}

// A clean merge is committed on the tip and swapped; the swap moved ends at the new tip.
#[test]
fn a_clean_carry_is_committed_on_the_tip_and_swapped() {
    let c = carry(false);
    assert_eq!(next(&c, &[]), Step::Do(Call::Tip));
    let mut done = to_merge(0, "tree\n");
    assert_eq!(next(&c, &done), commit("tree"));
    done.push(Outcome::Committed(Some(0), "new\n".to_owned()));
    let swap = Call::Swap {
        new: "new".to_owned(),
        tip: "t".to_owned(),
    };
    assert_eq!(next(&c, &done), Step::Do(swap));
    done.push(Outcome::Swapped(Ok(Swap::Moved)));
    assert_eq!(next(&c, &done), Step::End(Ok("new".to_owned())));
}

// 464 T69 (4): another hand-in moving `staging` under each swap - the carry made again on the tip that stands, given up past [`TRIES`].
#[test]
fn a_swap_lost_on_every_try_gives_up_naming_the_tries() {
    let c = carry(false);
    let mut done = Vec::new();
    for n in 1..=TRIES {
        done.extend(to_merge(0, "tree\n"));
        done.push(Outcome::Committed(Some(0), "new".to_owned()));
        done.push(Outcome::Swapped(Ok(Swap::Lost("other".to_owned()))));
        let swaps = done
            .iter()
            .filter(|o| matches!(o, Outcome::Swapped(_)))
            .count();
        assert_eq!(swaps, n);
        if n < TRIES {
            assert_eq!(next(&c, &done), Step::Do(Call::Tip));
        }
    }
    let gave_up = format!("{STAGING} moved under each of {TRIES} swaps");
    assert_eq!(next(&c, &done), Step::End(Err(gave_up)));
}

// No `staging`, a tip git cannot read, a commit git refuses (an empty committer name) and a swap git fails are each said.
#[test]
fn no_staging_and_a_commit_git_refuses_are_said() {
    let c = carry(false);
    let none = [Outcome::Tip(Ok(None))];
    assert_eq!(
        next(&c, &none),
        Step::End(Err(format!("{STAGING} does not exist")))
    );
    let unread = [Outcome::Tip(Err("git failed".to_owned()))];
    assert_eq!(next(&c, &unread), Step::End(Err("git failed".to_owned())));
    let refused = "git commit-tree failed".to_owned();
    for (rc, out) in [(Some(128), ""), (Some(0), "\n"), (None, "new")] {
        let mut done = to_merge(0, "tree\n");
        done.push(Outcome::Committed(rc, out.to_owned()));
        assert_eq!(next(&c, &done), Step::End(Err(refused.clone())));
    }
    let mut done = to_merge(0, "tree\n");
    done.push(Outcome::Committed(Some(0), "new".to_owned()));
    done.push(Outcome::Swapped(Err("swap failed".to_owned())));
    assert_eq!(next(&c, &done), Step::End(Err("swap failed".to_owned())));
}

// Git's own failure in the merge (a fix-up with no parent: its merge base unread) is no conflict: said as merge-tree's failure.
#[test]
fn a_merge_tree_git_refuses_is_said() {
    let c = carry(false);
    let failed = "git merge-tree failed (Some(128))".to_owned();
    assert_eq!(next(&c, &to_merge(128, "")), Step::End(Err(failed)));
}

// A conflict (code 1) is resolved by its rules on merge-tree's stops: a path left to a hand stops naming it; a tree taken hunk by hunk
// is compiled first, a red compile stopping with its why and never committed; one resolved without a hunk taken is committed at once.
#[test]
fn a_conflict_is_resolved_and_one_taken_hunk_by_hunk_compiled_first() {
    let c = carry(true);
    let out = "tree\n100644 b1 1\tm.txt\n100644 b2 2\tm.txt\n\nCONFLICT (content): Merge conflict in m.txt\n";
    let mut done = to_merge(1, out);
    let stops = vec![
        (
            "100644".to_owned(),
            "b1".to_owned(),
            "1".to_owned(),
            "m.txt".to_owned(),
        ),
        (
            "100644".to_owned(),
            "b2".to_owned(),
            "2".to_owned(),
            "m.txt".to_owned(),
        ),
    ];
    let resolve = Call::Resolve {
        tree: "tree".to_owned(),
        stops,
    };
    assert_eq!(next(&c, &done), Step::Do(resolve));
    let mut left = done.clone();
    left.push(Outcome::Resolved(Err("m.txt".to_owned())));
    let stops = "its carry onto staging stops in conflict on m.txt".to_owned();
    assert_eq!(next(&c, &left), Step::End(Err(stops)));
    let mut whole = done.clone();
    whole.push(Outcome::Resolved(Ok(("union".to_owned(), false))));
    assert_eq!(next(&c, &whole), commit("union"));
    done.push(Outcome::Resolved(Ok(("taken".to_owned(), true))));
    let build = Call::Build {
        tree: "taken".to_owned(),
        delta: "n".to_owned(),
    };
    assert_eq!(next(&c, &done), Step::Do(build));
    let mut red = done.clone();
    red.push(Outcome::Built(Err("does not compile".to_owned())));
    assert_eq!(
        next(&c, &red),
        Step::End(Err("does not compile".to_owned()))
    );
    done.push(Outcome::Built(Ok(())));
    assert_eq!(next(&c, &done), commit("taken"));
}

// Merge-tree's stdout as git 2.53.0 wrote it for a conflict (2026-12-20): its tree, and each conflicted file's mode, blob, stage
// and path, up to the blank line before its messages.
#[test]
fn merge_tree_s_tree_and_conflicted_files_are_read() {
    let out = "9ff50c54b3\n100644 01058d844a 1\tgone.txt\n100644 c4f81769ef 3\tgone.txt\nbroken\n\nCONFLICT (modify/delete): gone.txt deleted\n";
    let (tree, stops) = merged(out);
    assert_eq!(tree, "9ff50c54b3");
    let named: Vec<(&str, &str)> = stops.iter().map(|s| (s.2.as_str(), s.3.as_str())).collect();
    assert_eq!(named, [("1", "gone.txt"), ("3", "gone.txt")]);
    assert_eq!(stops[0].0, "100644");
    assert_eq!(stops[1].1, "c4f81769ef");
    assert_eq!(merged(""), (String::new(), Vec::new()));
}

// The carry's message names the batch, the fix-up with its carried mark and its subject, and how the batch ended.
#[test]
fn the_carry_s_message_names_the_fix_up_and_how_its_batch_ended() {
    let fix = super::super::Ended {
        commit: "c0ffee0123456".to_owned(),
        repair: "r34".to_owned(),
        dropped: false,
    };
    let said = super::super::onto::heading(&fix, "lane-13", "by the ruling", "the fix\n");
    let mark = l7r_gate_task_base::carried::mark(&fix.commit);
    assert!(
        said.starts_with(&format!(
            "lane-end: batch lane-13's fix-up r34 {mark} - the fix\n\n"
        )),
        "{said}"
    );
    assert!(said.contains("The batch ended by the ruling;"), "{said}");
}
