// Two steps of `walk_text`'s walk over a command's segments: a `cd`, `pushd` or `popd` segment's move, and the Python program a
// segment runs from stdin or a script file.

use super::python::{heredoc_written, script_program, stdin_program, Judge, Program, Stdin};
use super::{cd_to, moved, path_write, place, redirects, Env, Target};

// A `cd`, `pushd` or `popd` segment's step of the walk, true where `seg` is one: its redirects placed where the shell stood, then
// the shell moved - `eff`, the `hint` it was last known at and whether it went into main (`at`) - and `$PWD` and `$OLDPWD` with it. `back`
// is where a `cd -` goes, where known.
pub(super) fn cd_step(
    (seg, toks): (&str, &[&str]),
    env: &mut Env,
    (home, main, back): (&str, &str, Option<String>),
    (eff, hint, cd_into_main): (&mut Option<String>, &mut &'static str, &mut bool),
    targets: &mut Vec<Target>,
    showing: &str,
) -> bool {
    if !matches!(toks.first(), Some(&"cd" | &"pushd" | &"popd")) {
        return false;
    }
    // bash opens a `cd`'s redirects before it moves, where the shell stood and with its `$PWD`: `cd b > out` standing in `a`
    // makes `a/out`
    let opened = redirects(seg)
        .into_iter()
        .map(|t| path_write(t, env, home, eff.as_deref()))
        .collect();
    place(targets, opened, (0, None, None, None), showing, hint, main);
    if toks.first() == Some(&"popd") {
        moved(env, None, eff.take());
        return true;
    }
    let class;
    (*eff, class) = cd_to(toks, env, (home, main), eff.take(), back);
    if let Some(class) = class {
        *hint = class;
        *cd_into_main |= class == "main";
    }
    true
}

// The Python program a segment runs from stdin and, for the callers that judge scripts, one it runs from a script file, where a
// script that cannot be read is let pass. The scripts the segment's heredocs write are added to `written`; the index of the script's
// word is returned beside the program.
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
