# The after census of 461 T213: pool trees running the shared tools' build (461 T214)

Read 2026-11-30, 00:43:45Z to 00:53:45Z (301 looks, every 2 s), about 70 minutes after T213 (91d8b44088, a pool tree whose
`l7r-gate`/`l7r-rust` sources match a kept good build of develop runs that build) reached develop. Every pool tree but
`diagram-backlog-review` carried it (`git merge-base --is-ancestor 91d8b44088 HEAD` in each). Load: the `builders` knob at 5
(00:19:30Z, 461 T159's step 5 re-run), 4 to 5 trees held (`make sampler-report SINCE=2026-11-30T00:43:43Z`), load median 27 on
22 cores, anon memory peak 4.05 GiB of 10.

Method: `make census SECONDS=600 OUT=<scratch>/t214-after.jsonl` (`census.txt`), then
`python3 -I docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-29/461-t207-tool-slots/t207-split.py` over it (`split.txt`) and over T213's before window
(`split-before.txt`, 23:19:54Z-23:29:52Z). `/proc/pressure/io` read every 10 s over the same window (`io-pressure.log`, 61 reads).
The tool builds named by tree and make from the `tool-build` and `slot-wait` Phase lines of `.git/l7r-events/*.jsonl`; each
tree's match against the kept builds by the `tools_same` compare run read-only per tree (`git diff --quiet <sha> --` plus
`git ls-files -o --exclude-standard --` over the binary's sources, each `~/.cache/l7r-tools/good*` newest first; `match-end.txt`,
read just after the window).

## The census against the before window

| what builds | before looks | before share | after looks | after share | most at once after | RSS at once max after |
|---|---|---|---|---|---|---|
| a tree's own gate launcher | 236 | 24.0% | 895 | 61.9% | 16 | 4.07 GiB |
| slotted: checks:test | 356 | 36.3% | 267 | 18.5% | 7 | 1.89 GiB |
| slotted: prewarm | 66 | 6.7% | 176 | 12.2% | 3 | 1.28 GiB |
| tools refresh (develop) | 41 | 4.2% | 73 | 5.0% | 9 | 1.69 GiB |
| slotted: checks:lint | 128 | 13.0% | 14 | 1.0% | 2 | 0.48 GiB |
| slotted: checks:cover | 41 | 4.2% | 20 | 1.4% | 3 | 0.92 GiB |
| guard launcher | 75 | 7.6% | 1 | 0.1% | 1 | 0.27 GiB |
| slotted: checks:test-counters | 39 | 4.0% | 0 | 0% | - | - |
| all compiler looks | 982 | | 1446 | | | |

Trees building tools at once (looks): before 0: 215, 1: 66, 2: 19; after 0: 113, 1: 158, 2: 28, 3: 2.

**The headline figure rose, and does not measure T213.** The own-launcher looks went 236 -> 895, but the window's own builds are
almost all trees whose tool sources DIFFER from every develop build - the case T213 leaves on the tree's own build by design:

| episode (tree, UTC, what) | looks | why it built its own |
|---|---|---|
| b2, 00:50:39-00:52:53, a land-crate test inside T211's `make rust-test` ran the real launcher; 15 crates, 136 s, 3.61 GiB | 598 | T211 edits the gate (an `l7r_shared` change rebuilds all 15); filed T218 |
| b1, 00:48:58 and 00:52:10, T620's builder | 110 | T620 edits a gate source (`match-end.txt`: dirty 1, match NONE) |
| check tree, 00:43:53 gate, 00:45:29 l7r-rust | 47 | staging's tips 39a7284140 (T215) and 49548201bb (T211) carry gate edits not on develop |
| check tree, 00:49:50-00:50:55, guard, gate, embed, browser, mode-a | 43 | variants are outside T213's scope (engines, the tree's own); its gate at a new staging tip |
| the clone, 00:47:08, `task-add`'s l7r-mode-a | 18 | a variant, outside T213's scope |
| t270, 00:47:47, T617's builder | 8 | dirty: 7 gate source paths |
| **b1, 00:44:32-00:45:28, `make builder-trees`, l7r-gate, 56 s** | **71** | **a MISS: the tree was parked at the clone's HEAD 8d1fe58469 after a hand-in, a commit no kept build matches; filed T216** |

So of 895 own-launcher looks, 71 (7.9%, 4.9% of all looks) were a build T213 was meant to remove and missed; 763 were trees with
their own tool edits or staging's; 61 were variants. The before window's 236 was not split this way (its trees moved
differently), so the two shares are not a before-and-after of T213's effect; the share is driven by which builders edit tools.

## The `.tools-same.*` hit rate

The stamp is written only on a fresh compare that matches and removed on one that misses (`tools_same`), and a kept-match call
writes nothing, so the stamps count trees whose LAST compare hit, not calls:

- At 00:43:43Z: 8 stamps in 4 trees (b1, b2, land, t269), both binaries each. At 00:54Z: 4 in 2 (land, t269); b1's and b2's were
  removed by their builders' tool edits (misses by design). One fresh compare hit just past the window (b2 l7r-rust, 00:53:59Z).
- land's stamps name 1d58993e0c, which is no longer among the 8 kept builds (evicted by 00:53Z: the refresh built 13 develop tips
  23:32Z-00:44Z, one per ~5.4 min, so 8 kept is about 43 minutes); its next stale call re-compares, matches nothing and builds its
  own. Filed T217.
- Pairs (tree, binary) matching a kept build just after the window (`match-end.txt`): 9 of 18 (the clone and b2 both binaries,
  t269 both, b1, b3 and the check tree l7r-rust); no match: land both (evicted), b3 and b1 l7r-gate (parked commit, b1 dirty),
  the check tree's gate (staging), t270 and t271 (dirty).
- The miss in the window that T213 should have taken: 1 (b1's 00:44 handout build), against 1 visible fresh hit; calls answered by
  a kept stamp are not logged (no line counts them: a hit rate per call needs a counter, not in T213).

## /proc/pressure/io over the same window (461 T159's stop: io full past 5%)

| | stalled, window | share of 610 s | avg10 median | avg10 90th | avg10 max | reads over 5% |
|---|---|---|---|---|---|---|
| some | 109.1 s | 17.9% | 13.8 | 33.6 | 43.5 | 56 of 61 |
| full | 65.4 s | **10.7%** | 6.9 | 25.1 | 32.3 | 38 of 61 |

From the `total=` counters (microseconds), first and last read. The 5 minutes before the window already stood at full avg300 8.93
at its first read, so the census's own 2-second /proc reading is not what puts it past 5%. **io full 10.7% is past T159's 5% stop
at five builders**; T213 did not bring it under (its own builds were not the window's load: see the table above).
