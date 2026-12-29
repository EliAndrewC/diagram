A Bash command that cannot work, or that parses into something its writer did not mean, is refused before it runs

**Refused** by `shell-check-hooks` before the command runs. The rules are asked in this order and the first one broken answers:

- `parse`: the command does not parse under `bash -O extglob -n`. Instead: fix the quoting the parser's message names; put a
  message or a document in a quoted heredoc (`<<'EOF'`).
- `executing_backtick`: a backtick span bash would run, in double quotes, bare, or in an unquoted heredoc's body. Instead: single
  quotes or a quoted heredoc for a code span, `$(...)` for a substitution.
- `commit_dash_m`: a `git commit` with a `-m` message that holds a double quote or a newline or is built of several quoted pieces,
  or with two `-m` or more. Instead: `git commit -F - <<'EOF'`.
- `coauthor_address`: a commit whose co-author trailer has an address other than `noreply@anthropic.com`, given by `-m`, `-F -`,
  `-F <file>` or `--trailer`. Instead: that address; other trailers pass.
- `cut_conflict`: a `git merge`, `cherry-pick` or `revert` piped into `head`, `tail` or `grep`. Instead: run it unpiped or into a
  log file, then `git diff --name-only --diff-filter=U`; with that check after it in the same command, the pipe passes.
- `heredoc_prompt`: a command that holds `$$(`, `$${` or `$$[` anywhere: in a heredoc, in quotes, in a comment. Instead: `$$''(` in single quotes;
  `\$\$(` in double quotes or in a pattern of `grep` or `sed` (`\$\$\(` with `-E` or `-P`); for a heredoc, write the file with the Write or Edit tool and run it
  in a command of its own. Also, outside a heredoc, a `{` in an expansion's default (`${n:-{}}`; instead `[ -n "$n" ] || n='{}'`) and a `$`
  that ends a line continued by `\` (instead: one line, or a file).
- `rm_prompt`: an `rm` or `rmdir` whose target is `$v/` and then a `*`, `?`, `[`, `{` or `$`; is `*` or `./*`; or is `<folder>/*` after a
  `cd`. Instead: `${v:?}/...`; the folder's full path before the `*`.
- `sed_address`: a `sed -i` whose script opens on a variable or a `$(...)` that may be empty. Instead: `${n:?}`, a substitution's
  result assigned to `n` first.
- `whole_disk`: a `find`, `bfs`, `du`, recursive `grep` or `rg` over `/`, or over `.` after a `cd /`, and a `pkill -f` of a `find`.
  Instead: search the folder that holds the file, or `/` to a depth of 2 with `find` or `rg`; list the walks with
  `pgrep -af '^bfs '` and `kill` your own.
- `whole_history`: a `git log` with `-S` or `-G` over no path or over the whole tree, in a tree whose `Makefile` has `word-origin`.
  Instead: the `make word-origin WORD="<the word>"` the refusal prints, or the search with a path.

**Rewritten**, not refused:

- `message_moved`: a command `commit_dash_m` holds, whose messages can be moved exactly, runs with them in a quoted `-F -` heredoc,
  and a notice says so.

**Passed**:

- `escape`: `<command>  # SHELL_CHECK_OK: <reason>` passes a command that is right as written, whichever rule holds it; not of use
  for `heredoc_prompt` and `rm_prompt`, whose commands would stop on the prompt.
