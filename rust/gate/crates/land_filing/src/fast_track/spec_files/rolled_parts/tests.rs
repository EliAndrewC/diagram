// A box rolled into a part on one side and edited on the other, each way the promotion answers: a path with no parts beside it, an edit
// laid in the part that holds its box (two edits into one part, a part passed over), a part holding the box changed a third way, and a
// merge whose base lacks the tasks.md or whose union refuses.

use l7r_gate_core::ci::fixtures::git;

use super::super::super::super::carry::rolled::Moved;
use super::super::super::tests::{on, tiers};
use super::{carried, clean, joined};

const TASKS: &str = "specs/open/features/451-x/tasks.md";
const ONE: &str = "specs/open/features/451-x/tasks/01-t1-to-t2.md";
const TWO: &str = "specs/open/features/451-x/tasks/02-t83-to-t84.md";

fn open(id: &str) -> String {
    format!("- [ ] {id} filed\n")
}

fn edited(id: &str) -> String {
    format!("- [ ] {id} filed, edited\n")
}

fn moved(id: &str, edit: &str) -> (String, Moved) {
    let m = Moved {
        task: id.to_owned(),
        base: open(id),
        edit: edit.to_owned(),
    };
    (TASKS.to_owned(), m)
}

// Would catch a part beside a tasks.md read for a path that is no tasks.md (a part's own), or an edit laid into a part that lacks
// its box, or a second edit into one part laid over the first's.
#[test]
fn each_edit_is_laid_in_the_part_that_holds_its_box() {
    let (_d, root) = tiers("rolled-parts-carried");
    let start = git(&root, &["rev-parse", "HEAD"]);
    let both = format!("{}{}", open("T83"), open("T84"));
    let of = on(&root, &start, &[(ONE, &open("T1")), (TWO, &both)]);
    // a part's own path has no parts beside it
    assert_eq!(joined(&root, (&of, &of), ONE).unwrap(), ["", ""]);
    let edits = [moved("T83", &edited("T83")), moved("T84", &edited("T84"))];
    let got = carried(&root, &of, &edits).unwrap();
    let want = format!("{}{}", edited("T83"), edited("T84"));
    assert_eq!(got, [("100644".to_owned(), TWO.to_owned(), want)]);
    // a part holding the box changed a third way: the part and why
    let third = on(
        &root,
        &start,
        &[(TWO, &format!("- [ ] T83 a third\n{}", open("T84")))],
    );
    let why = carried(&root, &third, &edits[..1]).unwrap_err();
    let named = why.starts_with(&format!("{TWO} (both sides changed"));
    assert!(named, "{why}");
}

// Would catch a merge whose base lacks the tasks.md read as a refusal, or a union's refusal left without its path.
#[test]
fn a_tasks_md_the_base_lacks_is_passed_over_and_a_union_refused_names_its_path() {
    let (_d, root) = tiers("rolled-parts-clean");
    let start = git(&root, &["rev-parse", "HEAD"]);
    let base = on(
        &root,
        &start,
        &[(TASKS, &format!("# Tasks\n\nhead\n\n{}", open("T83")))],
    );
    // ours rolled T83 into a part, theirs edited it; both reworded the head line, which no list rule merges
    let ours = on(
        &root,
        &base,
        &[(TASKS, "# Tasks\n\nours\n\n"), (TWO, &open("T83"))],
    );
    let theirs = on(
        &root,
        &base,
        &[(TASKS, &format!("# Tasks\n\ntheirs\n\n{}", edited("T83")))],
    );
    let why = clean(&root, &base, [&ours, &theirs], &base).unwrap_err();
    assert!(why.starts_with(&format!("{TASKS} (")), "{why}");
    // asked against a base with no tasks.md (git's empty tree), nothing is merged
    let empty = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let kept = clean(&root, empty, [&ours, &theirs], &base).unwrap();
    assert_eq!(kept, base);
}
