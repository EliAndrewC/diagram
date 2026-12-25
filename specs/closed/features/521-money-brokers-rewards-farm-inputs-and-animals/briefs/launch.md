# Feature 521's briefs - what to fill in before a queue starts

Load this file when: you are about to start one of 521's three page queues, or a brief of 521 sends you here for the state of an archive search.

| Queue | Issue | Briefs, in order | State | Tree | Starts |
|---|---|---|---|---|---|
| A | diagram#62, diviners, go-betweens and brokers | `p1-search.md`, `s1-write.md`, `c1-check.md` | READY | `pages4` (free on 2026-12-23) | at once; waits on nothing |
| B | diagram#63, rewards, bounties and the watch | `p2-search.md`, `s2-write.md`, `s3-write.md`, `c2-check.md` | READY | the next free page tree | at once; waits on nothing |
| C | diagram#64, farm inputs, then diagram#65, animals | `p3-search.md`, `s4-write.md`, `s5-write.md`, `c3-check.md`, then `p4-search.md`, `s6-write.md`, `c4-check.md` | READY | the next free page tree after B's | at once; waits on nothing |

All read `shared.md` first. Each queue is expected to run one continuation or more before its checks (the ten-key cap); the runner starts them. C's two halves share no question, handoff or pass: its first half holds the whole of diagram#64 and #65's ox, its second the rest of #65. Where a fourth tree stands free, the second half may start there on its own, at once.

The commands, each run once, after the line that sets `S`, when the coordinating session decides (they bring the tree to staging, fill in `@TREE@`, commit it and start the queue). `<n>` is the free tree's number:

```
S=$(scripts/gates/l7r-gate.sh find F521)  # in a tree that holds this feature: its folder, wherever it stands
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh 4 "$S" A p1-search s1-write c1-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh <n> "$S" B p2-search s2-write s3-write c2-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh <n> "$S" C p3-search s4-write s5-write c3-check p4-search s6-write c4-check
```

C in two trees, in place of its one line:

```
S=$(scripts/gates/l7r-gate.sh find F521)  # in a tree that holds this feature: its folder, wherever it stands
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh <n> "$S" C p3-search s4-write s5-write c3-check
bash /home/agent/.claude/jobs/dee7e504/tmp/start-queue.sh <n> "$S" D p4-search s6-write c4-check
```

## Before each launch

1. This feature stands on staging: the command merges `refs/heads/staging` into the tree and stops where a brief is missing.
2. The tree is still free: the command refuses one that is not clean or where a session runs.
3. Correct the lines below for that day: they are what the briefs send a session here for.
4. Look at the container's memory (`free -g`): at 3:32 PM Eastern on 2026-12-23 it had 9 of 15 GB in use, with nine page sessions and six builders running.

## State to fill in

- **What waits on another feature** (2026-12-23): questions written in the page trees and not landed that a brief here names: 0498 (`pages10`, feature 507), 0506 (`pages7`, 515), 0515 (`pages2`, 515), 0535 (`pages9`, 517). No queue waits for them: a figure of theirs goes under `WAITS ON:`, and T05 (#62), T07 (#63), T09 (#64) or T11 (#65) names it once it has landed.
- **Keys other page trees were defining** (2026-12-23) stand in each write brief, "Keys other trees held". No queue waits for them.
- **Feature 520** (diagram#59 to #61) was prepared beside this one and shares no issue with it.
- **The archive searches: all sixteen ran 2026-12-24; none is owed.**
  - **HOLD: OFF since 2026-12-23, 4:50 PM Eastern** (ON from 2026-12-22): every tree's searches share one model, about 0.93 GB in all.
  - **When it says OFF**: the queue's search or write session, or its next continuation, runs its own queue's searches FIRST, one after another, in the background, as `export L7R_GATE_STALE_OK=1; <the command below>`. It reads the result and settles each "nothing found" verdict of that question. The check session runs none.
  - **A "nothing found" that rests on one is PROVISIONAL until it has run**, and the handoff says so with the KEY.
  - **The state of each goes in the queue's OWN handoff** (`done <date>`, or killed), its new finds beside it. The coordinating session brings the table up to date from the handoffs. One killed for memory stays owed and is not started again at that size.
  - **One still owed when its queue has landed**: before T13 closes the feature, the coordinating session has a page session run it, and a verdict it changes goes in the question and in a further comment on the issue.
- **At each landing**: a figure a queue left under `FOR THE MERGE:` or `WAITS ON:` is written in, or the other question named by file, by a page session once both have landed, before the reply on that issue (T05, T07, T09, T11); what stands under `FOR A CORRECTION TASK:` the coordinating session makes a task.

| Queue | KEYS | Questions | State |
|---|---|---|---|
| A | 521a-1, 521a-2, 521a-3, 521a-4 | diagram#62 Q1, diagram#62 Q2, diagram#62 Q3 and diagram#62 Q4 | all done 2026-12-24 (`qa-handoff.md`) |
| B | 521b-1, 521b-2, 521b-3, 521b-4 | diagram#63 Q1, diagram#63 Q2, diagram#63 Q3 and diagram#63 Q4 | all done 2026-12-24 (`qb-handoff.md`, `qb-handoff-2.md`) |
| C, first half | 521c-1, 521c-2, 521c-3, 521c-4, 521c-5 | diagram#64 Q1, diagram#64 Q2, diagram#64 Q3, diagram#64 Q4 and diagram#65 Q1 | all done 2026-12-24 (`qc-handoff.md`, `qc-handoff-2.md`) |
| C, second half | 521d-1, 521d-2, 521d-3 | diagram#65 Q2, diagram#65 Q3 and diagram#65 Q4 | all done 2026-12-24 (`qd-handoff.md`) |

The commands are in `launch-searches.md` beside this file.
