## No feature branches (2026-07-27, commit 96f33f48c3)

- **Weighed**: the GM's decision of that day, which no feature, task or rulings entry records, only that commit. A session on a feature
  branch had its push rejected, because the sync script pushed the ref named `main` and not HEAD. The options were to mend the
  push alone, or to give up branches too; and to hold the rule by a note, a git hook or a hook of the harness.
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
  passed.
- **Rejected**: refusing a hand delete or push of a `task/` branch: the plan named none, and leaving them was the easier route.
- **Reopens**: the knob `hand-in-ref` set back to `done-ref`, under which the handout makes no branch.

## The table row's other half is another decision's (2026-12-07, 481 T06)

- **Weighed**: one guard-table row held this rule and the rule against a `-k` subset before the gate, and came whole to each decision.
- **Taken**: a decision keeps its own half alone, feature 481 having grouped the table by decision (its FR-003): the `-k` rule and
  `GATE_OK` are `GATE_RUNS_WHOLE_SUITE`'s, and the row's account of the backup branches on GitHub is `UNLANDED_WORK_BACKED_UP`'s.
- **Reopens**: either of the two withdrawn.

## What the guard refuses beside this rule (2026-12-24, 523 T11)

- **Weighed**: the guard also refuses a hand move of `staging` or `develop` (461 T132, 464 T35) and a session's push to main (464 T61).
  The question was whether those are rules of this decision, whose text never held them.
- **Taken**: they are not. They say who may move the tools' branches, not whether a session may make one; no decision owns them yet,
  and 523 T11's report names them for one, with the two faults of the code `why.md` states.
- **Rejected**: naming them on this card: a conversion records the rules a decision holds and gives it no new ones.
- **Reopens**: a ruling that puts them here.
- **Measurements**:
  - `measurements/results/2026-12-24T13-05-46Z/`: 12 refusals of a made branch in 25 days, 7 of them in throwaway repositories, 2 of
    quoted words before 464 T125, and 3 of a builder's `task/` branch moved by hand.
