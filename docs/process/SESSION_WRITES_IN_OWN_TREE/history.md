## 2026-08-30: a write after a `cd` into the mirror is refused (169 FR-006)

- **Weighed**: two incidents that day, each a bare `cd` into the mirror followed by an edit and a commit, which none of the three
  guards then standing saw, since none sees a `git commit`. Whether this reopens the hook declined on 2026-08-17
  (`docs/process/worktrees/part-4.md`).
- **Taken**: a refusal of the write alone, now part of `landing_judged`; the 2026-08-17 decision stands beside it as `reads_unheld`.
- **Rejected**: holding a read-only `cd` or asking `git -C` of every git call: the declined hook again. A narrower hook, for two
  trees named in one command: it would have caught neither case seen.
- **Reopens**: for `reads_unheld`, a mechanism that catches a single-`cd` command whose section header names the other tree.

## 2026-08-30: the shell's directory is read too, and an escape owes a reason (170 FR-005)

- **Weighed**: the reported incident was a `cd` in one call and the write in the next, and a `cd` inside the project does persist
  from call to call, so a guard of the command's text alone let it through.
- **Taken**: the directory the hook's payload carries, kept in `landing_judged`; `escape_reasoned`, by that feature's rule for every
  guard.
- **Rejected**: a free warning on entering the mirror: it prevents nothing, and fires on a read.
- **Reopens**: a harness that resets the shell's directory between calls.

## 2026-09-07: judged by where the write lands, moved and not refused (204)

- **Weighed**: the GM's words in 204's `request.md`, asking that the `cd` be rewritten to the session's tree and the session told,
  not blocked. The census of 173 refusals (204 research R3): 146 with no `cd`, 2 the shape the guard was built for, and 16 escapes
  that each misread the cause.
- **Taken**: `landing_judged`, `write_moved` (D4), `unmovable_refused` (FR-005), `named_refused` (D2), `unknown_last_known` (D6) and
  `corpus_replayed` (FR-010), for the reasons in `why.md`; a Python `-c` program kept as a write (D5), the start of
  `program_judged`.
- **Rejected**: a context line on a write that lands elsewhere (204 D3), since a guard that speaks on correct work teaches
  sessions to skip what it says. A new log beside the guard log (204 D1): the guard log already lies on a host mount, and its
  entries can carry what the transcripts hold and the guard's own reasoning; one kept in source control would conflict on every
  push. A reader of transcripts (204 D1): they are pruned and expensive to read, and do not say why a guard
  decided. Repairing a shape that cannot be rebuilt exactly (204 FR-005): before a function definition the added `cd &&` would be
  a syntax error, and a `cd` into the mirror through a variable is not in the command's text to rewrite.
- **Reopens**: a rewrite that put a session's work in the wrong tree.

## 2026-11-20: a program that only reads is no write (451 T31, 451 T42)

- **Weighed**: 204's D5 held that calling every `-c` program a write cost nothing, which fails where no tree is found to move it to:
  a read was refused. A program run from stdin was judged by no guard.
- **Taken**: `program_judged`, by a list of known writers, for `-c` and stdin alike.
- **Rejected**: keeping D5 whole, which refuses a read.
- **Reopens**: a program that wrote the mirror and was passed as a read.

## 2026-11-21: which git forms write (451 T33, 451 T50)

- **Weighed**: twelve git subcommands read as no write; T33's first reading of them had four mistakes and was dropped.
- **Taken**: `git_forms_read`, from 62 forms run in a scratch repository and compared.
- **Rejected**: counting every form of the twelve: most write `.git` alone or nothing.
- **Reopens**: a git form that changed the mirror's files and passed.

## 2026-11-21: one rule for a place the walk cannot settle (451 T79, 451 T83)

- **Weighed**: a `cp`'s unknown place was read toward the mirror and a git form's was not placed at all. Three arms for an unknown
  word: never the mirror's, always by the last known place, or resolved first and only then by the last known place.
- **Taken**: the third, `text_resolved` before `unknown_last_known`, the same for every tool; and `quoted_word_whole`. Over 59,116
  recorded commands it passed 30 the guard had refused, each a scratch write, and refused 2 it had passed, each a Python program
  writing scratch through `sys.argv` in a loop.
- **Rejected**: both, by the measurements in 451 T79's plan section
  (`specs/451-time-retro-and-efficiency/archive/plan-done/012-T78-T85.md`): never the mirror's, which passed the plan review's
  five probes, each a write of the mirror; always the last known place, which kept 13 of the corpus's scratch writes refused.
- **Reopens**: a write of the mirror that passed through a variable.

## 2026-11-22: the last value in straight-line code, and `sys.argv` (451 T89, 451 T91)

