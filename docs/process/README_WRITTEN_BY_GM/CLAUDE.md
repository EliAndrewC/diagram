A README is the GM's to write: a session writes none in the project's tree

- `readme_refused`: a call that writes, replaces or removes a README in the tree is refused. A README is a file named `README` in any
  case, alone or with one extension (`readme.md`, `README.rst`).
- `knowledge_home`: what a session must know goes in the `CLAUDE.md` of the directory it governs, or in a topic document that a
  `CLAUDE.md` names.
- `wrong_readme_reported`: a README found wrong is reported to the GM with the correction offered, not made.
- `tree_bounds`: the tree is the main checkout, each work tree under it, and any copy of this project elsewhere, known by its git
  directory or its origin. A README outside it passes: a scratch file, or a repository of its own.
- `destination_judged`: a command is judged by the files it writes. A README it only reads, copies from or holds as text (a sed
  script, a heredoc, a string in a program) passes.
- `unresolved_refused`: where the place a command writes cannot be told before it runs, a README standing there in a write
  position (in a shell command: a redirect, `sed -i`, `tee`, the second word of a `cp` or `mv`; `why.md` has the rest) is refused.
  Name the place outright and run it again.
- `script_judged_after`: a README of the tree that a command left changed, or committed, is told after it, where it started a script or
  wrote files it does not name. Undo what the command wrote, by the commands the message gives.
- `gm_delegated_escape`: `README_OK`, only for an edit the GM handed over in his own words, or to undo what `script_judged_after` told of:
  `<command>  # README_OK: <his words>`. A file tool has no place for it, so make that edit from the shell.

Kept by hand, cited nowhere: `wrong_readme_reported`, by whoever finds the README wrong.
