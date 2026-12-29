// A commit whose ref git would not write is never said to be kept there. No other ref names it where it was made in the tree alone, so
// it is undone and the tree stays held; a hand-in's, which `staging` holds by then, is said.

use serde_json::Value;

use super::bare::{world, World, SHA};
use super::{OLD, T01, T02};

const WHY: &str = "cannot lock ref: File exists.";

// `w`'s git refuses to write `name`.
fn refuses(w: &World, name: &str) {
    let refused = (name.to_owned(), format!("{WHY}\n"));
    w.says.borrow_mut().unkept.push(refused);
}

// The words of a commit in `w`'s tree undone since `name` would not take it.
fn undone(w: &World, name: &str) -> String {
    format!("builder-done: the commit in {} was made but could not be kept at its ref ({name}: {WHY}) - undone: nothing committed, nothing left staged, the tree still held; run this again\n", w.b1.display())
}

// Freed with its `done` line written, the tree's next handout would leave the commit to git's prune.
#[test]
fn a_commit_its_ref_would_not_take_is_undone_and_the_tree_stays_held() {
    let w = world("done-unkept", "T01");
    w.change("??", "scripts/n.py", "n = 1\n");
    refuses(&w, T01);
    let said = w.done("T01", "m");
    let want = (1, "", undone(&w, T01));
    assert_eq!((said.code, said.stdout.as_str(), said.stderr), want);
    let after = [
        format!("update-ref {T01} {SHA}"),
        "reset -q --soft HEAD~1".to_owned(),
        "reset -q".to_owned(),
    ];
    assert_eq!(w.acts()[2..], after);
    assert_eq!(w.last("done"), Value::Null);
}

// The task branch was written before the `ALSO=` task's ref was refused. Left at the undone commit, it would refuse the next run as
// another commit's, so it is deleted, or put back at the commit of an earlier half that waits there.
#[test]
fn the_ref_written_before_a_refused_one_is_put_back() {
    let msg = "9001 T01: the fix\n\nBuilt here: T02 - its flag";
    let run = |tag: &str, waits: bool| {
        let w = world(tag, "T01");
        w.change("??", "scripts/n.py", "n = 1\n");
        if waits {
            w.waits(T01, OLD, "9001 T01: the build half");
            w.started(OLD);
            w.log("take", "9001 T01", &serde_json::json!({"built_on": [OLD]}));
        }
        refuses(&w, T02);
        let said = w.done("T01", msg);
        assert_eq!((said.code, said.stderr), (1, undone(&w, T02)));
        w.acts()[4].clone()
    };
    assert_eq!(
        run("done-unkept-also", false),
        format!("delete {T01} {SHA}")
    );
    let back = format!("update-ref {T01} {OLD} {SHA}");
    assert_eq!(run("done-unkept-half", true), back);
}

// `staging` was moved onto the commit before the keep: undone, the hand-in would stand there with no `done` line to land it by.
#[test]
fn a_hand_in_whose_ref_was_refused_stands_and_says_so() {
    let w = world("done-unkept-staged", "T01");
    refuses(&w, T01);
    let f = w.found("T01", "the subject").ok().unwrap();
    let said = f.kept(SHA, Some("staged"));
    let first = format!("builder-done: NOT kept at {T01}, staging alone holds it: {WHY} - to keep it there too: git -C {} update-ref {T01} {SHA}\nbuilder-done: ", w.coord.display());
    assert_eq!(said.code, 0);
    assert!(said.stdout.starts_with(&first), "{}", said.stdout);
    let none = "(\"the subject\"), kept at no ref of its own\n";
    assert!(said.stdout.contains(none), "{}", said.stdout);
    assert_eq!(w.last("done")["commit"], SHA);
    assert!(w.acts().contains(&"release 9001 T01".to_owned()));
}

// A superseded batch's fix-up stands on no branch at all.
#[test]
fn a_fix_up_kept_for_a_carry_is_undone_where_its_ref_was_refused() {
    let w = world("done-unkept-carry", "T01");
    let done = "refs/karo/done/9001-T01";
    refuses(&w, done);
    let f = w.found("T01", "9001 T01: kept").ok().unwrap();
    let refused = f.kept_for_carry(SHA).err().unwrap();
    assert_eq!((refused.code, refused.stderr), (1, undone(&w, done)));
    assert_eq!(w.last("done"), Value::Null);
}
