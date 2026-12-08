//! Two steps of `walk_text`'s walk over a command's segments, split out of `tree.rs` at the 1,000-line bar (fix-up r406): a
//! `cd`, `pushd` or `popd` segment's move, and the Python program a segment runs from stdin or a script file.

use super::python::{heredoc_written, script_program, stdin_program, Judge, Program, Stdin};
use super::{cd_to, moved, path_write, place, redirects, Env, Target};

/// A `cd`, `pushd` or `popd` segment's step of the walk, true where `seg` is one: its redirects placed where the shell stood, then
/// the shell moved - `eff`, the `hint` it was last known at and whether it went into main (`at`) - and `$PWD` and `$OLDPWD` with it.
pub(super) fn cd_step(
    (seg, toks): (&str, &[&str]),
    env: &mut Env,
    (home, main): (&str, &str),
    (eff, hint, cd_into_main): (&mut Option<String>, &mut &'static str, &mut bool),
    targets: &mut Vec<Target>,
    showing: &str,
) -> bool {
    if !matches!(toks.first(), Some(&"cd" | &"pushd" | &"popd")) {
        return false;
    }
    // 451 T436: bash opens a `cd`'s redirects before it moves, where the shell stood and with its `$PWD` (measured
    // 2026-11-27 under bash 5.3: `cd b > out1` and `cd b > $PWD/out2` standing in `a` each made `a/...`, nothing in `b`)
    let opened = redirects(seg)
        .into_iter()
        .map(|t| path_write(t, env, home, eff.as_deref()))
        .collect();
    place(targets, opened, (0, None, None), showing, hint, main);
    if toks.first() == Some(&"popd") {
        moved(env, None, eff.take());
        return true;
    }
    let class;
    (*eff, class) = cd_to(toks, env, home, eff.take(), main);
    if let Some(class) = class {
        *hint = class;
        *cd_into_main |= class == "main";
    }
    true
}

/// The Python program a segment runs from stdin (451 T42) and, for make-only and gate-write, one it runs from a script file the
/// same way, an unread script failing open (467 T02), the scripts its heredocs write added to `written`; the script's word's
/// index beside it.
pub(super) fn run_program(
    (seg, toks, upstream): (&str, &[&str], Option<&str>),
    programs: &[Program],
    written: &mut Vec<(String, Program)>,
    env: &Env,
    (home, at): (&str, Option<&str>),
    judge: Judge,
) -> (Stdin, Option<usize>) {
    match stdin_program(toks, upstream, programs, env, home, at) {
        Stdin::None if judge == Judge::Scripts => {
            let new = heredoc_written(seg, toks, programs, written, env, (home, at));
            written.extend(new);
            script_program(toks, written, env, home, at)
        }
        s => (s, None),
    }
}
