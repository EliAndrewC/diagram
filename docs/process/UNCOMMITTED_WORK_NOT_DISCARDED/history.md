## A checkout typed as a note: a warning to the session, or a refusal (133 T33, 2026-08-27)

- **Weighed**: leaving the loss to the session's care, against a guard. On 133 T31 a note holding `git checkout --` was run by the shell
  and the task's diff was gone. Commit 276b9005f2, which built the guard, puts five minutes of that task's 39 down to getting it back.
- **Taken**: `discard_refused`, `lossless_passes` and `escape_with_reason`. The GM asked for tooling to block it: his words are in
  133 T33. The reasons are in `why.md`.
- **Rejected**: refusing every checkout and restore: restoring an untouched file costs nothing. Refusing `git stash`: a stash can be
  recovered.
- **Reopens**: refusals of a command that would have lost nothing, in more than 5 of the last 50 landed tasks (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-24T03-26-58Z/`: 275 refusals and 372 escapes in a month.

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
- **Taken**: `any_spelling_read`. 451 T306 added `xargs` to the wrappers, having found 5 `xargs git add` calls among 71,565.
- **Rejected**: reading a git command inside a string given to a shell, found once in the same calls, and a name the shell builds
  (`$GIT`), found in none.
- **Reopens**: uncommitted work lost to a git command the shared reader did not see, once.

## A worktree removed with its work in it (467 T05, 2026-12-01)

- **Weighed**: leaving removals alone, against judging them as discards. A forced removal had deleted a tree holding changed and new
  files with nothing asked. Nothing was lost that time, since a copy stood elsewhere.
- **Taken**: `tree_removal_refused`, for a forced and an unforced removal alike. The reasons are in `why.md`.
- **Rejected**: counting ignored files as work: a build directory would refuse every removal.
- **Reopens**: a tree of finished work refused for files nobody would keep, in more than 5 of the last 50 landed tasks (a GUESS).

## Where the code falls short of the rule (519 T54, 2026-12-24)

- **Weighed**: writing the card to what the code does, against keeping the rule as 133 T33 decided it.
- **Taken**: the rule is kept. The commands `discard_refused` and `lossless_passes` get wrong are named in `why.md`, and filed for the
  code as 519 T62 and 509 T49.
- **Rejected**: calling the missed commands limits of the rule: no ruling and no task ever weighed leaving them out.
- **Reopens**: either task closed with one of its commands still judged wrongly.
