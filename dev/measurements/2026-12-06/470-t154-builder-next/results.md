# 470 T154: make builder-next before and after 470 T142, at the same load

Review finding f280 (batch lane-220): 470 T142's target, `make builder-next` under ~200 ms, was timed only after the change,
and its before figure was 470 T135's 0.9 s at a different load. This run times the command's tool built at three refs, back to
back and interleaved, so each round shares one load.

## Method

- Three builds of `l7r-gate` in the tool profile, each by `make callgrind ... REF=<ref>` (one kept source copy, the callgrind
  target), the binary copied aside after each build:
  - A: `1b3179e5a2` (`a4744f155c^`), before 470 T142;
  - B: `a4744f155c`, 470 T142 alone (the logs' parse split across threads, their drop moved to a thread);
  - C: `735c483c79`, this tree's base (T142 with 470 T143 and T148 after it).
- Each binary run through the launcher (`L7R_GATE_TARGET=<copy> L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh builder-next
  470-builder-throughput`), output to /dev/null, in rounds of A, B, C, then `make builder-next F=470-builder-throughput` in
  this tree, eight rounds, 2026-12-06 01:13:28Z to 01:14:39Z, 22 cores, the live logs at builder-pool.log 1,688,156 bytes /
  9,547 lines and l7r-lane/lane.jsonl 3,112,945 bytes / 9,997 lines.
- Then three more rounds of A, B, C under `/usr/bin/time` for the CPU time.

## Wall time (ms), eight interleaved rounds

| round | load | A (before T142) | B (T142) | C (base) | make builder-next |
|---|---|---|---|---|---|
| 1 | 21-23 | 2,906 | 1,542 | 1,323 | 1,570 |
| 2 | 20-21 | 1,537 | 1,403 | 1,953 | 1,982 |
| 3 | 19-20 | 1,776 | 2,145 | 4,695 | 3,231 |
| 4 | 21-22 | 1,701 | 1,544 | 1,148 | 1,234 |
| 5 | 21 | 1,329 | 1,275 | 1,202 | 1,145 |
| 6 | 20-21 | 1,437 | 1,325 | 1,327 | 1,345 |
| 7 | 20-30 | 2,774 | 4,423 | 3,993 | 3,187 |
| 8 | 30-34 | 4,844 | 3,588 | 2,560 | 2,417 |
| **min** | | **1,329** | **1,275** | **1,148** | **1,145** |
| **median** | | **1,739** | **1,543** | **1,640** | **1,776** |

CPU, three rounds at load 27-30 (wall / user / sys, s): A 3.40/1.92/0.59, 1.61/1.25/0.39, 2.25/1.78/0.42; B 1.42/1.13/0.44,
1.56/1.27/0.44, 2.26/1.77/0.50; C 1.58/1.34/0.44, 1.66/1.26/0.41, 2.37/1.76/0.46.

## Instructions (callgrind, one run each, this tree's data)

| ref | instructions | wall under callgrind |
|---|---|---|
| A `1b3179e5a2` | 2,553,424,494 | 39 s |
| B `a4744f155c` | 2,564,125,478 | 40 s |
| C `735c483c79` | 2,346,925,409 | 33 s |

The runs are in `../callgrind-470-t154-builder-next/<ref>/` (run.txt, self.txt, inclusive.txt). In C, `policy::ranked::ranked`
holds 45.8% of the instructions, serde_json's parse into Values 30.8% (much of it on the split's threads) and
`repairs::open_in` 25.4%. The count at A is more than twice 470 T135's 1.17G of 2026-12-05 on the same code path: the logs,
queues and open tasks it ranks have grown since, so the count is the data's as much as the code's.

## Reading

- 470 T142's split shortened `make builder-next` by little or nothing measurable: the best runs 1,329 ms before and 1,275 ms
  after (-4%), the medians 1,739 and 1,543 ms (-11%), inside the round-to-round spread (1.1 s to 4.8 s for one binary). The
  test build's 20-40 ms saved per log parse (dev/audits/log-parse-split.md) is about 2-5% of a run this size.
- The ~200 ms target is NOT met by any build: the best run of the base is 1,148 ms, 5.7 times it, and the command is CPU-bound
  (user time 1.1-1.9 s a run), its floor the 2.3-2.6G instructions of the ranking itself, not its I/O or the parse's wall time.
  Reaching ~200 ms would take an order of magnitude fewer instructions, not a faster parse of the same values.
- Closed as the measured state (the coordinator's direction for 470 T154: the session's Stop-speed thread ends with 470
  T135-T149, and no further speed task is filed).
