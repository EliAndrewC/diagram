# SHELL_COMMAND_CHECKED_FIRST: a Bash command that cannot work is refused before it runs

## The decision

A Bash command that cannot work, or that parses cleanly into the wrong thing, is refused before it runs rather than failing or misfiring at run time: one that does not parse, a backtick span the shell would execute, a commit message the shell would mangle, a co-author trailer at any address but the project's, a merge whose conflict a pipe would hide, a heredoc that stops on a permission prompt no one answers, a `sed -i` that may edit every line, a search of the whole container. The GM, 2026-09-12. The record of his words: `specs/236-catch-mistakes-early-and-cheaply/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| **a Bash command that cannot work is refused BEFORE it runs** (GM 2026-09-12: *"if we are running a command in bash, and that command has a syntax error such that it is not going to work ... can we not have a hook which checks the syntax of the command before we run it and rejects it early?"*). Eight rules, listed under "The rules" below, each recording its own name so the census can price them apart. The first four were measured before they were written: 238 real commands replayed, 2 refused by the parse, both of which had also failed at run time, 0 false positives, 23 more caught by the `-m` ban; and across the 60 most recent transcripts NOT ONE executing backtick span was a deliberate substitution. Escape `SHELL_CHECK_OK` with a reason | [`rust/guard/command_rules/src/guards/shell_check_hooks.rs`](../../../rust/guard/command_rules/src/guards/shell_check_hooks.rs), with [`conflict.rs`](../../../rust/guard/command_rules/src/guards/shell_check_hooks/conflict.rs), [`prompt.rs`](../../../rust/guard/command_rules/src/guards/shell_check_hooks/prompt.rs), [`sed_address.rs`](../../../rust/guard/command_rules/src/guards/shell_check_hooks/sed_address.rs) and [`disk_walk.rs`](../../../rust/guard/command_rules/src/guards/shell_check_hooks/disk_walk.rs) beside it for the last four rules (the verdicts; the backtick walk is `l7r_base::shape::executing_backticks`, shared with the Makefile recipe-comment guard); `tests/hooks/test-shell-check-hooks.sh`, which REPLAYS `tests/hooks/fixtures/bash-parse-corpus-2026-09.json` through the hook on every run, so the false-positive rate is measured rather than remembered |

## The rules

In the order the guard asks them; the first one broken answers.

1. `parse`: the command does not parse, asked with the options the tool's own shell can enable (`bash -O extglob -n`, because plain `bash -n` refuses `shopt -s extglob` on one line and `!(x)` on the next, which the tool runs).
2. `executing-backtick`: a backtick span bash would execute, which the parse cannot see because it is valid syntax (the GM: *"putting backticks in a place that they do not belong ... reject it early"*).
3. `commit-dash-m`: a `git commit -m` carrying a double quote, a newline or a second `-m`, because the broken form parses cleanly into the wrong message. Where the message is unambiguous and the result passes every rule, the command is rewritten into a quoted `-F -` heredoc and a notice says so; otherwise it is refused.
4. `coauthor-address`: a co-author trailer addressed to anything but `noreply@anthropic.com`, by any route (`-m`, `-F -`, `-F <file>`, `--trailer`), after a placeholder address reached main on a history that is never rewritten.
5. `cut-conflict` (477 T549): a `git merge`, `git cherry-pick` or `git revert` piped into `head`, `tail` or `grep`, which can hide its `CONFLICT` lines and loses its exit status. The refusal names `git diff --name-only --diff-filter=U`; the command passes with that check after the merge, with `--abort`, `--quit` or `--ff-only`, or with its output sent to a file.
6. `heredoc-prompt` (497 T83): a quoted heredoc whose body holds `$$(`, for which Claude Code can ask a permission no one answers, the call denied after 120 s. The refusal names the Write and Edit tools and not the escape, whose comment is itself one of the things that raise the prompt.
7. `sed-address` (500 T17): a `sed -i` whose script opens on a variable that may be empty, which would then edit every line of the file. The refusal names `${n:?}`, which stops the command instead.
8. `whole-disk` (519 T94): a `find` or `bfs` from `/`, a `du`, recursive `grep` or `rg` over it, or the same from `.` after a `cd /`. Such a walk pushes every session's programs out of memory and slows them all. The refusal names the folder to search, a tree's cargo target directory for a compiled test binary; a `find` or `rg` held to a depth of 2 passes. A `pkill -f` of a `find` is refused under it too, since a session's shell runs `find` as `bfs` and the pattern stops nothing.
