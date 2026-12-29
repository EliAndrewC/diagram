// The bisection's reading of a chain, and its actor on a bare directory, where the line written is the case: the tree's put-back, a
// refusal's answer and what a filed repair asks are handed in, so none starts git.

use serde_json::json;

use super::*;
use crate::run::bare::{bare, hand_ins, sha, Bare, ID};
use crate::run::bare::{changes, gap, redden, reds, strings};
use crate::run::snapshot::red::tests::ALONE;

fn snap(b: &Bare) -> Snap<'_> {
    Snap {
        id: ID,
        d: "0123456789abcdef",
        tree: &b.tree,
    }
}

// A red in `a.txt`'s coverage alone.
fn a_red() -> Redden {
    redden(&reds(&[], &gap("a.txt")), &changes(&["a.txt"]))
}

// One call made on `b` for the red `r` over the changes `a` and `b`, nothing landed yet.
fn call(b: &Bare, red: &Redden, ask: Do) -> Result<Outcome, String> {
    let (l, s, all) = (b.lane(), snap(b), hand_ins("ab"));
    let todo: Vec<&HandIn> = all.iter().collect();
    let on = On {
        s: &s,
        todo: &todo,
        r: red,
        fix: None,
        clean: |_| {},
        asks: &ALONE,
    };
    let mut at = Moving {
        runs: &mut 1,
        main: sha("e"),
    };
    act(&l, &on, &Desc::default(), &mut at, ask)
}

// A hold-out's copy is the change it was picked from; a filing is no change, a merge is marked, and an ejection with its revert
// behind it on the chain is a span, read through the copies too.
#[test]
fn a_chain_is_read_by_its_changes_merges_and_spans() {
    let chain = [sha("1"), sha("b"), sha("f"), sha("2"), sha("3")];
    let lane = [
        json!({"event": out::HELD_OUT, "batch": ID, "picked": [[sha("a"), sha("1")]]}),
        json!({"event": "revert", "reverted": sha("a"), "to": sha("2")}),
        // a revert before its change, one off the chain, and one with no commit: no span
        json!({"event": "revert", "reverted": sha("3"), "to": sha("b")}),
        json!({"event": "revert", "reverted": sha("a"), "to": sha("9")}),
        json!({"event": "revert", "reverted": null}),
    ];
    let all = hand_ins("ab");
    let todo: Vec<&HandIn> = all.iter().collect();
    let links = chains::Links {
        lane: &lane,
        entries: &[],
        todo: &todo,
        mends: &|_, _| Vec::new(),
    };
    let d = desc((&chain, &[sha("3")]), ID, strings(&["x lint"]), &links);
    let of: Vec<Option<String>> = d.chain.iter().map(|p| p.change.clone()).collect();
    assert_eq!(of, [Some(sha("a")), Some(sha("b")), None, None, None]);
    let merges: Vec<bool> = d.chain.iter().map(|p| p.merge).collect();
    assert_eq!(merges, [false, false, false, false, true]);
    assert_eq!(d.spans, [(0, sha("1"), 3, sha("2"))]);
    assert_eq!(d.fixed, ["x lint"]);
    // no change answers a repair: no chain
    assert!(d.chains.is_empty());
    // a change answering a repair that ejected nothing, and that nothing mends, is a chain of one place: none
    let mut lone = hand_ins("ab");
    lone[0].repair_of = Some("r9".to_owned());
    let todo: Vec<&HandIn> = lone.iter().collect();
    let links = chains::Links {
        todo: &todo,
        ..links
    };
    let d = desc((&chain, &[sha("3")]), ID, strings(&["x lint"]), &links);
    assert!(d.chains.is_empty());
}

// A red placed on several changes names those for the search; a red with a unit that names no change names nobody.
#[test]
fn a_red_placed_on_several_changes_names_them_for_the_search() {
    let all = hand_ins("abc");
    let todo: Vec<&HandIn> = all.iter().collect();
    let on = Verdict::Candidates(vec![0, 2]);
    assert_eq!(named(&todo, &on), [sha("a"), sha("c")]);
    assert!(named(&todo, &Verdict::Unplaced).is_empty());
}

// A candidate whose chain git cannot list is read as a chain of no commit, and is bisected to an error with no call made.
#[test]
fn a_candidate_git_cannot_list_is_bisected_to_an_error() {
    let links = chains::Links {
        lane: &[],
        entries: &[],
        todo: &[],
        mends: &|_, _| Vec::new(),
    };
    let d = desc((&[], &[]), ID, Vec::new(), &links);
    let end: Result<Out, String> = drive(&d, step::next, |_| unreachable!()).unwrap();
    assert!(end.is_err(), "{end:?}");
}

