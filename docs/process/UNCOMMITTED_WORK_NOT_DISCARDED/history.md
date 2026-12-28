## A checkout typed as a note: a warning to the session, or a refusal (133 T33, 2026-08-27)

- **Weighed**: leaving the loss to the session's care, against a guard. On 133 T31 a note holding `git checkout --` was run by the shell
  and the task's diff was gone. Commit 276b9005f2, which built the guard, puts five minutes of that task's 39 down to getting it back.
- **Taken**: `discard_refused`, `lossless_passes` and `escape_with_reason`. The GM asked for tooling to block it: his words are in
  133 T33. The reasons are in `why.md`.
- **Rejected**: refusing every checkout and restore: restoring an untouched file costs nothing. Refusing `git stash`: a stash can be
  recovered (the opening comment of the script commit 276b9005f2 adds).
- **Reopens**: refusals of a command that would have lost nothing, in more than 5 of the last 50 landed tasks (a GUESS), bounded from
  above, each refusal taken as a task of its own.
- **Measurements**:
  - `measurements/results/2026-12-24T03-26-58Z/`: 275 refusals and 372 escapes from 2026-11-23 to 2026-12-24, over
    3,317 landed tasks (the distinct task ids opening a commit subject in `git log 916435870c --since=2026-11-23T03:55:59Z`, the
    log's first row). The log names a tree and a time, not a task, so each share is a bound from above.

## Picking a side in a merge: refused like any checkout, or passed (165 T02, 2026-08-30)

- **Weighed**: leaving the guard as it was, with its escape for a merge, against passing the two flags. Of the five firings then on
  record, one was a `git checkout --ours` in the middle of a merge (165 FR-001).
- **Taken**: `merge_side_passes`, and nothing else loosened. The GM agreed to it: `specs/165-three-rulings/request.md`.
- **Rejected**: a wider loosening of the rule. The other four firings were two deliberate discards with their reasons written and two
  commands put again.
- **Reopens**: a session's own edit lost to one of the two flags during a merge, once.

## Which spellings of git are read (451 T295, 2026-11-26; 451 T306, 2026-11-27)

- **Weighed**: a word equal to `git`, as the guard read it, against one reader shared by the tree guards that knows a path, a backslash
  and the wrappers. `/usr/bin/git checkout -- <file>` passed the old reading.
- **Taken**: `any_spelling_read`. 451 T306 added `xargs` to the wrappers, having found 5 `xargs git add` calls among the
  71,565 Bash calls in the session transcripts from 2026-11-20 to 2026-11-27. The count is in its plan section,
  `specs/451-time-retro-and-efficiency/archive/plan-done/047-T286-T454.md`.
- **Rejected**: reading a git command inside a string given to a shell, found once in the same calls (a probe under `/tmp`), and a
  name the shell builds (`$GIT`), found in none. Both counts are from the same plan section.
- **Reopens**: uncommitted work lost to a git command the shared reader did not see, once.

## A worktree removed with its work in it (467 T05, 2026-12-01)

- **Weighed**: leaving removals alone, against judging them as discards. A forced removal had deleted a tree holding changed and new
  files with nothing asked. Nothing was lost that time, since a copy stood elsewhere.
- **Taken**: `tree_removal_refused`, for a forced and an unforced removal alike. 467 T05's line asks for the forced one; commit
  ca5f3dd922, which built it, records the reach to the unforced one. The reasons are in `why.md`.
- **Rejected**: counting ignored files as work: a build directory would refuse every removal (commit ca5f3dd922).
- **Reopens**: a tree of finished work refused for files nobody would keep, in more than 5 of the last 50 landed tasks (a GUESS),
  bounded from above, each refused removal taken as a task of its own.

## The two merge flags on a file not in conflict: passed, or refused (519 T70, 2026-12-24)

- **Weighed**: passing the flags on every path during a merge, as commit bf62ef1fc1 built it, against passing them on files in
  conflict alone. The commit held every path safe, saying git skips one not in conflict. Run in throwaway repositories (git 2.53.0),
  `git checkout` and `git restore` with either flag, on the file or on `.`, wrote the staged copy over its unstaged edit.
- **Taken**: `merge_side_passes` as the card words it, for files in conflict. The reasons are in `why.md`. The code was
  mended in commit 62b054c52f, whose message names the fault.
- **Rejected**: keeping the pass on every path: its one recorded reason is false.
- **Reopens**: a merge's own `--ours` or `--theirs` refused though it would have lost nothing, once.

## Where the code falls short of the rule (519 T54, 2026-12-24)

- **Weighed**: writing the card to what the code does, against keeping the rule as 133 T33 decided it.
- **Taken**: the rule is kept, and the commands the code got wrong are filed: 519 T62 (the forced switch among them), 509 T49
  (`git restore -S` among them), 519 T89 (a git option before the subcommand) and 519 T96 (the same option before a worktree's
  removal).
- **Rejected**: calling the missed commands limits of the rule: no ruling and no task ever weighed leaving them out.
- **Reopens**: any of these, once: one of the four tasks closed with one of its commands still judged wrongly; sessions found to
  put a git option before checkout or restore only on files with no uncommitted changes (519 T89); a multi-line, parenthesized or
  post-`cd` checkout refused over a file unchanged in the tree the shell ran it in (519 T62); a switch to a branch sharing its
  name with a changed file refused, though git would have kept the edits (509 T49); a command let through as a mere mention (519
  T62), or as a `-S` unstage (509 T49), that overwrote a working file's edits; a side-choosing checkout refused in a merge for a
  file not in conflict, whose edits were only leftover conflict text already settled (commit 62b054c52f).

## A git command in a string given to a shell: left unread, or read (519 T62, 2026-12-24)

- **Weighed**: leaving it unread, as 451 T306 did on finding it once in 71,565 calls, against reading it.
- **Taken**: `any_spelling_read` with such a string read (commit 62b054c52f). It came with the conflict-marker guard's reader, which the
  discard guard took over to mend the faults of 519 T62. The commit gives no reason of its own for overturning the earlier choice.
- **Reopens**: a command refused over a string that no shell ran, in more than 5 of the last 50 landed tasks (a GUESS), bounded from
  above, each refusal taken as a task of its own.

## A finished builder's work, uncommitted until the last step (2026-12-22, 501 T91)

- **Weighed**: the work left in the tree until `staging` takes it, a commit on the task branch at the hand-in's start, as 501 T91's line
  asks, or a commit at a ref of its own. The GM had asked for a better way to protect unsaved work (501 `request.md`, 2026-12-22), after
  491 T58's hand-in lost its place on `staging` 16 times of 16 with 41 files uncommitted in its tree.
- **Rejected**: the task branch: every reader of it takes a commit there for a hand-in made, to be queued and landed
  (`hand_in/kept_work.rs`, its opening comment).
- **Taken**: `hand_in_work_kept`, the ref of its own.
- **Reopens**: a builder's work lost with its hand-in stopped, once.

## Whose rule the kept hand-in is (2026-12-25, 528 T56)

- **Weighed**: this decision, `BUILDER_TREES_FROM_POOL`, `UNLANDED_WORK_BACKED_UP` and `CHECK_OUTLIVES_ITS_CALL`.
- **Taken**: this one, by the same rule for the same reason: uncommitted work has no copy, so it is kept from being lost. The summary now
  says both.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says which tree a builder holds, not what becomes of the work in it.
- **Rejected**: `UNLANDED_WORK_BACKED_UP`: it copies commits to GitHub, and this work is no commit yet.
- **Rejected**: `CHECK_OUTLIVES_ITS_CALL`: it keeps a hand-in running past its call, whatever becomes of the work.
- **Reopens**: hand-ins that no longer start from uncommitted work.

## Which refusals were always answered by an escape (S141, 2026-12-28)

- **Weighed**: a further attempt after 165 T02, not enough because other: it weighed one refusal, in a merge, and no other conflict. Every
  kind of reason given in 634 escapes and 406 refusals from 2026-11-28 to 2026-12-28, for one that a guard can check
  and that was never wrong: a side of a conflict, a decision's `refs.json`, a file only deleted, a scratch tree, work kept elsewhere, the
  session's own edit.
- **Taken**: the first three, in `merge_side_passes`, `generated_list_passes` and `lossless_passes`. A command choosing a side was 74 of
  the 406 refusals; the reasons read name a hand-in's conflict, where git marks no merge under way; one naming `refs.json` alone and no side was 12.
  A file only deleted is rare (2 escapes), and passes because nothing of it is lost.
- **Taken**: the first choice of 165 T02, a merge in progress alone, is widened to any conflict. It had seen one such refusal.
- **Rejected**: a scratch tree under `/tmp` (10 refusals): one held a helper's only edit, compared with its patch before the tree went.
- **Rejected**: work said to be kept in a patch or a commit: the guard cannot tell that the copy holds the whole of it.
- **Rejected**: the session's own edit, the commonest reason: that is the work the rule protects.
- **Reopens**: work lost to one of the three passes, once.
- **Measurements**: `measurements/2026-12-28/s141-escapes/results.md`.
