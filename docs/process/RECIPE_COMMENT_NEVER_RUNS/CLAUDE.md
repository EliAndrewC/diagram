A Makefile recipe comment never runs what it names

- `comment_runs_nothing`: an Edit or Write is refused where it leaves an unescaped backtick, `$$(` or `$${` inside a `: "..."`
  recipe comment, wherever in its recipe the comment stands (behind make's prefixes, after a `;` or `&&`), on whichever line
  its string closes and whether or not its new text holds the `: "`, of any Makefile, a path ending
  `/Makefile` or `.mk`, scratch included.
  Write the name bare, escape it (`` \` ``, `\$$(`), or put the comment in single quotes.
- `shell_write_read`: a shell command naming a Makefile and spelling such a comment is refused before it runs, and one that left such a
  comment in a Makefile is told after it, whatever reason or permit it has.
- `no_escape`: that refusal comes before any marker or permit is read, and nothing opens it.
- `safe_forms_pass`: an escaped form, a single-quoted comment, a `#` comment and a recipe command (`@echo "$$(date)"`) pass.
- `tree_scanned`: a test reads every tracked Makefile, `.mk` files too, with the guard's own detector and fails on a comment that would run, whatever
  route it came by. It has no escape either; mend the comment as for the refusal.
