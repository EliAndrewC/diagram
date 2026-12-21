// NOTHING COMPILES IN A LIGHT BUILDER'S TREE (497 T09; the GM 2026-12-19: "in fact cannot compile anything"): every step of `l7r-gate
// rust` that compiles is refused in a tree named `light<N>` (`l7r_base::builder_pool::is_light`), whatever asks it - a make target
// the guard's list does not know, a script, the pre-warm - so `make builder-checks` on a change that is more than comments ends
// there. The format, which compiles nothing, runs; the steps that read a delta are answered before this is asked.

use std::path::{Path, PathBuf};

use super::{comments, fn_length, nice, slot, start};
use crate::Reply;

// The answer of a step that runs no check and needs neither a lock nor a world, `tree` naming the tree asked of: a delta's
// comment-only reading (485 T58, `comments.rs`), clippy's function-length bar over the delta (477 T677, `fn_length.rs`), the
// shell's tool builds' question (494 T58, `slot/critical.rs`) and their priority (501 T37, `nice.rs`), the commit the delta is read
// from (490 T43, `start.rs`); then the light tree's [`refusal`]. None: the step goes on.
pub(super) fn unbuilt(tree: &dyn Fn() -> PathBuf, cmd: &str, args: &[String]) -> Option<Reply> {
    match cmd {
        comments::STEP => Some(comments::run(&tree(), args)),
        fn_length::STEP => Some(fn_length::run(&tree(), args)),
        slot::critical::STEP => Some(slot::critical::answer(&tree())),
        start::STEP => Some(start::run(&tree(), args)),
        nice::STEP => Some(nice::answer(&l7r_base::env::Rooted::process(tree()), args)),
        _ => refusal(&tree(), cmd),
    }
}

// The step that runs in a light tree past the delta's readers.
const FORMAT: &str = "format";

// The refusal of `cmd` in the tree at `tree`, none in a Rust builder's or for the format.
pub(super) fn refusal(tree: &Path, cmd: &str) -> Option<Reply> {
    if cmd == FORMAT || !l7r_base::builder_pool::is_light(tree) {
        return None;
    }
    let said = format!("rust-checks: refused - {} is a light tree, where nothing compiles, and `{cmd}` compiles: change documents and comments alone there; where the task needs code, or a measurement needs a build, hand in as it stands (make builder-done) and it goes to a Rust builder with the work kept (497 T09, 501 T23)\n", tree.display());
    Some(Reply {
        stdout: String::new(),
        stderr: said,
        code: 2,
    })
}
