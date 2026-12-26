A session writes in its own tree, never in the mirror

The mirror is `/diagram`, the main checkout, outside its trees' directories (`/diagram/.worktrees/`, and the older layout's). The
main-tree guard judges each write of a Bash command, and the file an Edit, Write or NotebookEdit call names:

- `landing_judged`: by where it LANDS, not where the shell stands. A read, and a write landing outside the mirror, pass in silence.
- `write_moved`: a write that lands in the mirror only by the shell's place or a `cd` runs at the same relative place in the
  session's tree, and the session is told why. The shell stays there.
- `unmovable_refused`: such a write is refused where it cannot be moved. Run it in your tree yourself.
- `named_refused`: a write that names the mirror (`git -C /diagram commit`, `> /diagram/x`, an Edit of `/diagram/x`) is refused. Name
  your tree.
- `git_forms_read`: a git command writes where git runs or where its form says; most forms that change `.git` alone are no write.
- `text_resolved`: a place the command's text settles is resolved as bash does it, up to 128 values of one name and 64 combinations
  of several.
- `unknown_last_known`: a place it cannot settle lies where its known start does, else where the shell was last known.
- `quoted_word_whole`: a quoted path is one word.
- `program_judged`: a Python program from `-c` or stdin that may write is a write where the shell stands, or at its
  `sys.argv[N]` word.
- `records_outside`: the project's records in the common git directory (`/diagram/.git/`), a tree's own logs under
  `.git/worktrees/<tree>/` with them, are no part of the mirror; git's own files there are.
- `reads_unheld`: a read-only command run in the wrong tree is held by no guard.
- `corpus_replayed`: the suite replays the 173 refusals that shaped the guard; none may be refused.
- `escape_reasoned`: `MAIN_TREE_OK="<reason>"` in the command stands every refusal and move aside, for a write the mirror itself
  must have (an Edit has no escape: write it by Bash); `make guard-log GUARD=main-tree` lists its uses. `reads_unheld` and
  `corpus_replayed` need no escape.

Kept by the guard's suite, `tests/hooks/test-main-tree-hooks.sh`, and cited nowhere, since a test only asserts a rule:
`corpus_replayed`.
