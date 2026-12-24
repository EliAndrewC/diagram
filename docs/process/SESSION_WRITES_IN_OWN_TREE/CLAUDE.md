A session writes in its own tree, never in the mirror

The mirror is `/diagram`, the main checkout, outside its trees' directories. The main-tree guard judges each write of a Bash command:

- `landing_judged`: by where it LANDS, followed through the command's own `cd`s, assignments and subshells from the shell's directory.
  A read, and a write landing outside the mirror, pass in silence.
- `write_moved`: a write the mirror gets only from where the shell stands or a `cd` puts it runs in the session's tree instead, at the
  same relative place: the `cd` is rewritten, or `cd <tree> &&` put in front, and the session told why. The shell stays there.
- `unmovable_refused`: such a write is refused where the session's tree cannot be found or does not stand, or the rewrite would still
  write the mirror. Run it in your tree yourself.
- `named_refused`: a write that names the mirror (`git -C /diagram commit`, `> /diagram/x`) is refused, never moved. Name your tree.
- `git_forms_read`: a git command writes where git runs or where its form says; one that changes `.git` alone is no write, but for
  the common ones (`commit`, `push`, `tag`, a writing `branch`).
- `text_resolved`: a place the command's own text settles is resolved as bash does it, up to 128 values of one name and 64
  combinations of several.
- `unknown_last_known`: a place it cannot settle lies where its known start does, else where the shell was last known.
- `quoted_word_whole`: a quoted path with a blank or shell character in it is one word.
- `program_judged`: a Python program from `-c` or stdin that may write is a write where the shell stands, or at the word its
  `sys.argv[N]` names.
- `records_outside`: the project's records in the common git directory (`/diagram/.git/l7r-<name>/`) are no part of the mirror.
- `reads_unheld`: a read-only command run in the wrong tree is held by no guard.
- `corpus_replayed`: the 173 refusals that shaped the guard are replayed by its suite, and none may be refused.
- `escape_reasoned`: `MAIN_TREE_OK="<reason>"` in the command stands every refusal and move aside, for a write the mirror itself
  must have; `make guard-log GUARD=main-tree` lists its uses. `reads_unheld` and `corpus_replayed` need no escape.
