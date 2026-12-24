## The rule and its guard (2026-08-24, commit 083fa70193)

- **Weighed**: a README that a session may write like any file, or none at all; and a rule in words, or a hook that refuses.
- **Taken**: none at all, on the GM's words of that day (`docs/gm-rulings/part-12.md`, "A README is written by a human, for a human"):
  `readme_refused`, `knowledge_home` and `wrong_readme_reported`, the first held by a hook. `why.md` has the reasons.
- **Rejected**: an escape. Whatever a session would put in a README belongs where a session reads, so no case for one was seen.
- **Reopens**: a README loaded into a session's context as a `CLAUDE.md` is.

## One escape, for an edit the GM hands over (2026-09-06, commit 723ecc63a7)

- **Weighed**: the guard kept with no way past it, or one opened, once the GM had told a session to update the link table of the
  research README. That instruction stands in the commit's change to the guard's header; no feature, task or rulings entry records it.
- **Taken**: `gm_delegated_escape`, with a reason naming his authorization and each use recorded.
- **Rejected**: no way past it, which would have refused an edit the GM himself asked for.
- **Reopens**: `README_OK` used, in the span of the last 50 landed tasks, more than once: over 2% of tasks, each use taken as a task
  of its own, a bound from above since the log names no task (a GUESS).

## Where a command writes, not what it names (451 T67)

- **Weighed**: a pattern over the whole text of a command, as the guard had, or the files the command writes; and, for a copy of the
  project outside the main checkout, its path or what its directory is.
- **Taken**: `destination_judged`, `tree_bounds` and `unresolved_refused`; `why.md` has the reasons. The pattern stays only for a place
  that cannot be told. Of 21 refusals logged from 2026-08-31 to 2026-11-21, 6 were a README written in the tree, and all 6 were still
  refused; 10 only held the name, and those passed.
- **Rejected**: the pattern alone, which refused a copy to `/tmp/t58/readme.keep` and let `rm docs/README.md` through. The path alone,
  since builders write in work trees under `/tmp`. Every README refused in a command that makes a work tree, the first draft: over the
  486 commands naming a README in the transcripts then kept, it refused 2 good ones, scratch clones of another repository.
- **Reopens**: a refusal of a command that writes no README in the tree.

## A string that holds a quoted string is text (451 T75, built in 451 T67)

- **Weighed**: every one-line string of a Python program read as a possible path, or the ones that hold a quoted string left out.
- **Taken**: the second, under `destination_judged`, as a triple-quoted string already was.
- **Rejected**: the first: it refused a program that wrote a test whose text writes a README.

## A variable nothing sets (451 T79)

- **Weighed**: a name that no part of the command assigns read as unknown, or as empty.
- **Taken**: empty, as the shell reads it, so `unresolved_refused` keeps to a name read from input and its like.
- **Rejected**: unknown, which called a place unresolved where the shell has a plain answer.

## The two homes of a session's knowledge, written here (496 T11)

- **Weighed**: `knowledge_home` and `wrong_readme_reported` left to the document that held them, which feature 496 was retiring, or
  written into this decision.
- **Taken**: written here, each kept as it stood; what the guard refuses did not change.
- **Rejected**: leaving them there, since this decision gave the reason for the rule and did not say where the knowledge goes or what
  to do with a README found wrong.

## What git and a notebook still let through (523 T87)

- **Weighed**: `readme_refused` stated as the guard acts, which lets a README through when git removes or renames it or when a notebook
  carries the name, or as it was decided, which covers any removal and the file a file tool names.
- **Taken**: as it was decided. `why.md` names the two gaps as faults of the guard, and 524 T43 is filed to close them.
- **Rejected**: the guard's reading as the rule: no ruling chose it.
- **Measurements**:
  - 2026-12-24T15-25-03Z: no README tracked in the tree; 5 refusals kept in the log, each a README of the tree; no use of the escape;
    the two gaps shown on the built guard.
