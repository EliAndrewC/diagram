// A hold-out's reading of a commit as another's pick ([`super::same`]) on its own: a hold-out reads the batch's fix-up and its
// reverts by it. Its reading of a repository is `e2e`'s (491 T20). Its readings of the chain - where its picks start, a merge that
// brings a held change, a revert of the batch's - on git's answers as given (491 T18), and the hold kept on a candidate formed again.

use serde_json::json;

use super::{
    brought_held, first_pick, held_all, hold_again, reverted_by_as, same_by, Link, HELD_OUT,
};
use crate::run::bare::{bare, sha, ID};

mod e2e;

// 491 T16: one commit, a pick of it (its author, author time and subject kept on another parent) and another commit, as git's
// `show -s --format=%an%x00%ae%x00%at%x00%s` reads them; a sha's own reading is never asked of itself.
#[test]
fn a_pick_is_its_commit_and_another_commit_is_not() {
    // `one` and its pick `copy` read alike, `two` apart
    let of = |c: &str| {
        let (at, subject) = if c == "two" { (1, "two") } else { (0, "one") };
        format!("t\0t@t\0{}\0{subject}", 1_765_000_000 + at)
    };
    assert!(same_by("one", "one", &|_| unreachable!()));
    assert!(same_by("copy", "one", &of));
    assert!(!same_by("two", "one", &of));
}

// 497 T62: lane-621 landed nothing, yet its line said it landed past its held changes.
#[test]
fn the_held_changes_line_says_whether_the_batch_landed() {
    let of = |landed| super::said(("lane-1", landed), &[], &["a row".to_owned()], "", "at");
    assert!(of(true).contains("batch lane-1 landed with "));
    assert!(of(false).contains("batch lane-1 ended, nothing landed, with "));
}

// 497 T62: the picks start at the first held commit, on the commit before it brought onto main; where nothing comes before it, nothing
// is held, or what comes before does not merge clean with main, at the chain's first, on main.
#[test]
fn the_picks_start_at_the_first_held_commit_where_what_comes_before_it_merges_with_main() {
    let link = |c: &str, held: bool| Link {
        sha: sha(c),
        from: sha(c),
        held,
        bare: false,
    };
    let chain = [
        link("a", false),
        link("b", false),
        link("h", true),
        link("z", false),
    ];
    assert_eq!(first_pick(&chain, &|c| c == sha("b")), 2);
    assert_eq!(first_pick(&chain, &|_| false), 0);
    assert_eq!(first_pick(&chain[2..], &|_| unreachable!()), 0);
    assert_eq!(first_pick(&[link("a", false)], &|_| unreachable!()), 0);
}

// 497 T62: a merge brings a held change where `rev-list <c>^1..<c>^2` lists it; a commit with one parent (git's refusal) brings none.
#[test]
fn a_merge_brings_a_held_change_where_its_second_parent_lists_it() {
    let held = [sha("h")];
    let listed = format!("{}\n{}\n", sha("x"), sha("h"));
    assert!(brought_held((Some(0), &listed), &held));
    assert!(!brought_held((Some(0), &sha("x")), &held));
    assert!(!brought_held((Some(128), ""), &held));
}

// A HOLD-OUT TAKES THE BATCH'S OWN REVERT AGAIN (468 T176; the real-git test before 491 T18): a stopped commit is the batch's revert of
// the change its `revert` line names, by its `commits` or else its `to`, read as one commit or a pick of it; another batch's line, or
// one of another ref, is none.
#[test]
fn a_stopped_commit_is_the_batch_s_revert_of_the_change_its_line_names() {
    let line = |id: &str, branch: &str, fields: serde_json::Value| {
        let mut v = fields;
        v["event"] = json!("revert");
        v["batch"] = json!(id);
        v["branch"] = json!(branch);
        v
    };
    let ours = super::ref_of(ID);
    let lines = [
        line(
            "lane-9",
            &super::ref_of("lane-9"),
            json!({"reverted": "e9", "to": "r"}),
        ),
        line(ID, "staging", json!({"reverted": "e0", "to": "r"})),
        line(ID, &ours, json!({"reverted": "e1", "to": "r1"})),
        line(ID, &ours, json!({"reverted": "e2", "commits": ["x", "r2"]})),
    ];
    let one = |a: &str, b: &str| a.trim_end_matches('\'') == b;
    assert_eq!(
        reverted_by_as(&lines, ID, "r1'", &one).as_deref(),
        Some("e1")
    );
    assert_eq!(
        reverted_by_as(&lines, ID, "r2", &one).as_deref(),
        Some("e2")
    );
    assert_eq!(reverted_by_as(&lines, ID, "r", &one), None);
}

// 468 T176, review f245: a candidate formed again holds out again what the batch's hold-outs took off it, a copy read as its change;
// a batch that held nothing out does nothing, with no repository asked.
#[test]
fn a_candidate_formed_again_holds_out_again_what_the_batch_held() {
    let b = bare("lane-out-again");
    let l = b.lane();
    assert_eq!(hold_again(&l, ID, &b.tree, None), Ok(false));
    let picked = json!([[sha("c"), sha("k")]]);
    b.append(
        HELD_OUT,
        &json!({"batch": ID, "held": [sha("e")], "built_on": [sha("k")], "picked": picked}),
    );
    b.append(HELD_OUT, &json!({"batch": "lane-2", "held": [sha("x")]}));
    assert_eq!(held_all(&b.lines(), ID), [sha("e"), sha("c")]);
}

// 491 T21 (D5's branch figure): a change two hold-outs took off the candidate is named once, where it was first held.
#[test]
fn a_change_two_hold_outs_took_is_named_once() {
    let lines = [
        json!({"event": HELD_OUT, "batch": ID, "held": [sha("e")]}),
        json!({"event": HELD_OUT, "batch": ID, "held": [sha("e")], "built_on": [sha("f")]}),
    ];
    assert_eq!(held_all(&lines, ID), [sha("e"), sha("f")]);
}
