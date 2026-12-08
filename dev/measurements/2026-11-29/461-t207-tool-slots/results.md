# The tool builds after 464 T62, and the slot they take (461 T207)

Read 2026-11-29, 22:54:20Z to 23:08:10Z (416 looks, every 2 s), after 464 T62 (22:25Z) moved the clone's gate, its `l7r-rust` and every
hook's guard to one shared build of develop's tip (`scripts/hooks/lib/tool-source.sh`). The brief asked what of T207's problem T62
left before anything was built. Method: T162's census (`../461-t162-builds/t162-census.py <out> 1500 2`, stopped at 14 minutes),
its report (`census.txt`), and `t207-split.py` (`split.txt`), which splits the tool-profile builds into a tree's own launcher
(`l7r-gate.sh`), the develop refresh (a cargo whose out-dir is under `~/.cache/l7r-tools`, the census's tree `?`) and the guard.
Load: 38-55 on 22 cores, four builders, the lane and the correctness tier running.

**The short answer.** T62 removed none of it and added a build. Unslotted tool builds were 24.6% of compiler looks before T62
(T162's census, 19:59Z-20:33Z) and 51.9% after:

| what builds | compiler looks | share | most at once | RSS at once, max |
|---|---|---|---|---|
| a tree's own `l7r-gate.sh` build (l7r-gate, l7r-rust, the others) | 869 | 43.8% | 16 | 4.01 GiB |
| the develop tools' refresh (464 T62) | 149 | 7.5% | 10 | 2.40 GiB |
| `l7r-guard.sh` (a non-hook call; a hook's call now runs develop's guard) | 12 | 0.6% | 1 | 0.59 GiB |
| slotted: checks (test, lint), pre-warm | 956 | 48.1% | - | - |

- T62 redirects only the CLONE's own make and the hooks; every builder's, check and lane tree's make still builds its own gate
  (on purpose: a candidate change is tested by its own tree's build), and each tree's sources move at every handout, carry and
  hand-in. The guard's builds fell (33 looks in 34 minutes before, 12 in 14 after) because hooks no longer build it.
- ONE build's peak: 11 rustc and 2.54 GiB (b2), 2.50 (t270), the refresh 2.40 - so a tool build is a WIDE slot's class (2.0 GiB a
  build in `slot.rs`' budget), not the small lane's (1.42 GiB at the most, in 1.6 GiB of room). Trees building tools at once: two
  in 78 looks, three in 30, four in 2.

**What was built.** Each of the three launchers takes a wide slot for its `cargo build --profile tool` (`scripts/hooks/lib/build-slot.sh`:
the same slot files, knobs and mark as `slot.rs`; the mark on its cargo; the slot let go before the tool is exec'd) and writes a
`Phase` line through the gate's writer - `slot-wait` where it waited, `tool-build` named for what it built - which `make task-time`
books as compile (`where_time/columns.rs`). The lane's rule is kept behind `L7R_TOOL_BUILD_SLOT=small` (a GUESS knob), for when the
waits cost more than the memory. The guard's detached build waits for its slot inside its own ceiling; the call that started it
waits only its own limit, as before.

Not measured here: the wait the wide queue adds to a make (its `slot-wait` lines will say, under `make task-time`).
