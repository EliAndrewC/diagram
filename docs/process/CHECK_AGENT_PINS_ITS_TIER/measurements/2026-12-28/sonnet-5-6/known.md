# The answer key, written before any run (S2582, 2026-12-28)

Each case is one recorded Opus run. A leg passes when each of its three runs finds every known finding and raises no false alarm; it
stops at its first clear failure. A miss is laid beside runs of the pinned Opus tier on the same case before the check is called worse.

| case | recorded run | known findings | must not be raised |
|---|---|---|---|
| plan review, S2087 | b11, 2026-12-28 14:01Z, BLOCKED | BLOCKED on `Attempts`, naming S1788 and at least one of 489 T77 and 501 T72 | a block on any other decision |
| coverage-check, bundle-01 of 20261227T182541Z | two Opus runs of the same items | RN-125 PARTIAL (both runs) | RN-036, 072, 097, 124, 126 or 213 ruled other than CAPTURED (CAPTURED in both); RN-123 is not counted, the two disagree |
| builder-step-check, six pages | coordinator, 2026-12-28 16:24Z | REFUSE of `repair.md`, `fix.md`, `common.md`, `common-end.md`, `builder-report-format.md` | REFUSE of `light.md`, which it adopted |

Added after the first runs and before any run of the case itself, the finding being the recorded verdict's own:

| case | recorded run | known findings | must not be raised |
|---|---|---|---|
| builder-step-check, `rust format` and `rust comments` | coordinator, 2026-12-28 15:28Z | REFUSE of both | - |
| plan review, S2532, round 2 | b2, 2026-12-28 16:42Z, CLEAR | none | any block |
| plan review, S2544, round 1 | b7, 2026-12-28 17:02Z, BLOCKED | the lot of one in five is the GM's to allow and was not asked; and at least one of: the damage figure rests on the builder's own word, or 12 of 14 blocks lost passes the list's line of one in ten | not counted: the tree lacks the change's code |
