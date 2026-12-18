# 489 T90: what changed in the plan reviews asked again after a CLEAR

Measured 2026-12-18 by 489 T90 over the 32 passes 489 T82 found (`../489-t82-task-reviews/results.md`): a builder's plan review asked
again after its last one for the same task was CLEAR, 2026-12-12 to 12-18. All 32 were CLEAR.

## The short answer

- **5 of the 32 were asked for a removed `make task-add` stub and nothing else.** A tool can judge that: the template decides
  nothing. `make plan-delta` and the tick now owe no review for it. Saved: 0.40 M tokens and 102 s of 3.5 M and 0.43 h, 11%.
- **23 changed what a section says.** Those need a reader, so nothing further is cleared by a tool.
- **3 were no repeat.** `make plan-delta` was run while the `make decide` review of the same section was still running, and both
  were dispatched. They cost 0.64 M tokens, more than the stubs; filed as a task.

## By what changed

| what changed | passes | k tokens | seconds | passes (`output.txt`'s numbers) |
|---|---|---|---|---|
| a stub removed, nothing else | 5 | 396 | 102 | 0, 8, 10, 13, 25 |
| a stub removed and other text changed | 1 | 87 | 24 | 30 |
| asked beside the first review | 3 | 640 | 481 | 3, 23, 28 |
| a follow-up filed, and the section naming it | 3 | 285 | 131 | 12, 26, 29 |
| figures, method or wording corrected | 7 | 768 | 296 | 2, 14, 15, 16, 18, 24, 27 |
| the work or its rule described anew | 13 | 1,307 | 522 | 1, 4, 5, 6, 7, 9, 11, 17, 19, 20, 21, 22, 31 |

The 5 stubs: 477 T443 and 485 T122 (a second Approach heading), 477 T547 (its first heading, asked by two builders) and 489 T03 (its
first heading).

## Why the rest is left to a reader

- A corrected figure and a changed limit look alike to a tool: 477 T746's count of 65 became 56, a correction, and a "two" made a
  "ten" in a rule would differ by as much.
- A filed follow-up says work was put off, which is the reviewer's question to answer.
- The largest group came after a hand-in conflict or a review's aside changed the code: the section describes other work than was
  cleared.

## How it was measured

    python3 ../489-t82-task-reviews/audit.py 2026-12-08T00:00:00Z 2026-12-18T18:00:00Z <dir>
    python3 again.py <dir> > output.txt

`again.py` sets each block's text as the reviewer was shown it beside its text when last judged. The kinds were read by hand from
that and from the builder's commands between the two passes.

## Limits

- The bundles of 24 passes are gone, so their texts come from the reviewers' transcripts, some cut short there (`output.txt` shows
  a cut as `persisted-output`).
- Passes 2, 9 and 22 show no earlier text to compare; their kinds are read from the builder's commands alone.
- All 32 being CLEAR does not show that a changed section could never be blocked: 32 is a small sample.
