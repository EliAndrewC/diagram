A `: "..."` recipe comment is a shell command, the no-op with a double-quoted string, so a target named in backticks inside it is
run. One such comment in `test-full` named `make test-full`: the target ran itself 914 levels deep, until the container hit its
2,048-process limit and every session's forks failed. The Makefile had met the same hazard twice before, each time mended in
place with a comment left behind, so the rule is held by a guard and not by a note.

`comment_runs_nothing` refuses at the edit, because that is the one place that sees a Makefile's new text before it can run. It
reads any Makefile, since the shell treats each alike. It stops at these places:

- A fault of the code: an Edit whose new text is a fragment inside an existing comment, holding no `: "` line, passes the guard,
  though the rule covers it; `tree_scanned` sees it only when the test next runs.
- A write from a shell is not read here: the rule reads the Edit and Write tools alone, and no source explains why.
  `GUARD_EDIT_STATES_REASON` and `EVERYTHING_RUNS_THROUGH_MAKE` say which of those writes are refused.
- A fault of the code: only a `: "` that opens a line, after a tab and an optional `@`, is read, by the guard and by the scan; one
  behind make's `-` or `+` prefix, or after `;` or `&&`, is not seen, though the rule covers it.
- `$${` is refused with `$$(`, though a plain `$${HOME}` runs no command; no source explains why it was included.
- A string its command never closes is let through: the shell reads it as a syntax error and runs none of it. Where the edit's new
  text ends inside the string, it is read as far as it goes, since the closing quote may stand in the file.

`no_escape`: that the string runs is a fact of the shell, not a policy, and every comment can be written in a safe form, so
correct work never needs a way past.

`safe_forms_pass` draws the line where the shell does: an escaped backtick and a single-quoted string are literal to it, and a `#`
line above a target never reaches it. A command in a recipe is meant to run, so what it substitutes is its author's business.

`tree_scanned` is the backstop for the routes the guard never sees, a merge or a scripted sweep. It shares the guard's detector so
that the two cannot disagree on what a hazard is. It reads tracked Makefiles alone, the ones the repository
holds, by the same names as the guard: `Makefile` and `.mk`.
