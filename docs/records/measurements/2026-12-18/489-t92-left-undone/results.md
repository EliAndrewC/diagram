# 489 T92: what a builder leaves undone without saying

Measured 2026-12-18 by 489 T92 over 40 code tasks drawn at random from the 424 that landed between 2026-12-09 14:00Z, when
validation's batch review went off (477 T290), and 2026-12-18 22:10Z. No source was changed.

## The short answer

- **5 of 40 tasks (12.5%) left a part out without saying so** in the report or the commit body: 8 of 112 parts, 7.1%. The 95%
  intervals are 5.5 to 26.1% of tasks and 3.7 to 13.5% of parts.
- **Most had been explained, only not there.** The plan section or a test file gave the reason for 7 of the 8. One was said nowhere.
- **The plan review had named 6 of the 8** and accepted each as a fair choice. So the reviewer knew, and the session reading the
  report did not.
- **The cost found was small**: one duplicate task filed and withdrawn. No defect was found from any of the 8.
- **A checklist at the hand-in would probably have shown all 8**, if it listed every part of the line. The cheap form is one line in
  the report format, filed as 494 T42. Whether a gate is also needed is left until that line has run.

## By kind

"Left out unsaid" is the task line's test: silent in the report and the commit body.

| kind | tasks | parts | built | filed as a task | said to be dropped | left out unsaid | tasks with an unsaid part |
|---|---|---|---|---|---|---|---|
| local/tooling | 24 | 64 | 50 | 2 | 6 | 6 (9%) | 3 (13%) |
| mechanism/tooling | 8 | 28 | 25 | 1 | 1 | 1 (4%) | 1 (13%) |
| untagged | 6 | 16 | 11 | 4 | 0 | 1 (6%) | 1 (17%) |
| speed/tooling | 2 | 4 | 3 | 1 | 0 | 0 | 0 |
| all | 40 | 112 | 89 | 8 | 7 | 8 (7.1%) | 5 (12.5%) |

Eight parts are too few to rank the kinds. The draw held no structural or docs task (17 and 16 of the 424).

## The eight parts

| task | part | where it was said | named by the plan review? | what it cost later |
|---|---|---|---|---|
| 477 T335 | the pool-idle Stop's count path, 0.3-1.1 s, with 0.15-0.5 s "unexplained" | nowhere | no | no defect found; a later task changed the same Stop (below) |
| 477 T626 | a file for each plan section, each task's review record and each queue entry, and task ids that cannot collide (4 parts) | the plan section: T589 holds them | yes, all 4 | a duplicate task, T645, filed and withdrawn |
| 477 T534 | units closed by an arbiter's "continue" are not recorded | the plan section; the commit says only that ACCEPTs are | yes | nothing found |
| 477 T576 | three of the five named modules needed no change | the plan section | yes | nothing found |
| 489 T05 | the reader half of SC-002 | a test file's header; T06's line already held it | no | nothing found |

- **477 T335** is the one said nowhere. Its line gave two slow paths; the builder cut the first and filed what was left of it (T339).
  477 T346 made the same Stop quiet where no tree is free, landing the next morning, but it came from T339's measurement and the
  GM's answer, not from this gap. Whether the count path's own time fell was not measured.
- **477 T626**'s four parts were added to its line at 16:17Z on 2026-12-16, 45 minutes after its builder was first briefed (15:32Z).
- **477 T534**'s first report may have said more. Its repair's report was written over it.

## What the plan review stops first

This rate is what is left after the plan review. In the sample it also sent back 2 plans that would have dropped something asked:
477 T446 twice (stalled and declined lines that would no longer wake the session) and 477 T534 (which units a ruling closes). Both
were mended before the hand-in.

## Would a checklist at the hand-in have caught them?

Probably, all 8: each is a separate clause of its line, so a builder marking each clause built, filed or dropped would have had to
write something. This was judged by reading; no checklist was tried. It would not help where the builder splits the line and overlooks
the same clause, as may have happened with T335.

At 5 tasks in 40, about 53 of the 424 tasks would hold an unsaid part (interval 23 to 111). That is often enough to ask for it in
the report: one `NOT BUILT` line naming each part not built, and its task or reason (494 T42). It is not yet a case for a gate that
refuses a hand-in: a line costs one sentence, the only cost found was one duplicate task, and no one knows how many silent parts the
line leaves. Count them again once it has run.

## How it was measured

    python3 sample.py /diagram/.git/l7r-lane/lane.jsonl 2026-12-09T14:00:00Z 2026-12-18T22:10:00Z 40 48992 <dir> [<an earlier sample.json>]
    python3 tally.py rulings.tsv sample.json              # tables.txt

- The population: 497 landed commits, less 72 with no code in the diff and 4 others (no task or line found, a measurement), as
  `sample.txt` gives.
- Each line was split by hand into the things it asks for, and each part ruled from the line, the diff's stat, the commit body and the
  report. Where those did not settle a part, the plan section, the stored review, the code at the commit or a later task's line did.
  No builder's transcript was needed. `rulings.tsv` holds all 112.
- Two corrections to the sampler. A first draw had dropped 88 commits whose subject says "repair", many of them a task's only landing;
  it was thrown away before any was read. In the second draw, 477 T378 was no landed task (a commit completing T377 named it as filed),
  so it was replaced by one drawn at random from the rest, 477 T626. The last argument above does that; `sample.json` here is the final
  40, so the sampler given it prints them again.

## Limits

- One reader split and ruled the parts. Another would split some lines differently, which moves the rate a part more than the rate a task.
- "Built" means the diff and the report show it and nothing contradicts it. The code was not audited part by part, so a part said to
  be built that does not work is not counted here.
- The line was read as it stood at the landing commit's parent. A line changed while its builder worked reads as changed.
- A later cost was looked for in the same feature's task lines and in 489's and 490's, not in every feature's.
