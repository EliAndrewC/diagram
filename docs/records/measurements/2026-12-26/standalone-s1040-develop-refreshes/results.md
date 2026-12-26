# Develop's tool refreshes after a critical build grows first (S1040, 2026-12-26)

Read 2026-12-26 about 05:10Z by `refreshes.py <from> <to>` beside this, its output in `out.txt`. Counted: each compile of the kept tools at a
commit of develop, started on a critical place - its mark in `holds.jsonl` joined to its `tool-build` Phase line within 2 s. The
minutes run from its start on that place, so its wait for the first place is not in them. Promotion and validation wait on a refresh; how much of
these minutes they stood still for was not measured.

| from (UTC) | to | marks | joined | median min | worst | second | sum | past 5.9 min | of them beside other builds |
|---|---|---|---|---|---|---|---|---|---|
| 2026-12-22T13:16 | 2026-12-24T13:16 | 89 | 81 | 2.29 | 21.1 | 20.4 | 347.4 | 19 | 19 |
| 2026-12-24T13:16 | 2026-12-25T22:16 | 94 | 93 | 2.71 | 32.6 | 26.0 | 420.0 | 22 | 22 |
| 2026-12-25T22:16 | 2026-12-26T05:00 | 78 | 78 | 0.05 | 16.5 | 10.5 | 137.6 | 9 | 9 |

- Before 497 T91: 22 joined, median 1.0, worst 13.2, second 5.9, 42 in all (`docs/process/audits/build-slot/part-5.md`).
- The first two days after T91 (2026-12-20T12:27Z on) cannot be read: the marks kept begin 2026-12-22T13:16Z. The first row is the nearest two days.
- The third row begins at S1716's commit, and 41 of its 78 refreshes grew by nothing and took under a minute, so its median is not beside the others'.
- 18, 11 and 12 other trees were building beside the worst of each row.

## Does it still wait for places others hold?

- The refreshes past 5.9 minutes grew by 3 places at the median in every row, at their peak; 4 of the 50 reached 7.
- For 19 refreshes past a minute, all since S1716, the compile seconds are known. The worst (16.5 min) kept 2.66 of its 3 places busy
  on average; the 5.9 min one of 04:05Z 2.52 of 3. Those two used nearly all they had, which fits being short of places. The 10.5 min one kept
  1.41 of 4 busy: more places would not have helped it much.
- So some still run short, and some are long for other reasons. No record says how long a refresh stood wanting a place, so the minutes lost to
  it are NOT KNOWN. How much was compiled is not recorded before 2026-12-25 either, so the rise over T91's figures is not laid to places.

## What it decides

- 497 T91's falsifier is met, 50 times over: worst 32.6 minutes against 5.9.
- Its remedy, the critical path's two places not lent, is built already for growth: since S1716 no build grows by places 0 and 1.
- What is still lent is place 1, as an ordinary build's first. Ending that would give a refresh nothing to grow by, since a refresh grows by
  neither of the two (`grown` in `slot/pool.rs`). It bears on the next critical build's start, which S1721 measures.
- The last row holds under 7 hours, too few to say what S1716 did to the refreshes.

## Checks on the figures

- Three marks read by hand (2026-12-23T13:03Z, 2026-12-25T06:43Z, 2026-12-26T02:46Z): each a tool build of a develop commit on the critical slot.
- Another total, every tool build of the coordinator's tree that compiled: 1,330.8, 594.3 and 138.2 minutes. It holds staging's refreshes and other
  runs' too, so it is a ceiling and not a match; the last row's lies within 1%.
- The largest refresh of each row is 6%, 8% and 12% of its sum: no one case makes the result.
- 9 of the 261 marks joined no line and are left out; 8 of the joined ended red.
