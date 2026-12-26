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
- **Reopens**: the file no longer deciding what a guarded target refuses.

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
- **Reopens**: the roster no longer deciding what the gate rolls.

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

- **Weighed**: who may write the table of work budgets; and what the refusal of its edit names, the general permit, which is refused
  for that file, or the budgets' own targets.
- **Taken**: the budget targets, `budget_by_its_targets`: a first budget needs a review's verdict and a change the GM's words, checked
  against his messages. Any other edit needs the marker, the table being on the list of `files_held`. The refusal names
  `make budget-change` (since 2026-11-19, 449 T225).
- **Reopens**: a figure of the table changed by hand under a marker.

## 2026-11-19: a shell write read on the same list (449 T227)

- **Weighed**: patterns over the command's text, or the command's write targets worked out and looked up. The patterns had
  let `scripts/gates/review-gate.sh` and its suite be rewritten through a shell heredoc with no refusal, so an edit with no permit
  would have passed the same way.
- **Taken**: the targets, following the command's own `cd`s, `shell_route`, with the patterns kept for what that reading cannot see.
- **Reopens**: a guard file written from a shell in a form the reading does not see.

## 2026-11-19: the guards' own sources join (449 T229, `ask:449-guard-sources-held`)

- **Weighed**: holding the guards' sources, a part of them, or none. The port had moved what a guard refuses out of the held scripts
  and the list had not followed, so an ordinary edit could weaken a guard.
- **Taken**: `files_held` gains the sources, the crate's manifest and the dispatcher script. The data files the guards
  read are held too, going past the ruling's letter to serve its reason. The cost was judged affordable: about 8 of the 200 events
  counted were edits of such sources, against 36 of the Makefile.
- **Rejected**: the suites and the guards' test files: they decide nothing a guard refuses, and were 18 of the 200.
- **Reopens**: what a guard refuses moved again to a file the list does not name.

## 2026-11-21: a name in scratch is no guard file (451 T87)

