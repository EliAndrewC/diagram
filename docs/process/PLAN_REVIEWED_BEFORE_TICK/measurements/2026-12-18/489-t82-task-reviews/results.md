# 489 T82: what the task reviews cost and what they catch, by kind of task

Measured 2026-12-18 by 489 T82 over 2026-12-08 00:00Z to 2026-12-18 18:00Z: 622 changes landed, naming 596 tasks. No source was changed.
The plan review is the one a builder's plan section gets (spec-fidelity MODE 4 PLAN REVIEW); the batch review is the one
validation ran over a whole lane batch.

## The short answer

- **No reviewer reads the built work at validation now.** The batch review's last pass was 2026-12-09, when `review-tier` went to
  `builder` (477 T290). That was on purpose: the pre-review trial the GM proposed, whose setting asks no batch review. Since then the plan review is the only reviewer of a task.
- **The plan review earns its place on code.** It blocked 13% of passes (80 of 631). Of the 60 blocks whose builder could be followed,
  45 (75%) were followed by a source change or a filed task, 13 by text alone and 2 by nothing seen.
- **It costs little beside the build.** A pass is a median 56 s and 136 k tokens, nearly all cached, against a task's median
  7.47 M tokens and 26.7 min (`docs/process/BUILDER_PRE_REVIEW/measurements/`). A catch that changed source or filed work costs
  1.31 M tokens and 15 min of reviewing.
- **It varies by kind.** Structural tasks are blocked 40% of the time, mechanism 22%, docs 10%, local 9%, speed 0 of 14.
- **Where no code lands it changes only text**: 73 passes, 4 blocks, 4 text answers.
- **A review asked again after a CLEAR never found anything**: 32 of 32 were CLEAR.

## The plan review, by kind

| kind | passes | tasks | BLOCKED | k tokens a pass | M tokens a BLOCKED | min a BLOCKED | source changed | filed | text only | none seen | not followed |
|---|---|---|---|---|---|---|---|---|---|---|---|
| structural/tooling | 35 | 18 | 14 (40%) | 173 | 0.43 | 6.4 | 6 | 1 | 1 | 0 | 6 |
| mechanism/tooling | 113 | 74 | 25 (22%) | 142 | 0.64 | 8.6 | 12 | 0 | 2 | 2 | 9 |
| local/tooling | 369 | 272 | 33 (9%) | 129 | 1.44 | 16.2 | 21 | 3 | 6 | 0 | 3 |
| docs/tooling | 49 | 37 | 5 (10%) | 152 | 1.49 | 15.8 | 2 | 0 | 3 | 0 | 0 |
| speed/tooling | 14 | 12 | 0 | 129 | - | - | 0 | 0 | 0 | 0 | 0 |
| docs/map | 6 | 20 | 0 | 154 | - | - | 0 | 0 | 0 | 0 | 0 |
| untagged | 45 | 33 | 3 (7%) | 133 | 1.99 | 21.6 | 0 | 0 | 1 | 0 | 2 |
| measurement (tag or brief; also counted above) | 25 | 20 | 2 (8%) | 150 | 1.87 | 19.3 | 0 | 1 | 1 | 0 | 0 |
| perf tag (also counted above) | 19 | 14 | 4 (21%) | 168 | 0.80 | 10.2 | 2 | 0 | 2 | 0 | 0 |
| all | 631 | 464 | 80 (13%) | 136 | 1.07 | 12.6 | 41 | 4 | 13 | 2 | 20 |

By the code the task landed: hooks 16 of 112 blocked (14%), the lane crate 18 of 90 (20%), other tooling code 30 of 219 (14%), no
code 4 of 73 (5%), not landed or not named 12 of 137. Over the last 200 landed tasks: 28 of 255 (11%), 15 source, 2 filed, 10 text.
`tables.txt` holds every row.

From a BLOCKED to the next pass a followed builder took a median 422 s, 8.75 h over 53 of them. That holds the fix, its checks and
any other work in between, so it is a ceiling on the rework.

## The batch review at validation

It ran in the window's first two days only: 57 reviews of 193 changes, 60 findings. The whole of December to 12-09 is given beside it.

| | since 2026-12-08 | since 2026-12-01 |
|---|---|---|
| changes reviewed | 193 | 1,022 |
| findings | 60 (0.31 a change) | 351 (0.34) |
| fixed before main | 10 | 110 |
| reached main, filed as a task | 44 | 143 |
| - of those tasks, built since | 44 | 139 |
| the wrong case had already occurred | 17 | 117 |
| wording only (class prose) | 6 | 77 |

- **Would a finding have reached main otherwise?** All of them would. The review stopped 10 of 60; another 44 reached main anyway
  with a task filed, and 6 were neither.
