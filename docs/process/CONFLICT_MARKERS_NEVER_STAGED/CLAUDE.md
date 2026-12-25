A file holding an unresolved conflict's markers is never staged or committed, judged by its content, not the merge state

**Refused** by `rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs` in a Bash command, naming each file:

- `conflict_refused`: a `git add` or `git commit` that would stage or commit a file holding two of git's three markers in
  their order, each at column 0: seven `<`, a line of exactly seven `=`, seven `>`. Instead: resolve the file in one command,
  then add it in the next. An add of a file the same command resolves first passes, where nothing in the command commits; `git
  stage`, and an add in a string a shell runs, are taken to follow every change: a gap.
- `asked_of_git`: what the command would stage is git's own answer, its `cd`, `-C` and `VAR=` words followed, on every line, in
  a subshell and in a string or heredoc a shell runs; a name given its value by a loop, `read` or `$(...)` is not: a gap. `git
  stage` is an add. A commit, and a merge's `--continue` or its kin's, is judged by its staged copies too.

**Checked again**, by the same detector:

- `tool_commits`: `make builder-done` and its hand-in refuse, nothing committed, where a changed file holds one. Instead:
  resolve it in the tree and run it again.
- `tracked_scanned`: `make static` and the push read every tracked file and fail naming each that holds one. Instead: resolve
  it in a commit on top.

**Escape**: `CONFLICT_MARKERS_OK="<reason>"` in the command, two words and eight characters or more, logged; it opens the guard's
two rules alone.

- `file_declares`: a file that must show a conflict says `CONFLICT_MARKERS_OK: <reason>`, held to the same floor, at the start of a
  line (after a comment's marks) in its first 40 lines (a convention); every check here then passes it, and `make audit` lists it.
