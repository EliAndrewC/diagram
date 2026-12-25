What a feature's first spec and plan take, where the minutes go, and who reads them

Taken 2026-12-25 for S1585, from the transcripts of the ten latest `spec-cycle` runs, by commands.txt beside this file.

## The ten runs, in minutes

"No agent at work" is the runner's own steps and the waits for the session or the GM. A plan review is a MODE 4 run.

| feature | start (UTC) | whole | draft | spec or plan rounds | fixes | plan reviews | no agent at work |
|---|---|---|---|---|---|---|---|
| 525, first spec and plan | 12-25 19:04 | 46.2 | 11.6, plan 10.4 | 4.2 + 3.1 + 1.8 | 4.1 in 6 | 3.7 + 2.7 | 5.2 |
| 529, first plan, amended twice | 12-25 17:22 | 91.4 | 20.4 | 10.3 in 6 | 18.8 in 12 | 12.8 in 5 | 30.7 |
| 498, amendment | 12-25 18:02 | 18.8 | 6.8 | 6.7 + 0.4 | 0.8 | 0.7 | 3.4 |
| 498, amendment | 12-25 17:27 | 8.8 | 1.4 | 1.9 + 1.0 | 1.5 | 0.7 | 2.3 |
| 529, first spec | 12-25 17:01 | 20.0 | 6.7 | 4.1 + 2.5 + 3.7 | 1.7 | - | 1.3 |
| 528, first spec | 12-25 04:39 | 13.2 | 5.2 | 2.7 + 3.4 | 0.9 | - | 1.3 |
| 527, first spec, an overflow | 12-25 00:46 | 4.4 | 2.6 | 0.8 | 0.4 | - | 0.6 |
| 526, first spec, an overflow | 12-24 17:43 | 2.9 | 1.0 | 0.6 | 0.3 | - | 1.0 |
| 524, first spec, an overflow | 12-24 12:07 | 59.1 | 4.7 | 1.1 | 3.4 | - | 49.9 |
| 523, first spec, an overflow | 12-24 08:43 | 4.3 | 1.3 | 0.7 | 1.2 | - | 1.1 |

524 waited for its predecessor to fill. A step that overlaps another is counted in both, so a row's parts can pass its whole.

## The sizes on `staging`, and the tasks

| feature | spec, bytes | plan, bytes | task files |
|---|---|---|---|
| 525 | 19,902 | 19,920 | 6 |
| 529 | 18,983 | 14,259 | 10 |
| 498 | 19,940 | 6,153 | 3 open |
| 528 | 6,965 | 5,022 | 11 |
| 527, 526, 524, 523 | 4,517, 4,416, 4,219, 4,210 | 2,548, 3,483, 3,239, 4,143 | overflow: tasks filed as they come |

## Where a draft's minutes go

The minutes from the ask to the first write of the file, and from there to the report:

| draft | before the first write | after it | calls before it |
|---|---|---|---|
| 525, spec | 10.5 | 1.1 | 59 |
| 529, plan | 7.5 | 12.8 | 51 |
| 529, spec | 5.7 | 0.9 | 43 |
| 528, spec | 4.6 | 0.4 | 13 |
| 527, spec | 2.0 | 0.7 | 9 |

525's calls before its first write read the lane's code and logs, the cards of the decisions beside it, and took new measurements by
script. Its plan, written by a drafter whose context had filled and been summarized, took 9 of its 10.4 minutes the same way. The
length of a template is not the cause: of 47 drafters in the week, 30 with a first spec or plan, 8 named the spec template in a call
and 4 the plan's. 525's opened neither and took 529's spec, 18,983 bytes, as its pattern.

## Who reads them

Seven days to 2026-12-25. "Opened" is a call that names the file; a part counts as read where its heading or its ids stand in what the
call printed. A spec that lacks a part cannot show it, so the shares are lower bounds.

- **Builders**, 1,788 runs on a feature's task: 1,590 asked for their task's own plan section, 960 opened `plan.md` and 487 (27%) `spec.md`.
  - Of the 487: success criteria 294, requirements 289, acceptance scenarios 213, stories 180, review history 179, edge cases 151,
    independent tests 118, "why this priority" 87, assumptions 45, key entities 9.
  - Of the plan, by either way: decisions 305 and 182, the rules check 64 and 130, the summary 64 and 128, the technical context 10 and
    45, the project structure 1 and 8, complexity tracking 1 and 4.
- **Reviewers**, 1,453 `spec-fidelity` runs: 687 last messages speak of a figure, 676 of a decision's id, 625 of a requirement, 258 of
  a success criterion, 56 of a story, 28 of an edge case and 12 of an assumption.

## What a feature like 525 should take

From the GM's four points and six tasks, not from the old time. Each figure is a GUESS on the ground named.

- The spec: 5 minutes, 528's (11 tasks, 6,965 bytes). Its review and the plan's draft run together: 6. Two short fixes and one more
  round: 3. The plan's review, its fix and a second look: 6. The runner's own steps: 4. In all about 24 minutes, against 46.
- The size: a spec of 3 KB and 1 KB a point, 7 KB here; a plan of 2 KB and 0.7 KB a decision, about 6 KB for six decisions. 528's two
  files are of that size; the overflow specs, with no point of their own, stand at 4 KB.

## Would a plan drafted beside the review be thrown away?

Of the seven first specs in these runs, 523, 524, 526 and 527 passed at round 1. The 19 items asked of 525's, 528's and 529's each
changed a requirement's wording, bound or scope. None took out a point the GM had agreed, so none would have thrown a whole plan's draft
away, though several would have changed a decision. The time saved is the shorter of the two: 4.2 minutes in 525.
