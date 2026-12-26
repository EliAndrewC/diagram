# 470 T100: which compiles run outside the build slots, and what the tree-level memory lines cost (measured 2026-12-04)

The question (470 T100, the GM 2026-12-04: "I'm just wondering what our RAM usage is if not compiling"). The session's reading of
32.6 h of samples (scratchpad `mem-idle-vs-compile.md`) found 7% of the samples with no slot held running rustc, the largest rise
among them (+5.63 GiB, 2.87 to 8.50, 2026-12-04 06:58-07:01Z, rustc 12 then 29). (1) Which compiles bypass the slots? (2) Should
the handout's memory line limit compiles (slots) rather than trees?

**The answer.** (1) None. That reading took the sampler's `held` for the build slots held, but `held` is the POOL TREES held
(`sampler.rs`, `builder_pool::read`). Joined to the slots' own start marks, 4,233 of the window's 4,240 compiling samples ran inside
a slot holder's span. The 7 that did not each had 1 or 2 rustc at 2.94 to 3.45 GiB, within 20 s of a slotted build's end: cargo's
`rustc -vV` probes, no compile. Every burst ran under its slots: the 8.50 GiB peak was the land tree's `make done` (the lane-155
fix-up's `beside` gate, which `lane.jsonl` logs as `beside`, not `run`, so the session's join missed it) with two wide holders and
the small lane. (2) The tree-level memory lines are not the throughput lever: in 32.6 h they delayed handouts by 25.6 task-minutes
in all (below).

## The window

2026-12-03T03:43Z to 2026-12-04T12:20Z, the session's: 10,880 sampler rows. The slot marks (`~/.cache/l7r-build-slots/holds.jsonl`,
470 T49) start 2026-12-02T19:13Z, so they cover it.

    cd /diagram/.git && python3 -I <this dir>/bypass.py ~/.cache/l7r-build-slots/holds.jsonl l7r-events \
      l7r-events/samples/mem-samples.1.jsonl l7r-events/samples/mem-samples.jsonl builder-pool.log l7r-lane/lane.jsonl \
      2026-12-03T03:43:00Z 2026-12-04T12:20:00Z     # -> out.txt

## (1) The compiles against the slots (`out.txt`, item 1)

- **Join.** 10,687 marks; 153 that no `Phase` line closes were each given 60 s (a GUESS; they are killed or still-running holders).
- **Outside every slot span.** 12 of 4,240 compiling samples at 5 s of slack, 7 at 20 s. Each was 1 or 2 rustc at 3.54 GiB at
  most, beside a slotted build's end or a `make` with no build (`cover-run`'s end, `land`'s cheap pass, a tool check that compiled
  nothing). Nothing to put under a slot.
- **The session's "no slot" bucket.** 1,000 compiling samples held no pool tree, and 1 of them was outside every slot span. They
  were the lane's own gates (`land`), the correctness tier (`check`), the coordinator's tool builds and a tier-cycle agent's
  `/tmp` clone, all slotted.
- **The three highest peaks, with the slots live at each.**

| sample | GiB | rustc | slot holders |
|---|---|---|---|
| 2026-12-04T07:01:50Z | 8.50 | 29 | wide: `land` `make done` cover-build (6 crates); wide: a tier-cycle agent's tool build; small: `land` lint |
| 2026-12-04T12:11:11Z | 8.37 | 11 | room: `land` workspace cover-build (32 crates); wide: b1 pre-warm; wide: the coordinator's tool build; small: `land` lint |
| 2026-12-04T06:00:22Z | 7.45 | 11 | room: `land` workspace cover-build (32 crates); wide: `check` tool build; small: `land` lint |

Both peaks over 8 GiB are a `land` gate's coverage build beside two other holders. 470 T69's line reopens past 8.6 GiB, which none
reached.

## (2) What the tree-level memory lines cost (`out.txt`, item 2)

- **The handout's line** (`builder_tree/memuse.rs`) refused 2 handouts: 470 T73 at 6.41 GiB (line 5.51), taken 2.9 min later, and
  463 T032 at 6.33 (line 6.14), taken 2.0 min later. Its 2 yields to a lane repair (5.0 and 1.0 min) are that rule's intent.
- **The sampler's memory step-down** of `builders-auto` (9 of 15 step-downs) held 2 handouts back, by 10.1 and 10.6 min.
- **Beside them:** the slot-wait step-down held 3 (13.9, 6.4 and 4.3 min), the process slots 1 (8.3 and 2.6), and the ceiling of
  4 held 1. `builders-auto` sat at its ceiling of 4 for 28.66 h, at 3 for 3.44 h and at 2 for 0.52 h.

The two memory lines on trees thus cost 4.9 + 20.7 = 25.6 task-minutes in 32.6 h. That is the most that moving the line from a
tree's handout to a slot's start could win, before what the slot-start wait would add back.