// A red the base brings is one `integrate` entry keyed by main's tip, its line saying no change is blamed; a red merge's is keyed
// by the merge.
#[test]
fn a_red_base_and_a_red_merge_each_file_main_s_one_repair() {
    for (ask, key, words) in [
        (
            Do::Base,
            "e",
            "alone is red in it: the red is the base's, no change of the batch blamed or ejected",
        ),
        (Do::Merge(sha("c")), "c", "the merge that took main"),
    ] {
        let b = bare("lane-bisect-main");
        let line = format!("{:?}", call(&b, &a_red(), ask).unwrap());
        assert!(line.starts_with("Said("), "{line}");
        assert!(line.contains(words) && line.contains("r1"), "{line}");
        let entries = b.entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["batch"], json!(format!("main-{}", sha(key))));
        assert_eq!(entries[0]["why"], "main");
        assert_eq!(entries[0]["units"], json!(["a.txt cover-run"]));
    }
}

// The actor's other ends: a first red commit the tier cannot eject is said, filing nothing; a change not of the batch is an error; a red
// no re-check can answer goes on.
#[test]
fn a_commit_the_tier_cannot_eject_is_said_and_a_change_not_of_the_batch_is_an_error() {
    let b = bare("lane-bisect-cannot");
    let line = format!("{:?}", call(&b, &a_red(), Do::Cannot(sha("f"))).unwrap());
    assert!(line.starts_with("Said("), "{line}");
    let words = format!("ends on {}, which it cannot eject", short(&sha("f")));
    assert!(line.contains(&words), "{line}");
    let err = call(&b, &a_red(), Do::Eject(sha("9"))).unwrap_err();
    assert!(err.contains("to eject"), "{err}");
    let unread = redden(&[], &changes(&["a.txt"]));
    let again = call(&b, &unread, Do::Recheck);
    assert_eq!(again, Ok(Outcome::Recheck(None)));
    assert!(b.entries().is_empty() && b.lines().is_empty());
}

// A gate refused before it judged anything, by the lock or by the disk floor, is answered by its wait, whose error is the runner's stop;
// else it may run again. A gate that judged is read green or red, nothing waited.
#[test]
fn a_gate_refused_before_it_judged_is_answered_by_its_wait() {
    let none = |_: &Stop| -> Result<(), String> { unreachable!() };
    assert_eq!(judged_as(&Judged::Green(false), none), Ok(Some(false)));
    assert_eq!(judged_as(&Judged::Green(true), none), Ok(Some(true)));
    let mut waited = Vec::new();
    let lock = judged_as(&Judged::Lock("held by b2"), |s| {
        waited.push(format!("{s:?}"));
        Ok(())
    });
    assert_eq!(lock, Ok(None));
    let floor = judged_as(&Judged::Floor("REFUSED: floor"), |s| {
        waited.push(format!("{s:?}"));
        Err("the runner stopped".to_owned())
    });
    assert_eq!(floor, Err("the runner stopped".to_owned()));
    let drive = judged_as(&Judged::Drive("gone"), |s| {
        waited.push(format!("{s:?}"));
        Ok(())
    });
    assert_eq!(drive, Ok(None));
    assert_eq!(
        waited,
        [
            r#"Lock("held by b2")"#,
            r#"Floor("REFUSED: floor")"#,
            r#"Drive("gone")"#
        ]
    );
}

// The fix-up rides a prefix that lacks it, once; none rides where the prefix has it, or where the batch has none. Its ride in a
// repository is `red::tests::e2e`'s hunk test.
#[test]
fn a_fix_up_rides_a_prefix_that_lacks_it_alone() {
    let fix = sha("f");
    assert_eq!(riding(Some(&fix), &|c| c == fix), None);
    assert_eq!(riding(Some(&fix), &|_| false), Some(fix.as_str()));
    assert_eq!(riding(None, &|_| unreachable!()), None);
}

// A part landed red in another test than the batch's is no red prefix and lands nothing; one red in the batch's own test, or read
// against a batch red in more than tests, is red.
#[test]
fn a_part_red_in_another_test_than_the_batch_s_is_read_green_and_unlanded() {
    let b = bare("lane-bisect-another");
    let failing = |test: &str| format!("thread '{test}' panicked at gate/x/src/{test}.rs:1:1:\n");
    let at = |file: &str, text: &str| {
        let path = b.tree.join(file);
        std::fs::create_dir_all(&b.tree).unwrap();
        std::fs::write(&path, text).unwrap();
        let mut r = a_red();
        r.attempt = path.to_string_lossy().into_owned();
        r.units = Vec::new();
        r
    };
    let red = Prefix::Red(Vec::new());
    let read = |whole: &str, part: &str| {
        let (whole, part) = (at("whole.log", whole), at("part.log", part));
        sought(&whole, red.clone(), &Attempt::Red(part))
    };
    assert_eq!(read(&failing("ours"), &failing("cured")), Prefix::Green);
    assert_eq!(read(&failing("ours"), &failing("ours")), red);
    let suite = "HOOK TESTS FAILED: a-hooks.sh\n  FAIL  case 1\n";
    assert_eq!(read(suite, &failing("cured")), red);
    assert_eq!(
        sought(&a_red(), Prefix::Landed, &Attempt::Pushed),
        Prefix::Landed
    );
}
