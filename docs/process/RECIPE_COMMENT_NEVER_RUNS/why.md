A `: "..."` recipe comment is a shell command, the no-op with a double-quoted string, so a target named in backticks inside it is
run. One such comment in `test-full` named `make test-full`: the target ran itself 914 levels deep, until the container hit its
2,048-process limit and every session's forks failed. The Makefile had met the same hazard twice before, each time mended in
place with a comment left behind, so the rule is held by a guard and not by a note.

`comment_runs_nothing` refuses at the edit, because that is the one place that sees a Makefile's new text before it can run. It
reads any Makefile, since the shell treats each alike. It stops at these places:

- An Edit is judged by the file it leaves, since its new text can be a fragment inside a comment that opens outside it. A comment
  that would run already, and that the Edit does not change, does not refuse it: the way to mend the file stays open.
- A write from a shell is read by `shell_write_read`, since a builder writes its own tree's Makefile so. The command's words are read
  before it runs. A script file's are not, so the file it leaves is read after it: a recipe run by that same script has run by then.
- A comment in a make variable's value (`X = true; : "..."`) is not read, though a recipe that uses the variable runs it: the line
  does not say whether a recipe does.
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
