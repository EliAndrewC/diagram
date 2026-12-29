## 2026-09-07: refused at the edit, with no escape (212 T10)

- **Weighed**: the ruling recorded in 212's `request.md`, that a note saying not to do it again does not reliably prevent it, against
  three incidents that had each ended in a note (212 research R4, features 185, 188 and 207). Where to check: at the edit, in a phase of
  the gate, or both. Whether the guard's marker opens it.
- **Taken**: `comment_runs_nothing` at the edit, `no_escape`, `safe_forms_pass`, and `tree_scanned` behind them; their reasons are in
  `why.md`. 212 FR-010 names `$${` beside the `$$(` of the request.
- **Rejected**: a reworded line and a note, as 207 D13 had left it: the third note for one hazard. A gate phase alone: it runs only
  inside a target that includes it, and the 207 recursion began from a bare `make test-full`. The marker as an escape: a reason
  cannot argue past what the shell does.
- **Reopens**: a recipe comment that ran a command by a route neither the guard nor the scan reads.

## 2026-10-13: the scan reads tracked Makefiles alone (383 T21)

- **Weighed**: the scan also read the Makefiles of stale agent worktrees under `.claude/worktrees/` (383 D20).
- **Taken**: `tree_scanned` lists its files from git.
- **Rejected**: reading every Makefile under the checkout: those copies are no part of the repository.
- **Reopens**: a Makefile that make runs from the project and git does not track.

## 2026-12-24: the rules as decided, two faults of the code filed (523 T88)

- **Weighed**: the guard and the scan miss a comment whose string closes on a later line, and the scan lists no `.mk`. Either the
  rules are narrowed to what the code reads, or the code is at fault.
- **Taken**: `comment_runs_nothing` stays as 212 T10 decided it and `tree_scanned` as 383 T21 left it; the code is at fault, filed
  as 524 T44.
- **Rejected**: narrowing the rules: no decision left out a comment closing on a later line or a `.mk`, and such a comment runs as any
  other does.
- **Reopens**: 524 T44 finding that a form cannot be read without refusing a safe comment.
- **Measurements**:
  - `measurements/results/2026-12-24T15-28-16Z`: no refusal in the 7,726 firings of the guard from 2026-11-24 to 2026-12-23; the one
    tracked Makefile holds 43 double-quoted recipe comments, none that would run and none closing on a later line.

## Where the code and the text disagreed at the close-out (523 T88, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `recipe_hazards` in `guard_file_hooks.rs` (524 T44): `text.split('\n')` with RECIPE_COMMENT needing its closing quote on the same line skips a comment whose string closes on a later line. `judge` in `guard_file_hooks.rs` (524 T87): `recipe_hazards(&body)` reads only `new_string`/`content`, so an Edit whose new text is a fragment inside an existing `: "..."` comment is not judged as part of it.
- **Taken**: the text stands, decided before the conversion ("A `: "..."` recipe comment in any Makefile holds no unescaped backtick or `$$(`"; "an edit adding one is refused before the marker escape"), and the code is to follow, filed as 524 T44, 524 T87.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: a `: "` comment continued by a backslash onto a second line, with a backticked target in it, is seen by neither the guard nor the tree scan, and runs; a wrong write passes: an Edit replacing `test-full` with a backticked `make test-full` mid-comment holds no `: "` line, so it is let through and can run before the tree scan sees it.
- **Reopens**: a `: "` comment continued by a backslash onto later lines is shown not to run a backticked name in it when make runs the recipe (524 T44); a fragment Edit is refused for a backtick that the finished Makefile holds outside any recipe comment, because the guard misplaced the fragment in the file (524 T87).

## 2026-12-24: a comment that does not open its line is covered, the code's miss filed (523 T88, format round 2)

- **Weighed**: 212 FR-010 describes the refused line as "a tab, an optional `@`, `: "`", which is what the code reads; the decision's text
  before the conversion covers "A `: "..."` recipe comment in any Makefile" and names no prefix or place in the recipe.
- **Taken**: the text decided before the conversion stands, as it did against the code in the entry above. A comment behind make's `-`
  or `+`, or after `;` or `&&`, is covered by `comment_runs_nothing` and `tree_scanned`; the code is at fault, filed as 524 T91.
- **Rejected**: FR-010's words as the limit of the rule: they describe the form of the line, and no source gives a reason to let the
  other places pass, where the shell runs the string just the same.
- **Reopens**: 524 T91 finding that a comment later in a command cannot be told from a quoted `: "` that is no comment.

## 2026-12-24: a comment is read to the line its string closes on, and the scan lists `.mk` (524 T44)

- **Weighed**: how far to read a comment that does not close on its own line: to the next quote wherever it stands, or through the
  command the shell is handed.
- **Taken**: `comment_runs_nothing` reads that command: the lines a backslash joins, or a whole recipe under
  `.ONESHELL`. `tree_scanned` lists `.mk` files. Both rules stand as decided; the code now follows them.
- **Rejected**: the next quote wherever it stands: past the end of a command it takes in the next one, and would refuse a substitution
  there that is meant to run.
- **Reopens**: a comment over several lines refused though nothing in it runs.

## 2026-12-25: a comment is found wherever in its recipe it stands (524 T91)

- **Weighed**: how to find a comment that does not open its line: a pattern for `: "` after a separator, or a walk of the command by
  the shell's quoting.
- **Taken**: the walk. `comment_runs_nothing` and `tree_scanned` read each `: "..."` that stands where the shell looks for a command:
  behind make's prefixes, after a separator, a word such as `then` or an assignment, inside `$$( )`, in a recipe on its target's own
  line, and on each line of a `define`, tabbed or not, since a recipe can use one whole. Both rules stand as decided; the code now follows them.
- **Rejected**: the pattern: it cannot tell a comment from `; : "` inside quotes or after a `#`, which `safe_forms_pass` lets through.
- **Reopens**: a quoted `: "` refused as a comment, or a comment that runs a command from a place the walk passes over.

## 2026-12-25: an Edit is judged by the file it leaves (524 T87)

- **Weighed**: how to judge an Edit whose new text is a fragment inside a comment: by the new text alone, by any backtick it adds to a
  recipe line, or by the file with the Edit made in it. And whether a comment that would run before the Edit refuses it.
- **Taken**: `comment_runs_nothing` makes the Edit on the file's text and reads the result, as the Edit tool would make it. A comment
  that stood word for word before the Edit is passed over; one the Edit changes and leaves running is refused, and so is a
  second copy of one that stood. The rule stands as decided; the code now follows it.
- **Rejected**: any backtick on a recipe line: it would refuse a command that is meant to run one. Refusing for a comment the Edit does
  not touch: no edit elsewhere in the file could then be made until that comment was mended.
- **Reopens**: an Edit refused for a comment it left as it was, or one let through though its comment then ran.

## 2026-12-29: a shell's write is read too (S2541)

- **Weighed**: a builder's shell may now write its own tree's Makefile (`GUARD_EDIT_STATES_REASON.builders_source_at_hand_in`), a route only `tree_scanned`
  read. The command read before it runs, the file read after it, or both.
- **Taken**: both, `shell_write_read`: a comment spelled in the command is refused before the same command can go on to run it; one a script file holds is
  told right after. Of 3,158 commands of a day that name a Makefile it refuses none.
- **Rejected**: the look after alone: `sed -i .. && make x` would have run it. A script's own text read beforehand: a program's words do not say which of them reach the file.
- **Reopens**: a recipe comment that ran in the command that wrote it; or a command refused that writes none.
