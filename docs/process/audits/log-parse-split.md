---
kind: adopted
title: the pool and lane logs parsed in parts on threads of their own
for: make builder-next, the pool-idle Stop and every other reader of the pool's log and the lane's log wait less on their parse: lane_log::lines_of cuts a text past twice PART_BYTES into at most MOST_PARTS parts at line ends and parses each on a scoped thread, the same values in the same order; the ranking's parsed logs are freed on a detached thread at its end (facts::Reads::into_texts)
measured: 2026-12-05
measurement: a timing test in the l7r_shared test build (opt-level 2) over the live logs, two runs each, under load 20-30 on 22 cores. builder-pool.log (1.6 MB, 9,359 lines): one thread 16.8-34.2 ms to parse, 5.9-8.7 ms to drop; eight parts 3.5-4.3 ms. l7r-lane/lane.jsonl (3.0 MB, 9,708 lines): one thread 22.7-32.5 ms, drop 7.6-13.6 ms; eight parts 4.9-6.0 ms. Beside it, a parse keeping only a list of the fields read measured 12.2-18.0 ms with a 3.5-7.0 ms drop and was not taken (its whitelist reads Null where a later reader adds a field). The task line's figures: 246M instructions to parse and 64M to drop, 0.31 of make builder-next's 1.17G (callgrind 2026-12-05); the split does not lower that count, which sums every thread. The task line's target, make builder-next under ~200 ms, timed after the split (fix-up r264, review finding f280, 2026-12-06 00:10Z, load 32-35 on 22 cores, the live logs at 1.67 MB / 9,483 lines and 3.09 MB / 9,867 lines): `make builder-next` 1.80-5.74 s over five runs, the l7r-gate binary alone 1.26-2.10 s over five - NOT met; the before figure is 470 T135's 0.9 s at load 37-40, not timed again here (it needs a tool build of the base), so the split's share of the command's wall time is unmeasured
command: make builder-next, timed; or a timing test calling lane_log::parse_lines and a one-thread parse over <git common dir>/builder-pool.log and l7r-lane/lane.jsonl
falsifier: under the machine's usual load the split parse is no faster in wall time than one thread, or a log's parse grows slower than one thread for a file just past two parts (thread starts outweighing the work)
threshold: the eight-part parse at most half the one-thread time over the live logs (measured a fifth); a file of twice PART_BYTES no slower split than whole (GUESS)
cost: none booked; a ranking or Stop starts up to sixteen short threads, one more at the ranking's end
last-audited: never
cadence-days: 60
covers: PART_BYTES
covers: MOST_PARTS
---

470 T142. The task line offered a typed parse of the fields read or a cache keyed by size and mtime. Every reader of the two
logs takes serde_json Values (lane_log's states and batches, the queue's facts, the policy's on_main and repairs), reading
fields across many modules, so a typed parse means a field list each later reader must remember to extend, and a cache of the
logs must still be deserialized into the same values. The split keeps the values byte for byte and cuts the wall time; the
instruction count the task measured is unchanged. The second parse of both logs in builder_queue::remember::on_lane, where a
remembered SCHED_OK holds a pick, was left and filed as 470 T145.

470 T154 (review finding f280): `make builder-next` timed before and after on tools built from each ref, interleaved at one
load (2026-12-06 01:13Z, load 19-34 on 22 cores, eight rounds): before T142 (`a4744f155c^`) best 1,329 ms, median 1,739; T142
(`a4744f155c`) best 1,275, median 1,543; the base after T143 and T148 (`735c483c79`) best 1,148, median 1,640; through make best
1,145, median 1,776. The split's saving is within the run-to-run spread, and the ~200 ms target is not met: the command is
CPU-bound (user time 1.1-1.9 s) on 2.3-2.6G instructions, most of them the ranking itself (`policy::ranked` 46%,
`repairs::open_in` 25%), so the target would need an order of magnitude less work, not a faster parse. Closed at this measured
state; the figures and method are `docs/records/measurements/2026-12-06/470-t154-builder-next/results.md`, the three callgrind runs
`docs/records/measurements/2026-12-06/callgrind-470-t154-builder-next/`.
