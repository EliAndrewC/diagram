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
- **Taken**: `comment_runs_nothing` and `tree_scanned` stay as 212 T10 decided them; the code is at fault, filed as 524 T44.
- **Rejected**: narrowing the rules: no ruling changed them, and such a comment runs as any other does.
- **Reopens**: 524 T44 finding that a form cannot be read without refusing a safe comment.
- **Measurements**:
  - `measurements/results/2026-12-24T15-28-16Z`: no refusal in the 7,726 firings of the guard from 2026-11-24 to 2026-12-23; the one
    tracked Makefile holds 43 double-quoted recipe comments, none that would run and none closing on a later line.
