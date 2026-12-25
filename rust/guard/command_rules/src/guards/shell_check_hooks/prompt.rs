// PROCESS: SHELL_COMMAND_CHECKED_FIRST.heredoc_prompt
// A quoted heredoc's body holding `$$(` - a Makefile recipe's `$(`, as an edit script or a test's stand-in Makefile carries it - is
// refused, naming the Write and Edit tools. Claude Code stops such a command for a permission prompt, even in bypass mode, whenever the
// command also holds another construct its checker reads closely: a `#` comment, a variable, an `rm`, a `sed -i`. No one answers, and
// a hook in the user's own settings denies the prompt after 120 s.
//
// The whole form is refused, not only those combinations: the checker's list of such constructs is its own and unpublished, and it has
// prompted for commands that held none of the four. A needless refusal costs a turn, a prompt 120 s and a turn.

use std::sync::LazyLock;

use fancy_regex::Regex;

// A heredoc whose delimiter is quoted or escaped: its delimiter in group 1, 2 or 3, its opener's line and body in group 4.
static QUOTED_HEREDOC: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(
        r#"(?sm)<<-?\s*(?:'([^'\n]+)'|"([^"\n]+)"|\\((?>[^\s'"\\;&|<>()`]+)))(.*?)^[ \t]*(?:\1|\2|\3)[ \t]*$"#,
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

pub(super) const MESSAGE: &str = "BLOCKED: a heredoc body holding `$$(` makes Claude Code ask permission whenever the command also \
holds a comment, a variable, an `rm` or a `sed -i`; no one answers, so the call is denied after 120 s. Write the file or the edit \
script with the Write tool (an edit with the Edit tool), then run it in a command of its own.";

// Whether a quoted heredoc's body in `cmd` holds `$$(`; the opener's own line is the command's, not the body's.
fn body_holds(cmd: &str) -> bool {
    QUOTED_HEREDOC
        .captures_iter(cmd)
        .map_while(Result::ok)
        .filter_map(|c| c.get(4))
        .any(|m| {
            m.as_str()
                .split_once('\n')
                .is_some_and(|(_, body)| body.contains("$$("))
        })
}

// The rule's problem with `cmd`, or None.
pub(super) fn harness_prompt(cmd: &str) -> Option<String> {
    (cmd.contains("$$(") && cmd.contains("<<") && body_holds(cmd)).then(|| MESSAGE.to_owned())
}

#[cfg(test)]
mod tests;