- **Cost** (the ledger's 52 rows since 12-08): 3.09 h and 61 M tokens, median 122 s a pass. That is 1.1 M tokens for each finding
  fixed or filed and 3.6 M for each whose wrong case had occurred.
- **By the code changed, since 12-01**: lane 0.48 findings a change (91 of 189), hooks 0.32 (68 of 212), other tooling 0.25 (115 of
  451), no code 0.18 (31 of 170). 46 findings name a commit outside the reviewed list and are in no row. Kind tags began on
  2026-12-10, after this review ended, so the code changed is the best split there is.
- **By kind tag, since 12-08, where a tag was added later**: untagged 50 findings in 149 changes, local 5 in 23, docs 5 in 15, speed
  0 in 5, mechanism 0 in 1. Too few to rank the kinds.

## Read by hand

The verdicts of 23 of the 80 blocks were read in part, at most 5 a kind, plus the two measurement ones in full.

- Structural, mechanism and local (15): each was about what would be built, not its wording. They repeat a few shapes: an exception
  with no bound (477 T515), half the task line unmentioned (485 T121), a word of the task dropped (477 T476), the final state never
  checked (477 T415), a limit that lets twice the GM's figure through (477 T648).
- Docs (5): two were missing paperwork (485 T48, T62), one a quotation in a code comment (483 T50), one a real gap in a procedure
  (485 T23), one a survey's list (489 T03).
- Untagged (3): one a real gap in a plan (489's move skipping open boxes), one an open task left with no section (repair r586), one not
  settled by the part read (491's plan).
- Measurement (2): 477 T624 timed four hook suites without saying of how many; 477 T703's after-measurement waited on a fix the GM's
  order puts after it. T703 is a fix that carries the measurement tag.

## The case for each kind

| kind | plan review | a review at validation |
|---|---|---|
| structural, mechanism | keep: the most blocks at the least cost each | the first place to try one, if any |
| local | keep; a filing checklist could answer its repeated shapes first | no case from these figures |
| speed, perf tag | keep: 0 of 14 and 4 of 19, too few to tell | no case |
| hooks | keep: 14%, the same as other tooling | no case of its own: 0.32 findings a change is near the average |
| docs, and any task landing no code | slim: paperwork checks a tool could make | skip: 0.18 a change, the lowest |
| measurement | replace with a checklist, on the GM's word: 2 blocks in 25, both foreseeable | skip |

A filing checklist could ask: is every part of the line built, filed or named as left? Has each exception a bound and a reason?
For a measurement: the whole population and the share sampled, and what must wait for the figures?

## Levers filed

- T88: make the ledger able to answer this question.
- T89: the checklist in place of the review for measurement and no-code tasks, held for the GM's decision. At most 9.5 M tokens and
  1.68 h over the window for no-code tasks; the saving is small because the review is cheap.
- T90: no second review for a change after CLEAR that a tool can judge. At most 3.5 M tokens and 0.43 h.

## The ledger's own state

Since 2026-12-08 it holds 751 plan-review rows (648 CLEAR, 97 BLOCKED, 4 NOT-REVIEWABLE, 2 other): 20.43 h, 97 M tokens in, 4.6 M out.
No cell is missing, but "author missed?" is `-` on all 751 and "acted on" is the same stock phrase on all 751, so neither says
anything. 2 rows name their task. `make review-yield` therefore reports 815 of 830 spec-fidelity passes as findings acted on. Of the
52 batch rows, 12 say only "see reply".

Untagged: 160 of the 596 landed tasks (27%), 45 of the 631 plan-review passes (7%), 149 of the 193 batch-reviewed changes (77%).

## How it was measured

    python3 audit.py 2026-12-08T00:00:00Z 2026-12-18T18:00:00Z <dir>      # about 60 s: one row a pass, from the agents' transcripts
    python3 analyze.py <dir> /diagram/.git/l7r-lane                       # the tables

A pass joins its task through its builder's brief, else the tasks its prompt names. "Source changed" means the builder edited a file
under `rust/`, `scripts/` or the like between the BLOCKED and its next pass.

## Limits

- 631 plan-review transcripts against the ledger's 751 rows: those of 2026-12-08 to 12-11 are almost all gone (4 left), so the kind
  table is in effect 2026-12-12 to 12-18.
- A source change after a BLOCKED was not proved to be because of it, outside the passes read by hand.
- 170 passes were asked from an agent of the session, whose edits were not followed: their 20 blocks are "not followed".
- 5 verdicts could not be read. Verdicts are parsed from the reply's text; the hand-read found one
  CLEAR read as BLOCKED (489 T508), mended by reading `make plan-verdict`'s own line first, and the rerun changed no other.
- What the plan review lets through was not measured. Follow-ups stand at 0.61 a landed change against 0.62 before it, with no batch
  review now adding findings.
- The time a builder spends writing its plan section was not measured, and no price here includes it.
