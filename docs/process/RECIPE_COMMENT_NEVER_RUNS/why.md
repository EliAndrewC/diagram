A `: "..."` recipe comment is a shell command, the no-op with a double-quoted string, so a target named in backticks inside it is
run. One such comment in `test-full` named `make test-full`: the target ran itself 914 levels deep, until the container hit its
2,048-process limit and every session's forks failed. The Makefile had met the same hazard twice before, each time mended in
place with a comment left behind, so the rule is held by a guard and not by a note.

`comment_runs_nothing` refuses at the edit, because that is the one place that sees a Makefile's new text before it can run: a check
inside the gate runs only in a target that includes it, and the recursion began from a bare `make test-full`. It reads any
Makefile, since the shell treats each alike. It stops at these places:

- It judges the text the edit adds, not the file it leaves. An Edit that puts a backtick into the middle of a comment, its new text
  holding no `: "` line, passes the guard and is `tree_scanned`'s to catch.
- A write from a shell is not read here. `GUARD_EDIT_STATES_REASON` and `EVERYTHING_RUNS_THROUGH_MAKE` say which of those are refused.
- `$${` is refused with `$$(`, though a plain `$${HOME}` runs no command; no source explains why it was included.
- A fault of the code: a comment whose string closes on a later line is not seen, by the guard or by the scan, though the rule
  covers it.

`no_escape`: that the string runs is a fact of the shell, not a policy, so no reason given for the edit could make it safe. Every
comment can be written in a safe form, so correct work never needs a way past.

`safe_forms_pass` draws the line where the shell does: an escaped backtick and a single-quoted string are literal to it, and a `#`
line above a target never reaches it. A command in a recipe is meant to run, so what it substitutes is its author's business.

`tree_scanned` is the backstop for the routes the guard never sees, a merge or a scripted sweep. It shares the guard's detector so
that the two cannot disagree on what a hazard is. It reads tracked Makefiles alone, since a stale worktree's copy inside the
checkout is no part of the repository. A fault of the code: it lists files named `Makefile` and no `.mk`, which the guard does hold.
