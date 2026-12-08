# 470 T134: the runners' tool rebuilds over 2026-12-05

Measured 2026-12-06 00:15Z by fix-up r264's builder (batch lane-220, review finding f279), from `<git common dir>/l7r-lane/lane.jsonl`.

## The status segment's sample line

`promotion: 5 waiting (rebuilding tools since 3:24)`: the correctness tier's runner between a `rebuild` line and its `rebuilt`
line. The lane runner's segment reads the same way (`validation: ... (rebuilding tools)`). The 3:24 is the time since the
`rebuild` line, as the task line's own example has it.

## Before 470 T134's lines (00:00Z to 23:33Z)

The runner writes its `stop` line ("the lane's tree's tool moved under this runner") only after the build is waited for, and its
`start` follows in the same second. So a rebuild's time lies BEFORE the `stop`: measured here as the gap from the same runner's
previous line to that `stop`. This is an upper bound: an idle runner's poll wait counts too.

| runner | tool-moved stops | median gap | total | longest |
|---|---|---|---|---|
| correctness tier (`"tier":"check"` lines) | 152 | 30 s | 8,119 s (135 min) | 374 s, the stop at 21:32:00Z |
| lane (lines with no tier; every writer's, so a looser bound) | 63 | 69 s | 7,918 s (132 min) | 722 s, the stop at 09:25:42Z |

The task line's case, check-1249: `moved` at 20:23:55Z, `stop` at 20:28:33Z, a gap of 278 s, with nothing of the tier's in
between.

## 470 T134's own lines (from 23:33:13Z)

`rebuild` and `rebuilt` pairs with the build's `seconds`, the first from 23:33:13Z (develop's tier runs 470 T134's code). By
00:11:28Z on 2026-12-06: 12 pairs, 11 the tier's and 1 the lane's. Five builds moved the tool: 2.2, 60.3, 0.0, 0.0 and 5.5 s; the
rest found it current, at 0.0 to 0.1 s. From now on, a day's rebuild time is the sum of `rebuilt` lines' `seconds` where `moved` is
true.

## How

`jq` over the lane's log: each line's `utc`, `tier` (or `lane`), `event`, and whether its `why` says "tool moved". Then `awk` takes,
per runner, the seconds from the previous line to each tool-moved `stop` (scratch `468-t230-gaps.tsv`). `grep '"event":"rebuil'`
reads the new lines.