- **Weighed**: `text_resolved` judged a name assigned twice at both values, and past 64 values read it as unknown; `program_judged`
  placed a write through `sys.argv[N]` where the shell stands. Each refused scratch writes.
- **Taken**: in straight-line code a read takes the last value before it; a lone loop is read up to `MAX_VALUES`, 128, a convention,
  and a product of names keeps `MAX_BINDINGS`, 64 (T91's D-b); `sys.argv[N]` is the command's N-th word.
- **Rejected**: the straight-line reading after `&&` or a branch, where the assignment may not have run; 256 values, for its cost.
  The old text of this decision said 256, against T91's own D-b.
- **Reopens**: a loop past 128 values met in real work.

## 2026-12-01: the walk reads more of what bash does (451 T295, 451 T306, 451 T409, 451 T433, 451 T436, 467)

- **Weighed**: forms that passed a write or placed it wrongly: a program spelled by its path, quoted, behind a wrapper or `xargs`
  (T295, T306), a make's own `-C` (T409), `>& FILE` (T433), a `cd`'s redirect (T436), and in 467 `CDPATH` (T10), nested quotes (T12,
  T13), an empty name's default (T19) and an array element (T41); and forms that refused scratch: a `[[ ]]` test (T14), a program
  from stdin that names `sys.argv` (T16), a quoted `"$f"` counted as many words (T18), a harmless form between a name's last value
  and its read (T20).
- **Taken**: each read as bash reads it, under `landing_judged`, `text_resolved`, `quoted_word_whole` and `program_judged`. The two
  loops 451 T89 had left refused were T18's case.
- **Rejected**: placing a `cd` under a `CDPATH` whose first entry's directory is not there yet (467 T10). The task's line gives
  no reason for it; it records that `CDPATH` stood in none of 9,646 recorded Bash commands.
- **Reopens**: another form bash reads otherwise than the walk.

## 2026-12-01: the mirror and the trees come from the layout (463 T005, 463 T011)

- **Weighed**: the guard cut its tree's path at `.clones/`, so in a tree under `.worktrees/` it would take the tree for the mirror.
- **Taken**: `landing_judged` asks the layout's resolver for the mirror and reads both directories of trees.
- **Rejected**: reading only the directory the registry names: a tree's write is never the mirror's in either.
- **Reopens**: the main checkout moving, or standing on another branch (524 T60).

## 2026-12-16: the records in the common git directory are no mirror (485 T157)

- **Weighed**: a close-out's reply written under `/diagram/.git/l7r-close-out/` was refused as naming the mirror, and a sort's file
  landed in the tree's root.
- **Taken**: `records_outside`, for the project's records alone.
- **Rejected**: freeing the whole `.git`: git's own files there are the mirror's.
- **Reopens**: a record of the project's kept there under another name (524 T98).

## 2026-12-24: the rules as decided, three faults of the code named (524 T56)

- **Weighed**: the guard refuses records the prefix does not name (524 T98), takes a scratch repository inside a tree for the mirror
  (524 T99) and reads no Edit or Write call (526 T04). Either the rules narrow to the code, or the code is at fault.
- **Taken**: `records_outside`, `landing_judged` and `named_refused` as decided; the code is at fault. The refusals' old words are
  476 T83's.
- **Rejected**: naming those reaches as limits: no ruling drew them.
- **Reopens**: a ruling on any of the three.
- **Measurements**:
  - `measurements/results/2026-12-24T17-27-56Z/`: 144 firings from 2026-12-17 to 2026-12-23: 69 writes moved, 58 refused, 17
    escaped. Of the 54 refused for naming the mirror, the first write of 41 was the page runner's record under `.git/page-sessions/`.

## Where the code and the text disagreed at the close-out (524 T56, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `main_tree_hooks.rs` (526 T04): `matcher: "Bash"` judges Bash commands alone, and the header gives no reason for leaving out Edit and Write, which why.md says no guard holds. `judge` in `main_tree_hooks.rs` (524 T99): `here.and_then(mirror)` takes the mirror from the repository the hook stands in, so a scratch repository inside a tree is judged as the mirror. `The stop-work procedure and render-sync` in `part-2.md` (527 T20): line 46 says the main-tree guard "refuse[s] a write there" and tells the session to rerun from its tree, with no word of the move.
- **Taken**: the text stands, decided before the conversion ("A session's write lands in its own tree" and "one that names the mirror is refused"; "the mirror (`/diagram`)"; "is moved to the session's tree, the command rewritten with the reason said; one that names the mirror is refused"), and the code is to follow, filed as 526 T04, 524 T99, 527 T20.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: an Edit or Write call naming a file under /diagram changes the mirror unrefused; a wrong write passes: from such a repository `echo x > /diagram/x` is classed elsewhere and allowed, while the scratch repository's own writes are moved or refused; a reader expects a refusal and a rerun where the command has already run in their tree, so may run it twice.
- **Reopens**: an Edit or Write call that names a mirror file proves to be routine work the mirror itself must have, so that refusing it would stop correct work (526 T04); a repository standing inside a session's tree proves to be a checkout that several sessions integrate in, so that its own writes needed holding as the mirror's (524 T99); a write moved out of the mirror by where the shell stood was meant for the mirror, and the session went on without noticing the move (527 T20).

## 2026-12-25: an Edit or Write call that names the mirror is refused (526 T04)

- **Weighed**: whether such edits are routine work, the reopening condition above. Of 6,542 Edit and Write calls under `/diagram` in the
  transcripts of the two days to 2026-12-25, none named a file of the checkout; 100 named the page runner's records under
  `.git/page-sessions/`, most a session's `continue.md`.
- **Taken**: `named_refused` holds Edit, Write and NotebookEdit; `records_outside` knows `.git/page-sessions/`, without which the new
  refusal would stop a page session's handoff. An edit has no escape: `escape_reasoned` stands for a Bash command.
- **Rejected**: moving the edit to the session's tree: an edit always names its file, and a named write is refused, never guessed at. An
  escape read from the edit's text: it would be written into the file.
- **Reopens**: an edit the mirror itself must have that Bash cannot make.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 10 of the last 500 landed tasks, for writes that land outside the mirror. A session's write found in the mirror,
  or put in the wrong tree, still reopens it at one: that is the harm itself, not a rate of the guard's mistakes.
- **Rejected**: every use of the escape counted: one for a write the mirror must have is the escape used as meant.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - 23 escapes in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks; 1, 14 and 8 in its three windows of 500, newest
    first. About six of the 23 were for the mirror itself (S1719's reading). Refusals and moves were not read for this.
- **Reopens**: the line passed by one kind of record outside the mirror, which `records_outside` should then know.

## 2026-12-26: a tree's own logs in its git directory pass (S1412)

- **Weighed**: a further attempt after 485 T157 and 526 T04, not enough because a plain bug: the code knew fewer records than the rule
  names. Of the 76 refusals from 2026-12-17 to 2026-12-26 (`make guard-log GUARD=main-tree SINCE=2026-12-17 EVENT=blocked
  FULL=1`, its targets classed as the mirror's), 51 named `.git/page-sessions/`, which passes since 526 T04; 11 a tree's git
  directory, ten of them a log or state of the project's and one git's `index.lock`; 2 another place in `.git/`.
- **Taken**: `records_outside` reads `.git/worktrees/<tree>/<name>` as a record unless `<name>` is one of git's own. A name known only
  by its start or by a pattern (`rm -rf .../b1/*`) is git's where one of git's may match.
- **Rejected**: a list of the project's names there: the ten bore eight different ones. The same reading for the whole of
  `.git/`: two refusals in ten days, against state that every tree shares.
- **Reopens**: a write of one of git's own files that passed as a record; a record elsewhere in `.git/` refused again and again.

## 2026-12-26: the mirror is the project's, wherever the shell stands (S1413, filed first as 524 T99)

- **Weighed**: `landing_judged` and `named_refused` as they stand, against a guard that asked the layout of the
  repository the shell stood in. On 2026-12-20 it refused an `rm -rf` of a scratch repository inside a builder's tree, and from such a
  repository a write naming `/diagram` passed.
- **Taken**: the project is the repository around the shell whose registry names a coordinator's tree, past any scratch repository; from
  outside it, the one the guard serves (`L7R_GUARD_TREE`). The session's mirror and tree (`Session::main`) pass a scratch repository
  by too. The rules' words stand.
- **Rejected**: the served project first, before the shell's place: every suite's world would be judged against the real checkout. No
  mirror where no project is found: an unreadable registry would leave the main checkout unheld.
- **Reopens**: a scratch repository's own write refused or moved.

## 2026-12-28: a program run in the common git directory is judged by what it writes (S2632)

- **Weighed**: a further attempt after 485 T157, 526 T04 and S1412, not enough because of a plain bug: they knew a record by the path a
  command names, and not one a program names from where it stands. On 2026-12-23 a builder's `cd /diagram/.git && python3 ...` on its own
  report was twice taken for a write of the mirror, and its `cd` moved to a tree's `.git`, which is a file, so it could not have run.
- **Taken**: under `records_outside`, a program standing in the mirror's git directory passes where every write it spells lands in a record;
  a `cd` into that directory is never moved, so what else lands there is refused.
  The shell forms mended with it, read otherwise than bash as 451 T295's entry of 2026-12-01 foresaw, are in `WHO_MAY_WRITE_WHERE`'s entry of S2632.
- **Rejected**: the move kept for other writes there: no tree has the same place.
- **Reopens**: one of git's own files written by a program that passed so; or a command there refused that writes records alone.
