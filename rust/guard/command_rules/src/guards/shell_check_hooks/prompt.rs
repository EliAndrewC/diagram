// PROCESS: SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt
// A command whose text holds `$$(` - a Makefile recipe's `$(`, as an edit script, a search or a task's title carries it - is refused,
// naming the ways to write it. Claude Code stops such a command for a permission prompt, even in bypass mode, whenever the command also
// holds another construct its checker reads closely: a `#` comment, an assignment, an `rm`, a pipe into `cut`. No one answers, and a hook
// in the user's own settings denies the prompt after 120 s.
//
// The text itself raises it, wherever it stands: a quoted or an unquoted heredoc's body, single or double quotes, a comment (each
// prompted when tried, the first on 2026-12-20, the others in Claude Code 2.1.358, 2026-12-28). Escaped or split, as the message
// says, it ran beside the same constructs.
//
// Every command that holds it is refused, not only those combinations: the checker's list of such constructs is its own and
// unpublished. A needless refusal costs a turn, a prompt 120 s and a turn.

pub(super) const MESSAGE: &str = "BLOCKED: `$$(` anywhere in a command, quoted or not, can make Claude Code ask permission, \
which no one answers. In single quotes split it, `$$''(`; in double quotes, or a grep or sed pattern, escape it, `\\$\\$(` \
(`\\$\\$\\(` with -E or -P). A heredoc: write the file or the edit script with the Write tool (an edit with the Edit tool), then run it in a command of its own.";

// The rule's problem with `cmd`, or None.
pub(super) fn harness_prompt(cmd: &str) -> Option<String> {
    cmd.contains("$$(").then(|| MESSAGE.to_owned())
}

#[cfg(test)]
mod tests;
