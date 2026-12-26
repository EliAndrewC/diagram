# 461 T01: the night's tokens by actor and kind (plan D12, FR-006 and FR-007) - part 2 of 2

Part 2 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The likeness test (D12; phase 5 reruns it)

    python3 -I $D/night-figures.py like $D/ref-0430-1429.json <W0> [<W1>] [--kept DIR] [--samples FILE ...]

- **The rule.** A window is LIKE the night when three things hold. Its wall span is at least `LIKE_MIN_H` hours (8). Its
  time-weighted trees held is within `LIKE_TREES_BAND` (0.5) of the night's 3.19. Its median load is within `LIKE_LOAD_BAND`
  (0.75 to 1.25) times the night's 14.1, that is 10.6 to 17.6.
- **The knobs.** All three are GUESS knobs (plan D12 and its knob table). They sit at the head of the script and are
  overridden from the environment.
- **The plan's silent point.** D12 says "eight hours or more of builder work". The plan does not say whether that is a wall
  span or tree-hours. The script takes the wall span and prints tree-hours beside it.
- **Given W0 only.** The script scans window ends from W0 + 8 h in 10-minute steps to the last sample, and prints the first LIKE
  window. Exit 0 means a window is LIKE, 1 that none is.
- **Shown both ways.** These are in `output-like.txt` (observed 2026-11-27, method: the five runs there):
  - The night against itself is LIKE.
  - 06:00Z to 14:29Z is LIKE: trees held 3.05, load 13.2.
  - 04:30Z to 11:30Z is NOT LIKE: its span is 7 h.
  - 2026-11-26T21:40Z to 2026-11-27T05:40Z is NOT LIKE: its load is 9.4.
  - From 09:45Z to the last sample (17:54Z) is NOT LIKE: trees held 2.06 and load 8.1.
  - The last two runs read the live sources, so they re-run only while the sampler's file holds those samples.
- **The reference.** `ref-0430-1429.json` is the night's reference: its trees held, load, and the task-time and landing figures.
  `ref-0200-1429.json` is the same over the whole window.

## For phase 5

- **The coordinator's repairs.** The night's repairs were the coordinator's own turns (T01, "Where the night's repairs sit"). A
  zero in the repair builders' row is not a zero repair cost.
- **Refusals before a gate.** The after figure is read from the same event-log rows, or from the lane log once D8 writes one.
  The two must be reconciled over one batch before they are compared.
- **Cross-blocking.** Read both windows after T33 lands, by the same tool. Before T33, a window's row is final only once every
  tree freed in it has been handed out again, and the after window undercounts if `make task-time` runs before that.
- **Finding the like window.** `like` with W0 alone holds W0 fixed and grows the end, so a quiet stretch just after W0 dilutes
  every later end. T31 steps W0 too: from phase 3's landing, by the same 10-minute steps, until a start gives a LIKE window.
- **Three trees or four.** D12's table, R3 and FR-010 say three trees. The pool held four, b1 included, and the likeness test
  reads trees held, not the count of trees.
