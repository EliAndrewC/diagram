## 2026-08-24: a guard file's edit asked for its reason (feature 127, FR-013)

- **Weighed**: forbidding an edit of a guard, asking its reason, or leaving it unasked. A silent weakening was the one bypass left that
  did not announce itself, and a session holding a shell cannot be stopped.
- **Taken**: the reason, `reason_stated`, over the Makefile, the hook scripts and the hook configuration, `files_held`. A guard's own
  suite is free, since that is how a guard is maintained.
- **Rejected**: forbidding the edit, because editing a guard is legitimate and that feature did it constantly. The agent files
  (`.claude/agents/*.md`) on the list: unrequested, no expensive run starts from one, and a prompt would obstruct the
  project's own procedure for improving reviewers.
- **Reopens**: a guard found weakened by an edit no reason was given for.

## 2026-08-25: the switches' setting file joins (feature 132, FR-016)

- **Weighed**: whether a hand edit of the switches is flagged as an edit of a guard is.
- **Taken**: it is, under `files_held`: the file decides what the guarded targets refuse, so its edit should be a change someone
  reviews.

## 2026-08-30: a Read says it first (feature 164, FR-005)

- **Weighed**: the refusal alone, or the lesson given when the file is opened, the refusal staying behind it.
- **Taken**: the lesson at the Read, `told_on_read`: 28 of the guard's 29 recorded refusals, of 2026-08-24 to 2026-08-30, were
  followed by the same edit with the marker.
- **Reopens**: refusals for want of a reason past 25 per 100 of the last 1,000 landed tasks, a bound that takes each as a task of its
  own (a GUESS; the 2026-12-24 entry has the count).

## 2026-09-08: the roster of rolled maps joins (feature 217, FR-004)

- **Weighed**: whether `tests/rolls.py`, which decides what the gate rolls, is held as the Makefile is.
- **Taken**: it is, on both routes, `files_held` and `shell_route`, its Read naming the
  doctrine that the gate rolls only what its coverage floor needs.

## 2026-10-18: the reason given outside the file (feature 170 amendment 1, FR-006)

- **Weighed**: where the reason may be written: in the edit, or outside the file. The GM asked for the Makefile's unneeded and outdated
  comments to go, and approved the change as an amendment (feature 170, `request.md`).
- **Taken**: `make guard-edit`, `permit_an_hour`, for every guard file; and for the root Makefile nothing else,
  `makefile_permit_only`, a test holding it at no marker so that the shell route is caught too. The file stood at 2,452 lines, 1,142
  after the cleanup.
- **Rejected**: the permit alone for every guard file: the others' comments are their code's documentation, and the request was the
  Makefile.
- **Reopens**: a guard edited under a permit given for another change to the same file.

## 2026-10-28: the work budgets join (feature 443 T03, D6)

- **Weighed**: who may write the table of work budgets.
- **Taken**: the budget targets, `budget_by_its_targets`: a first budget needs a review's verdict and a change the GM's words, checked
  against his messages. Any other edit needs the marker, the table being on the list of `files_held`.

## 2026-11-19: a shell write read on the same list (449 T227)

- **Weighed**: patterns over the command's text, or the command's write targets worked out and looked up. The patterns missed 87 of
  156 pairs of a write form and a held file, measured 2026-11-19.
- **Taken**: the targets, following the command's own `cd`s, `shell_route`, with the patterns kept for what that reading cannot see. A
  name fed through `xargs`, and a target in a variable the command does not set, stay unseen, since the command is read before it runs.

## 2026-11-19: the guards' own sources join (449 T229, `ask:449-guard-sources-held`)

- **Weighed**: holding the guards' sources, a part of them, or none. The port had moved what a guard refuses out of the held scripts
  and the list had not followed, so an ordinary edit could weaken a guard.
- **Taken**: `files_held` gains the sources, the crate's manifest and the dispatcher script. The data files the guards
  read are held too, going past the ruling's letter to serve its reason. The cost was judged affordable: about 8 of the 200 events
  counted were edits of such sources, against 36 of the Makefile.
- **Rejected**: the suites and the guards' test files: they decide nothing a guard refuses, and were 18 of the 200.

## 2026-11-19: the refusal names the budgets' own writer (449 T225)

- **Weighed**: the refusal of an edit of the work budgets sent the reader to `make guard-edit`, which refuses that file.
- **Taken**: it names `make budget-change` instead, `budget_by_its_targets`.

## 2026-11-21: a name in scratch is no guard file (451 T87)

- **Weighed**: the name alone, which refused builders' fixtures and preview copies: 110 of the shell route's 745 refusals and 11 of this
  guard's 180 named a file under `/tmp` alone, measured 2026-11-21.
- **Taken**: `scratch_free`, with every other place still read by name, and a scratch worktree of a project repository held: 43 of those
  110 wrote into one.
- **Rejected**: a list of the project's roots as the only places held: a path the shell computes is read as `/Makefile`, in no root, so
  such a write of a real guard file would pass, and `~/.claude/settings.json` would go free.

## 2026-11-23: the hook launcher joins (451 T169)

- **Weighed**: the hook entries' long commands, echoed with every hook message, against a short launcher script that chooses the
  dispatcher.
- **Taken**: the launcher, `scripts/hooks/l7r-hook`, on the list of `files_held`, since it now holds what the settings file's commands held.

## 2026-12-01: the permit and the reminder follow the scratch rule (467 T04, 467 T07)

- **Weighed**: a permit for a file in no repository was written into the shell's own directory, where nothing reads it; and a Read of a
  scratch copy said its edit would be refused, which it is not.
- **Taken**: that permit is refused with what to do instead, `permit_an_hour`; a scratch copy's Read is told nothing, `told_on_read`.
- **Rejected**: a store elsewhere for such a permit: the reader finds no git directory for the file either, so it would never take
  effect.

## 2026-12-01: one list of names (467 T23)

- **Weighed**: a second copy of the list in the builder's hand-in, which could not read the guard's crate, or one list both read. The copy
  had drifted: it freed a guard source the guard holds.
- **Taken**: one list, `files_held`, the guard's reading kept, since the guard is what an edit meets.

## 2026-12-09: the permit and the reminder read the same list (477 T307)

- **Weighed**: the permit and the Read reminder had patterns of their own, and these fell behind when the switches' file moved: the
  refusal named a permit that was then refused.
- **Taken**: both read the one list, `permit_an_hour` and `told_on_read`. The work budgets stay out of both, as their refusal names their
  own targets. A `Makefile` below the root may have a permit but is told nothing at a Read, the root's text being wrong for it.

## 2026-12-24: where the code falls short of the decision (519 T55)

- **Weighed**: changing a rule to what the code does, or keeping it as decided and filing the difference.
- **Taken**: the rules kept. Filed: 519 T63, a marker already in the replaced text passing for a new reason (`reason_stated`); 519 T65, no
  check holding the root Makefile at no marker since 449 T78 deleted the one there was (`makefile_permit_only`); 519 T64, the
  hand-in's own refusal of a changed guard file with no reason, which no decision records, and the texts that say the work
  budgets take no marker (`budget_by_its_targets`).
- **Measurements**: the guard's firings of 2026-12-10 to 2026-12-23, against the 1,444 tasks landed.
  - `measurements/results/2026-12-24T03-29-54Z/`: 224 refusals for want of a reason, 176 followed by the edit with its reason within the hour; 1,026
    edits on a permit and 555 on a marker; 459 Reads told, but only 36 of the refusals had one of the same file in the 24 hours before.
