// PROCESS: SHELL_COMMAND_CHECKED_FIRST.rm_prompt
// An `rm` or `rmdir` whose target could be `/*` or a folder's whole contents, were a variable in it empty or a `cd` before it failed, is
// refused: Claude Code asks permission for it even in bypass mode, no one answers, and the call is denied after 120 s. The forms are
// those that raised the prompt when tried in Claude Code 2.1.358 (2026-12-29); each spelling a refusal names ran in their place.
//
// Claude Code passes some of them where it can tell the variable's value (`S=/tmp/x; rm -f $S/*`), but not after a `cd` or in a loop.
// The rule does not follow it there: `${S:?}` costs nothing and always runs.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{hit, re, runs, segments, Word};

// `$S/` followed by what the shell expands, quoted or not: `$S/*`, `"$S/$f"`, `${S}/{a,b}`. `$S/a*` and `${S:?}/*` are none.
static OPEN: LazyLock<Regex> = LazyLock::new(|| re(r#"^"?\$(?:\w+|\{\w+\})"?/+"?[*?\[{$]"#));
// All of the current folder, and all of a folder under it.
static HERE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\./+)?\*$"));
static UNDER: LazyLock<Regex> = LazyLock::new(|| re(r"^[\w.][^$]*/\*$"));

// What to write for the target `w`, or None where it runs unasked. `moved`: a `cd` stands before the rm.
fn instead(w: &Word, moved: bool) -> Option<&'static str> {
    if hit(&OPEN, &w.raw) {
        return Some("the leading variable as `${name:?}`, which stops an empty one");
    }
    (hit(&HERE, w.raw.trim_end_matches(')')) || moved && hit(&UNDER, &w.raw))
        .then_some("the folder's full path before the `*`, or `\"${dir:?}\"/*`")
}

// The rule's problem with `cmd`, or None.
pub(super) fn asked_target(cmd: &str) -> Option<String> {
    if !cmd.contains("rm") {
        return None;
    }
    let mut moved = false;
    for seg in segments(&karo_text::shape::strip_heredocs(cmd)) {
        moved |= runs(&seg, "cd").is_some();
        let Some(at) = runs(&seg, "rm").or_else(|| runs(&seg, "rmdir")) else {
            continue;
        };
        for w in &seg[at + 1..] {
            if let Some(way) = instead(w, moved) {
                return Some(format!(
                    "BLOCKED: Claude Code asks permission for `rm` on `{}`, and no one answers. Write {way}.",
                    w.raw
                ));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
