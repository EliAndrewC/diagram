A Makefile recipe comment never runs what it names

- `comment_runs_nothing`: an Edit or Write is refused where its new text puts an unescaped backtick, `$$(` or `$${` inside a
  `: "..."` recipe comment (a tab, an optional `@`, `: "`) of any Makefile, a path ending `/Makefile` or `.mk`, scratch included.
  Write the name bare, escape it (`` \` ``, `\$$(`), or put the comment in single quotes.
- `no_escape`: that refusal comes before any marker or permit is read, and nothing opens it.
- `safe_forms_pass`: an escaped form, a single-quoted comment, a `#` comment and a recipe command (`@echo "$$(date)"`) pass.
- `tree_scanned`: a test reads every tracked Makefile with the guard's own detector and fails on a comment that would run, whatever
  route it came by. Its mending is the same as the refusal's.
