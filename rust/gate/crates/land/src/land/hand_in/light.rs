// A LIGHT BUILDER'S HAND-IN TAKES DOCUMENTS AND COMMENTS ALONE (497 T09; the GM 2026-12-19, "builders set aside that cannot
// compile"): its tree compiled nothing, so a change of code there was checked by nobody. Asked of every hand-in from a tree named
// `light<N>`, a repair's and a close-out's too, by the rule `make builder-checks` has for a comment-only delta
// (`l7r_gate_core::comment_form::only`). Anything else is refused and TURNED BACK: the work kept at a ref, the tree freed, the task
// a Rust builder's from then on, whose tree starts with that work (the task crate's `builder_tree/back.rs`).
//
// A PROCESS-DECISION CONVERSION IS NEVER TURNED BACK: a fault in code it exposes is a task of its own (its procedure's opening check
// splits such work), so its refusal says to take the code out, file it and hand in the conversion, the tree still held.
//
// While a path stands unmerged - a hand-in stopped on a conflict - nothing is judged: the resume answers that first, and its next run
// is judged against the base the work then stands on.

use l7r_base::builder_pool;
use l7r_gate_core::comment_form::only::more_than;
use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::Found;
use l7r_queue::builder_queue::light::Lights;

use super::super::unfinished::{git, git_dir, lines};
use super::{must, said, scratch_ref, FILES};

// The refusal of `f`'s hand-in from a light tree, its work turned back or (a conversion's) left held; none where its tree is a Rust
// builder's, it changes documents and comments alone, or (`bring`) nothing is handed in.
pub(super) fn judged(f: &Found, bring: bool) -> Result<Option<Reply>, String> {
    let tree = f.tree();
    if bring
        || !builder_pool::is_light(tree)
        || !must(tree, &["ls-files", "--unmerged"])?.is_empty()
    {
        return Ok(None);
    }
    let scratch = scratch_ref(f.feature(), &f.tasks()[0]);
    let stopped = git(tree, &["rev-parse", "-q", "--verify", &scratch])?.0 == 0;
    let start = builder_pool::started(f.common(), tree).filter(|_| !stopped);
    let since = match start {
        Some(at) => must(tree, &["merge-base", &at.base, "HEAD"])?,
        None => must(tree, &["rev-parse", "HEAD"])?,
    };
    let named = |args: &[&str]| {
        let all = [&["-c", "core.quotePath=false"], args].concat();
        must(tree, &all).map(|out| lines(&out))
    };
    let mut files = named(&["diff", "--name-only", "--no-renames", &since])?;
    files.extend(named(&["ls-files", "--others", "--exclude-standard"])?);
    let code = more_than(tree, &since, files.iter().map(String::as_str));
    if code.is_empty() {
        return Ok(None);
    }
    if Lights::new(tree, f.common()).converts(f.feature(), f.tasks()) {
        return Ok(Some(said(format!("hand-in: refused - nothing done: {} is a LIGHT tree, whose hand-in takes documents and comments alone, and this process-decision conversion changes more ({}). A conversion is not turned back: take that change out, file it as a task of its own (make task-add F={} KIND=<kind>/<domain> TITLE=\"<the fault, its paths>\"), and run this again\n", tree.display(), code.join(", "), f.feature()), 2)));
    }
    let reply = f.turned_back(&since, &code)?;
    // a stopped hand-in's scratch refs and files go with it: its work is in the kept commit
    for task in f.tasks() {
        git(tree, &["update-ref", "-d", &scratch_ref(f.feature(), task)])?;
    }
    let _ = std::fs::remove_dir_all(git_dir(tree)?.join(FILES));
    Ok(Some(reply))
}
