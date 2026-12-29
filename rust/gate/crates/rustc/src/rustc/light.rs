// NOTHING COMPILES IN A LIGHT BUILDER'S TREE: every step of `karo-gate rust` but the format and those that read a delta is refused in a
// tree named `light<N>` (`karo_text::builder_pool::is_light`), even one that compiles nothing (`dead`). It is refused
// whatever asks it - a make target the guard's list does not know, a script - so `make builder-checks` on a change that is
// more than comments ends there. The steps that read a delta are answered before this is asked.

use std::path::{Path, PathBuf};

use super::{fn_length, nice, phase, reaching, slot, start};
use crate::Reply;

// The answer of a step that runs no check and needs neither a lock nor a world, `tree` naming the tree asked of: clippy's function-length bar over the delta (`fn_length.rs`), the shell's question for its tool
// builds (`slot/critical.rs`, `slot/first.rs`) and their priority (`nice.rs`), the commit the delta is read from (`start.rs`); for any other step, the
// light tree's [`refusal`]. None: the step goes on.
pub(super) fn unbuilt(tree: &dyn Fn() -> PathBuf, cmd: &str, args: &[String]) -> Option<Reply> {
    match cmd {
        fn_length::STEP => Some(fn_length::run(&tree(), args)),
        slot::critical::STEP => Some(slot::critical::answer(&tree())),
        slot::first::STEP => Some(slot::first::answer(&tree())),
        start::STEP => Some(phase::asked(&tree(), cmd, |t| start::run(t, args))),
        nice::STEP => Some(nice::answer(&karo_text::env::Rooted::process(tree()), args)),
        // it reads the change first, and refuses a light tree's itself where that is more than comments (`reaching.rs`)
        "test" if args.iter().any(|a| a == reaching::FLAG) => None,
        _ => refusal(&tree(), cmd),
    }
}

// The step that runs in a light tree past the delta's readers.
const FORMAT: &str = "format";

// The refusal of `cmd` in the tree at `tree`, none in a Rust builder's or for the format.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there
pub(super) fn refusal(tree: &Path, cmd: &str) -> Option<Reply> {
    if cmd == FORMAT || !karo_text::builder_pool::is_light(tree) {
        return None;
    }
    let said = format!("rust-checks: refused - {} is a light tree, where nothing compiles, and `{cmd}` compiles: change documents and comments there, or delete what is safely gone; where the task needs code, or a measurement needs a build, hand in as it stands (make builder-done), or, with no work or documents alone, hand in nothing and report `RUNNER: a Rust builder takes it`: either way it goes to a Rust builder with the work kept (497 T09, 501 T23)\n", tree.display());
    Some(Reply {
        stdout: String::new(),
        stderr: said,
        code: 2,
    })
}
