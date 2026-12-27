## No feature branches (2026-07-27, commit 96f33f48c3)

- **Weighed**: the GM's decision of that day, which no feature, task or rulings entry records, only that commit. A session on a feature
  branch had its push rejected, because the sync script pushed the ref named `main` and not HEAD, while every diagnostic said the
  work was strictly ahead. The options were to mend the push alone, or to give up branches too; and to hold the rule by a note, a
  git hook or a hook of the harness.
- **Taken**: both the push mended and branches given up, held by a harness hook (`hand_branch_refused`) that refuses creation alone
  (`creation_alone`), in this project alone (`other_repository_passes`), with a visible escape (`escape_with_reason`).
- **Rejected**: mending the push alone: the branch bought nothing even with the push working, each session having its own clone. A
  git hook: `git clone` does not copy `.git/hooks` and no `core.hooksPath` is set. A note alone: documentation had never held.
- **Reopens**: sessions come to share one tree, so that a tree no longer keeps their work apart.

## The escape says why (2026-08-30, 170 T02, T03)

- **Weighed**: whether a bare `NO_BRANCH_OK` goes on passing, the reason being asked in prose only.
- **Taken**: a bare one is refused (`escape_with_reason`), by the floor every guard's escape shares, `GUARD_ESCAPE_STATES_REASON`'s.
- **Reopens**: that floor changed.

## A mention is no branch (2026-11-30, 464 T125, commit ae9dbef0c7)

- **Weighed**: whether the guard goes on looking for the words anywhere in the command. That day it had refused a `make task-add`
  whose title quoted `git checkout -B`, and a script holding the same words as text.
- **Taken**: a creation is read per simple command (`mention_passes`).
- **Reopens**: a branch made by a command the reading takes for a mention.

## A builder's branch is the handout's (2026-12-05, 463 T157, T160; 463 D5)

- **Weighed**: builders' work moved from refs of its own onto `task/` branches, which the rule as it stood would have forbidden.
- **Taken**: the rule stands for a session, and the pool's handout alone makes a `task/` branch (`task_branch_by_handout`), under the
  same escape. T160 added the `git branch` options that leave the branch made unchanged, such as `--track` and `-q`, which had
  passed. A rename away from `task/` passes (`creation_alone`; commit 2596b271db).
- **Rejected**: refusing a hand delete or push of a `task/` branch: the plan named none, and leaving them was the easier route.
- **Reopens**: the knob `hand-in-ref` set back to `done-ref`, under which the handout makes no branch.

## The table row's other half is another decision's (2026-12-24, 523 T11)

- **Weighed**: one guard-table row held this rule and the rule against a `-k` subset before the gate, and 481 T06 moved it whole into
  this decision's text. 481 T16 moved the root `CLAUDE.md` table's row, with its account of the backup branches on GitHub.
- **Taken**: the split is made at this conversion, a decision keeping its own half alone, feature 481 having grouped the table by
  decision (its FR-003): the `-k` rule and `GATE_OK` are `GATE_RUNS_WHOLE_SUITE`'s, and the account of the backup branches is
  `UNLANDED_WORK_BACKED_UP`'s.
- **Reopens**: either of the two withdrawn.

## What the guard refuses beside this rule (2026-12-24, 523 T11)

- **Weighed**: the guard also refuses a hand move of `staging` or `develop` (461 T132, 464 T35) and a session's push to main (464 T61).
  The question was whether those are rules of this decision, whose text never held them.
- **Taken**: they are not. They say who may move the tools' branches, not whether a session may make one; no decision owns them yet.
- **Rejected**: naming them on this card: the old decision held only the making of a branch, and a reader looking for who may move
  `staging` would not look here.
- **Reopens**: a ruling that puts them here.
- **Measurements**:
  - `measurements/results/2026-12-24T13-05-46Z/`: 12 refusals of a made branch in 25 days, 7 of them in throwaway repositories, 2 of
    quoted words before 464 T125, and 3 of a builder's `task/` branch moved by hand.

## Where the code and the text disagreed at the close-out (523 T11, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for the four places process-drift found, which `why.md`
  describes under `hand_branch_refused`, `mention_passes`, `other_repository_passes` (524 T09) and `task_branch_by_handout` (524 T10).
- **Taken**: the text stands, decided before the conversion ("a local branch made by hand is refused"), and the code is to follow, filed as 524 T09, 524 T10.
- **Rejected**: the text brought to the code: it would let branches made by hand pass with no refusal and no logged reason.
- **Reopens**: `NO_BRANCH_OK` logged for a plain `git branch <name>` or `git worktree add -b` in more than 5% of the last 100 landed tasks (a GUESS; a bound from above, each escape taken as a task of its own) (524 T09); the guard log shows refusals of `bash -c` or heredoc text that merely quoted a branch command, as a title or message does, and made no branch when run (524 T09); a session helping in `/host-l7r-repo` is refused a branch there because the guard, judging which repository git acts on, could not tell it from this project's (524 T09); a builder's lost `task/` ref has to be put back by a hand `git update-ref` in a case where `make builder-tree` cannot remake it and `NO_BRANCH_OK` cannot be given (524 T10).

## The other git commands that make a `task/` branch are read (2026-12-24, 524 T10)

- **Weighed**: `git update-ref` alone added to the forms the guard read, against the other git commands that make a local branch too.
- **Taken**: the others too, for a `task/` name (`task_branch_by_handout`): `update-ref` with its `--stdin`,
  `symbolic-ref`, a fetch or pull into the branch, `stash branch`, `--orphan`, `-t` on a remote's `task/` branch, and an option written
  in one word with its name or with other options. A push to a repository named by its path (`git push . HEAD:task/x`) is one of them:
  it makes the branch here. A push to GitHub still passes, as 463 T157 left it.
- **Rejected**: `update-ref` alone: in a scratch repository `symbolic-ref` and a fetch made the branch as well.
- **Reopens**: a builder's lost `task/` ref has to be put back by hand in a case where `make builder-tree` cannot remake it and
  `NO_BRANCH_OK` cannot be given.

## The code brought to the text (2026-12-25, 524 T09)

- **Weighed**: how far the reading goes: the git forms the drift run named, or every form and every text a shell runs.
- **Taken**: one reader for `hand_branch_refused` and `task_branch_by_handout`, over the walk the other git guards use. It covers the
  forms git documents, text the command holds and a shell runs (`mention_passes`), and the repository git acts in
  (`other_repository_passes`). T10's reader of `task/` names went into it, so its local push and `symbolic-ref` are read for every name.
- **Rejected**: opening a script file an earlier call wrote: the command does not hold its text. Refusing a `fetch` or an `update-ref`
  that moves a branch already there: it makes none.
- **Reopens**: a branch found made by a script written in one call and run in another.

## The setting behind the handout's branch removed (2026-12-27, S1772)

- **Weighed**: the setting `hand-in-ref` kept, whose other value, `done-ref`, made no branch at the handout, or the branch made the one way.
- **Taken**: the one way, so `task_branch_by_handout` holds under no setting, and its refusal no longer says `when hand-in-ref=branch`.
  The setting had stood at `branch` since 2026-12-05; feature 503's FR-023 asks that a finished setting go.
- **Rejected**: `done-ref` kept as a way back: it was never taken.
- **Reopens**: handouts that make no branch wanted again, now a change of the code. This takes the place of the 2026-12-05 entry's.