- **Weighed**: the name alone, which refused builders' fixtures and preview copies: 110 of the shell route's 745 logged refusals
  of a guard file's write, and 11 of this guard's 180, were of a guard file's name under `/tmp` alone, measured 2026-11-21 on the
  guard log (451 T87's plan section, item 4: `specs/451-time-retro-and-efficiency/archive/plan-done/018-T83-T105.md`).
- **Taken**: `scratch_free`, with every other place still read by name, and a scratch worktree of a project repository held: 43 of
  those 110 refused commands wrote into one (the same item).
- **Rejected**: a list of the project's roots as the only places held: a path the shell computes is read as `/Makefile`, in no root, so
  such a write of a real guard file would pass, and `~/.claude/settings.json` would go free.
- **Reopens**: a guard weakened through a path the scratch rule freed.

## 2026-11-21: a command naming `CDPATH` or `worktree add` still read by name (451 T87, commit 036703ef21)

- **Weighed**: freeing scratch for every shell command, as T87's first fix did: a `cd` that a `CDPATH` carried from `/tmp/q` into a
  project tree let a write of that tree's `Makefile` through, since the shell walk placed it in scratch, measured 2026-11-21.
  `CDPATH` stood in none of 9,646 recorded Bash commands (T87's plan section, "Found and left?":
  `specs/451-time-retro-and-efficiency/archive/plan-done/018-T83-T105.md`).
- **Taken**: such a command is judged by the names alone, scratch included (`shell_route`): the walk did not read a `CDPATH`, so its
  `cd` could "carry a write out of scratch", and a `worktree add` "makes a project's worktree in scratch before any pointer shows
  it" (the same section). 467 T10 (2026-12-01, commit bca9d10f30) taught the walk to read a `CDPATH` where the disk shows the
  directory, and left this reading by name as it was.
- **Reopens**: a fixture written in scratch by such a command found refused in the guard log.

## 2026-11-23: the hook launcher joins (451 T169)

- **Weighed**: the hook entries' long commands, echoed with every hook message, against a short launcher script that chooses the
  dispatcher.
- **Taken**: the launcher, `scripts/hooks/l7r-hook`, on the list of `files_held`, since it now holds what the settings file's commands held.
- **Reopens**: the launcher no longer choosing the dispatcher.

## 2026-12-01: the permit and the reminder follow the scratch rule (467 T04, 467 T07)

- **Weighed**: a permit for a file in no repository was written into the shell's own directory, where nothing reads it; and a Read of a
  scratch copy said its edit would be refused, which it is not.
- **Taken**: that permit is refused with what to do instead, `permit_an_hour`; a scratch copy's Read is told nothing, `told_on_read`.
- **Rejected**: a store elsewhere for such a permit: the reader finds no git directory for the file either, so it would never take
  effect.
- **Reopens**: the reader finding a permit for a file in no repository.

## 2026-12-01: one list of names (467 T23)

- **Weighed**: a second copy of the list in the builder's hand-in, which could not read the guard's crate, or one list both read. A
  guard file added to one list would be missed by the other.
- **Taken**: one list, `files_held`, the guard's reading kept, since the guard is what an edit meets.
- **Reopens**: a guard file the hand-in and the guard read differently.

## 2026-12-09: the permit and the reminder read the same list (477 T307)

- **Weighed**: the permit and the Read reminder had patterns of their own, and these fell behind when the switches' file moved: the
  refusal named a permit that was then refused.
- **Taken**: both read the one list, `permit_an_hour`, the work budgets left out of both and a `Makefile` below the root out of
  the reminder: see `told_on_read` and `budget_by_its_targets`. The two exemptions from the reminder stood before, and 477 T307
  kept them (its commit, e0fc3ebb53).
- **Reopens**: a refusal naming a permit that is then refused.

## 2026-12-19: every crate under `rust/guard/` held (451 T58, 494 T40, 494 T41)

- **Weighed**: the list left at the paths it named, or following the guards' files as their crate was split. The list matched only
  the old paths, so each split of 494 alone would have freed the guard files it moved (decision 3 of each task's plan section:
  `specs/494-lane-builder-followups-5/archive/plan-done/004-T40-T40.md` and
  `specs/494-lane-builder-followups-5/archive/plan-done/030-T41-T41.md`).
- **Taken**: the list follows the files, `files_held`: `rust/guard/shared/` and its manifest with 451 T58 (2026-11-21), each crate
  under `rust/guard/shared/` with 494 T40 (2026-12-18), and every crate under `rust/guard/` with 494 T41. The old path stays held,
  and the test files stay free.
- **Reopens**: a guard's source moved to a path the list does not match.

## 2026-12-24: where the code falls short of the decision (519 T55)

- **Weighed**: changing a rule to what the code does, or keeping it as decided and filing the difference.
- **Taken**: the rules kept. Filed: 519 T63, a marker already in the replaced text passing for a new reason (`reason_stated`); 519 T65, no
  check holding the root Makefile at no marker since 449 T78 deleted the one there was (`makefile_permit_only`); 519 T64, the
  hand-in's own refusal of a changed guard file with no reason, which no decision records, and the texts that say the work
  budgets take no marker (`budget_by_its_targets`); and 522 T25, a Read of a `Makefile` below the root or of the work budgets
  saying nothing of what an edit needs (`told_on_read`).
- **Reopens**: one of the filed tasks closed by changing the rule and not the code.
- **Measurements**: the guard's firings of 2026-12-10 to 2026-12-23, against the 1,444 tasks landed.
  - `measurements/results/2026-12-24T03-29-54Z/`: 224 refusals for want of a reason, 176 followed by the edit with its reason within the hour; 1,026
    edits on a permit and 555 on a marker; 459 Reads told, but only 36 of the refusals had one of the same file in the 24 hours before.

## Where the code and the text disagreed at the close-out (519 T55, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `budget_text` in `guard_file_hooks.rs` (519 T64): the refusal says the file is written "only by the budget targets - not by an edit", but `judge` passes an edit of it that carries the marker and a reason, and why.md says the refusal is wrong here. `judge` in `guard_file_hooks.rs` (519 T63): `body.contains(TOKEN)` takes any marker in the new text, so one that already stood in the replaced text passes as this edit's reason, as why.md admits. `The conversion's rule sites: found, cited, noted` in `conversion-sites.md` (522 T19): the pitfall's list of guard files reads as whole but names only the root Makefile and leaves out scripts/hooks/l7r-guard.sh, scripts/hooks/l7r-hook, switches.json, work-budget.json and the other crates under rust/guard/. `cli` in `guard_file_hooks.rs` (522 T21): for work-budget.json `!grantable` prints "is not a guard file, so its edits need no permit", but the file is on the guard list and a plain edit of it is refused. `judge` in `make_only_hooks.rs` (522 T22): the `guard-edit-ok` branch passes any command with a reasoned trailing comment, the root Makefile's among them, and the `guard-write` refusal offers that comment with no exception for it.
- **Taken**: the text stands, decided before the conversion ("or the `GUARD_EDIT_OK` marker with a reason, the root Makefile taking only the permit"; "An edit of a guard file states its reason first"; "any `Makefile`, `scripts/**/*-hooks.sh`, `.claude/settings.json`, `tests/rolls.py`, `docs/settings/switches.json`, `docs/settings/work-budget.json`"; "The guard files (`held`, read by `make_only_hooks.rs` for the shell route too): any `Makefile`, ... `docs/settings/work-budget.json`"; "the ROOT MAKEFILE takes only that"), and the code is to follow, filed as 519 T64, 519 T63, 522 T19, 522 T21, 522 T22.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session with a table edit no budget target makes is told that no edit passes, though the marker would; a wrong write passes: an edit around an old marker weakens a guard with no reason of its own, and the log records the old one; a converter citing a site in an unlisted guard file makes a plain write and is refused once; a session that asks for a permit is told to edit freely, then is refused at the edit; a wrong write passes: a shell write of the root Makefile goes through on `# GUARD_EDIT_OK: <reason>` with no permit, and can put markers in the file that no check finds.
- **Reopens**: a budget figure is found changed by a marker edit without the GM's words, so that telling sessions of the marker for this file did the harm (519 T64); edits that kept an old marker are read back from the guard log and the old marker's reason is found to be the true reason for each new edit (519 T63); a file in the old list, such as `scripts/hooks/l7r-hook` or a Makefile below the root, is found to take a citation line by a plain write with no refusal (522 T19); work-budget.json leaves the guard list, so that a plain edit of it with no reason is meant to pass (522 T21); a needed root Makefile change is found that only a shell command can make, so that the permit followed by the Edit tool cannot carry it (522 T22).

## 2026-12-24: a marker that already stood is no new reason (519 T63)

- **Weighed**: counting markers, as the root Makefile's rule does, against comparing their words.
- **Taken**: the words (`reason_stated`). A marker the replaced text held word for word is passed over, for a Write against the file on
  disk; one added or reworded is the edit's own reason, and is the one logged. By a count alone, a session that put its own reason
  in an old marker's place would be refused for giving none.
- **Reopens**: an edit logged under a marker whose words changed without giving a reason for that edit.

## 2026-12-24: the shell route holds the root Makefile to its permit (522 T22)

- **Weighed**: refusing every commented command that names the root Makefile, or only one whose write the guard places on that file.
- **Taken**: the second, `makefile_permit_only`: `make_only_hooks.rs` refuses such a write with the comment or
  without, a live permit or none, and names `make guard-edit` and the Edit tool. A Makefile below the root keeps the comment.
- **Rejected**: the first: the comment is also the way past a refusal that fired on correct work, and a command that only reads or
  mentions the file would have had none.
- **Reopens**: a root Makefile write the guard cannot place found passing on the comment; or a needed change of the file that only a
  shell command can make.

## 2026-12-25: the files the Makefile includes are held as it is (S1813)

- **Weighed**: when the root Makefile's targets moved into `scripts/make/*.mk`, holding those files by the permit, or leaving them to
  the marker or free, as other files are.
- **Taken**: the permit, for the edit and the shell write alike (`files_held`, `makefile_permit_only`): the recipes held before the move
  are the same recipes after it.
- **Rejected**: leaving them free, or to the marker: the move alone would have put every recipe outside the rule.
- **Reopens**: a needed change of one of these files that the permit and the Edit tool cannot make.

## 2026-12-26: the scratch kept in the git directory (S1208)

- **Weighed**: `/tmp/l7r-check` and `/tmp/l7r-pass` became links into `.git/l7r-tmp-kept`, so a copy of a guard file in a check bundle
  resolves to a path in the project tree, and its edit would have been refused.
- **Taken**: `scratch_free` reads that folder as scratch; a worktree of a project repository in it stays held.
- **Rejected**: judging by the path as written, since a scratch link into a tree would then free that tree's guards.
- **Reopens**: a guard file that lives in that folder.

## 2026-12-26: a test reads the Makefile and its pieces for a marker (S1296)

- **Weighed**: a further attempt after feature 170 amendment 1 and 522 T22, not enough because the first was a Python test that 449 T78
  deleted with none put in its place, and the second refuses only a shell write the guard can place on the file.
- **Taken**: a test of the guard's own suite reads the root Makefile and each `scripts/make/*.mk`, and fails naming the line of a marker
  (`makefile_permit_only`). The rule is unchanged.
- **Reopens**: a marker found in one of these files on `develop`.

## 2026-12-26: a guard file named in the data a program writes elsewhere (S1330)

- **Weighed**: a further attempt after 451 T75, 451 T118, 467 T11, 467 T17 and 470 T23, not enough because each named one use of a
  literal that is a read, or blanked text that only quotes a path; a path in a tuple or a directory joined into data was neither. One
  more such use, or asking where the program's writes land.
- **Taken**: the second, `shell_route`: where every write goes to a path the program spells, and none is a guard file, its other strings
  are data. Three writes of a decision's `ident.json` were refused on 2026-12-24; of 30 refused commands judged again, those 3 pass.
- **Rejected**: one more use: the list of uses has no end. A program with any write the reader cannot place is refused as before (one through its
  own function: S2056).
- **Reopens**: a guard file written by a Python program that this reading let through.

## 2026-12-26: a script judged by what it changed (S1399)

- **Weighed**: a further attempt after 449 T227, 451 T87 and 522 T22, not enough because each read the command's words or a Python program's
  text for the file written, and a path built in two steps is in neither. On 2026-12-24 a script of 491 T56 wrote
  `rust/guard/shared/held_git` through `H=R+'guard/shared/held_git/src/'`, and nothing was said; with the root spelled whole, the same task's
  next script was refused. One more form read, or the trees looked at after the command.
- **Taken**: the second, `script_judged_after`: a command that starts a script leaves a mark of how each tree it names stands, and git is
  asked afterwards which guard files changed. The shell route stays before it, since it stops the write.
- **Rejected**: one more form: a shell or Perl script file is not read at all, and the ways to build a path have no end. Putting the file
  back: the edit is most often right, and only its reason is missing.
- **Reopens**: a guard file changed by a script and not told: one in a tree that neither the command nor its script names, or one written
  after the call moved to the background; or a file told of that another writer changed, such as `make format` in the same command or
  another builder in a tree the script names.
