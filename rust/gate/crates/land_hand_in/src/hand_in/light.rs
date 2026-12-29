// A light builder's hand-in takes documents, comments and deletions alone, the research record a document too: its tree compiled nothing, so a change of code there was
// checked by nobody. A deletion of code is taken where the commit's message says why it is safe and no code still names a file that is
// gone (`karo_gate_comments::comment_form::deletes`); promotion tests it, and a red there ejects it. This is asked of every hand-in from a tree named `light<N>`, a repair's and a close-out's too, by the rule `make
// builder-checks` has for a comment-only delta (`karo_gate_comments::comment_form::only`). Anything else is refused and turned back: the
// work is kept at a ref, the tree freed, and the task is a Rust builder's from then on, whose tree starts with that work (the task
// crate's `builder_tree/back.rs`).
//
// A process-decision conversion is never turned back, since a fault in code that it exposes is a task of its own. Its refusal says
// to take the code out, file it and hand in the conversion, the tree still held.
//
// While a path stands unmerged, as after a hand-in that stopped on a conflict, nothing is judged: the resume answers that first,
// and its next run is judged against the base the work then stands on (`only::work_base`, which `make builder-checks` reads too).

use karo_gate_comments::comment_form::deletes;
use karo_gate_comments::comment_form::only::{more_than, work_base};
use karo_gate_core::Reply;
use karo_gate_task_brief::builder_done::Found;
use karo_queue::builder_queue::light::Lights;
use karo_text::builder_pool;

use super::super::unfinished::{git, git_dir, lines};
use super::{must, said, scratch_ref, FILES};

// The refusal of `f`'s hand-in from a light tree, its work turned back or (a conversion's) left held; none where its tree is a Rust
// builder's, it changes documents and comments alone or writes the research record or moves its data unchanged, it only deletes and says why that is safe, or (`bring`) nothing is handed in.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.conversion_not_turned_back
pub fn judged(f: &Found, bring: bool) -> Result<Option<Reply>, String> {
    let tree = f.tree();
    if bring
        || !builder_pool::is_light(tree)
        || !must(tree, &["ls-files", "--unmerged"])?.is_empty()
    {
        return Ok(None);
    }
    let from = work_base(f.common(), tree).unwrap_or_else(|| "HEAD".to_owned());
    let since = must(tree, &["merge-base", &from, "HEAD"])?;
    let named = |args: &[&str]| {
        let all = [&["-c", "core.quotePath=false"], args].concat();
        must(tree, &all).map(|out| lines(&out))
    };
    let mut files = named(&["diff", "--name-only", "--no-renames", &since])?;
    files
        .extend(karo_base::untracked::files(tree).ok_or("git could not list the untracked files")?);
    let changed = more_than(tree, &since, files.iter().map(String::as_str));
    if changed.is_empty() {
        return Ok(None);
    }
    let read = deletes::read(tree, &since, &changed)?;
    let mut code = read.stops();
    if code.is_empty() {
        if !read.lost || deletes::reason(&f.message()).is_some() {
            return Ok(None);
        }
        code = vec![format!(
            "a deletion, with no line `{} <what goes> - <why it is safe>` in MSG",
            deletes::SAFE
        )];
    }
    if Lights::new(tree, f.common()).converts(f.feature(), f.tasks()) {
        return Ok(Some(said(format!("hand-in: refused - nothing done: {} is a LIGHT tree, whose hand-in takes documents, comments and deletions that MSG says are safe, and this process-decision conversion changes more ({}). A conversion is not turned back: take that change out, file it as a task of its own (make task-add F={} KIND=<kind>/<domain> TITLE=\"<the fault, its paths>\"), and run this again\n", tree.display(), code.join(", "), f.feature()), 2)));
    }
    let reply = f.turned_back(&since, &code)?;
    // a stopped hand-in's scratch refs and files go with it: its work is in the kept commit
    for task in f.tasks() {
        git(tree, &["update-ref", "-d", &scratch_ref(f.feature(), task)])?;
    }
    let _ = std::fs::remove_dir_all(git_dir(tree)?.join(FILES));
    Ok(Some(reply))
}
