// PROCESS: SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt
// A command whose text holds `$$(`, `$${` or `$$[` - a Makefile recipe's `$(`, as an edit script, a search or a task's title carries it -
// is refused, naming the ways to write it. Claude Code stops such a command for a permission prompt, even in bypass mode, whenever the
// command also holds another construct its checker reads closely: a `#` comment, an assignment, an `rm`, a pipe into `cut`. No one
// answers, and a hook in the user's own settings denies the prompt after 120 s.
//
// The text itself raises it, wherever it stands: a quoted or an unquoted heredoc's body, single or double quotes, a comment (each
// prompted when tried, the first on 2026-12-20, the others in Claude Code 2.1.358, 2026-12-28, `$${` and `$$[` on 2026-12-29). Escaped or
// split, as the message says, it ran beside the same constructs.
//
// Two forms outside a heredoc raise it alone (tried 2026-12-29): a `{` in the default of an expansion (`${n:-{}}`), and a `$` that ends
// a continued line.
//
// Every command that holds one is refused, not only those combinations: the checker's list of such constructs is its own and
// unpublished. A needless refusal costs a turn, a prompt 120 s and a turn.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{hit, re};

pub(super) const MESSAGE: &str = "BLOCKED: `$$(`, `$${` or `$$[` anywhere in a command, quoted or not, can make Claude Code ask \
permission, which no one answers. In single quotes split it, `$$''(`; in double quotes, or a grep or sed pattern, escape it, `\\$\\$(` \
(`\\$\\$\\(` with -E or -P). A heredoc: write the file or the edit script with the Write tool (an edit with the Edit tool), then run it in a command of its own.";

const DEFAULT: &str = "BLOCKED: Claude Code asks permission for a `{` in an expansion's default (`${n:-{}}`), and no one answers. \
Set it first: `[ -n \"$n\" ] || n='{}'`.";

const CONTINUED: &str = "BLOCKED: Claude Code asks permission for a `$` that ends a line continued by `\\`, and no one answers. \
Put the text on one line, or in a file with the Write tool.";

// `${n:-...{`, the `{` in the default's own text: one in a quoted string or a `$(...)` there runs unasked.
static BRACE: LazyLock<Regex> = LazyLock::new(|| re(r#"\$\{\w+:?[-=+?][^}$'"\n]*\{"#));

// The rule's problem with `cmd`, or None.
pub(super) fn harness_prompt(cmd: &str) -> Option<String> {
    if ["$$(", "$${", "$$["].iter().any(|form| cmd.contains(form)) {
        return Some(MESSAGE.to_owned());
    }
    if !(cmd.contains("${") || cmd.contains("$\\\n")) {
        return None;
    }
    let shell = karo_text::shape::strip_heredocs(cmd);
    let said = if shell.contains("$\\\n") {
        CONTINUED
    } else if hit(&BRACE, &shell) {
        DEFAULT
    } else {
        return None;
    };
    Some(said.to_owned())
}

#[cfg(test)]
mod tests;
