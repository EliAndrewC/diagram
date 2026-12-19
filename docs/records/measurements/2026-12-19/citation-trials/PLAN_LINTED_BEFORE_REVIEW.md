# Conversion trial 8 figures: feature 495 T52, ident PLAN_LINTED_BEFORE_REVIEW (UTC, 2026-12-19)

Same method as trial 7's (`LIVE_RUN_NOT_ABANDONED.md`): agents only, the main session's turns and tokens left out; a turn is one model
request; tokens are fresh input + cache read + output; minutes of the close-out are the sum of its agents' transcripts.

| | min | turns | fresh | cache read | output | total tokens |
|---|---|---|---|---|---|---|
| Builders (4f48c0eb, then 1492d040, b6; brief 21:54:55 to the second's end 22:20:09) | 25.2 | 39 | 444,206 | 7,053,189 | 62,325 | 7,559,720 |
| Close-out (wf_abc92707-5ab, 45 agents) | 27.9 | 125 | 875,003 | 1,622,315 | 106,809 | 2,604,127 |
| **Total working** | **53.1** | **164** | 1,319,209 | 8,675,504 | 169,134 | **10,163,847** |

The round arbiter on the scope (ask:495-T52-close-scope, about 0.3 min and 35,000 tokens by its own count) is left out of the table.

By builder: the first 12.9 min, 27 turns, 6,209,315 tokens, ended at 302,500 tokens of context (cap 300,000); the second 11.5 min, 12
turns, 1,350,405. By agent type of the close-out (agents / min / turns / tokens): verdict-apply 6 / 9.0 / 30 / 696,609; close-out-runner
28 / 9.0 / 60 / 684,956; fix-reader 3 / 4.4 / 16 / 643,415; process-drift 2 / 2.8 / 7 / 315,900; process-format 4 / 2.2 / 8 / 201,424;
claims-triage 2 / 0.5 / 4 / 61,823.

- Findings by format run: 21, 2, 0; the closing run 0. The facts reader completed 3, 1 and 1.
- Drift: run 1, 47 claims: 37 IN-STEP, 9 DRIFTED, 1 CANNOT-TELL; run 2, 4 claims, all DRIFTED. The drifted code was filed as 495 T56 to T59.
- Stopped once, at the record: `make procedure-close` refused two other idents' `refs.json`, written by the coordinator's older tool in the
  hour 495 T45 landed, and one test file whose Asserts line the conversion extended. A round arbiter waived the three.
- The session ran the last steps by hand, as in trial 7. The scope check's gap is filed as a task of 495.
