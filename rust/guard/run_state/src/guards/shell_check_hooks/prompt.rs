// A HEREDOC BODY HOLDING `$$(` IS REFUSED AT ONCE (497 T83): a quoted heredoc's body holding `$$(` - a Makefile recipe's `$(`, as
// an edit script or a test's stand-in Makefile carries it - is refused, naming the Write and Edit tools.
//
// WHY: Claude Code (2.1.353) stops such a command for a permission prompt even in bypass mode whenever the command also holds
// another construct its checker reads closely - a `#` comment, a variable, an `rm`, a `sed -i` - and the user-level
// `prompt-timeout.py` denies an unanswered prompt after 120 s. On 2026-12-19 01:35Z-13:35Z that cost 7 of 60 tasks 120 s and a
// turn each (`docs/records/measurements/2026-12-20/494-t88-recovery-causes/results.md`); from 2026-12-14 to 12-20, 19 of the 40
// Bash calls denied so held `$$(` in a heredoc body. Reproduced in a bypass session on 2026-12-20: `cat > /dev/null <<'E'` over
// `a=$$(git rev-parse --show-toplevel)` then `echo x  # a comment` was prompted; the same without the comment, with `$(` for
// `$$(`, or with `$$x`, ran; with `rm -f <path>`, `sed -i ... <path>` or `S=<path>; echo $S` after it, prompted.
//
// The whole form is refused, not only the combinations seen prompted: the checker's list of such constructs is its own and
// unpublished, and in the transcripts 4 of the 19 held none of the four named. A refusal costs a turn; a prompt 120 s and a turn.
// GUARD_EDIT_OK: 497 T83 - adding a rule, a heredoc body holding $$( refused before the harness's unanswerable prompt

use std::sync::LazyLock;

use fancy_regex::Regex;

// A heredoc whose delimiter is quoted or escaped: its delimiter in group 1, 2 or 3, its opener's line and body in group 4.
static QUOTED_HEREDOC: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(
        r#"(?sm)<<-?\s*(?:'(\w+)'|"(\w+)"|\\(\w+))(.*?)^[ \t]*(?:\1|\2|\3)[ \t]*$"#,
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// The refusal.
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
