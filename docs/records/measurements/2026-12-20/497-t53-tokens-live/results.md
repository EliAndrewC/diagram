# The compiler tokens alone, its first 8 h live (497 T53, 2026-12-20)

Load this file when: you are judging whether 494 T22's token policy (`rust/gate/crates/rustc/src/rustc/slot/policy.rs`, no places,
idle tokens lent) stands at its falsifier in `docs/process/audits/build-slot/part-3.md`, or re-measuring it.

Window: 2026-12-20T07:06:19Z to 15:06:19Z. 494 T22 reached `develop` at 07:06:19Z (its first `develop` reflog entry holding 213059fdaa,
c300d0cd4c; the commit's own time, 04:54:58Z, is earlier). No `~/.cache/l7r-build-slots/policy` file stood, so the policy was `tokens`
throughout. 2,250 builds and 2,630 samples.

Commands, from a tree's root, with 494 T22's own scripts (`../494-t22-slots-or-tokens/`): `extract.py <out.json> 2026-12-20T07:06:19
2026-12-20T15:06:19`, then `memory.py <out.json>`; `hourly.py <out.json> 2026-12-20T07:06:19` (here) splits the waits by hour and lists
the samples over 9 GiB. The same `extract.py` was run over the two earlier windows for a like-for-like figure. Output: `out.txt`.

## Waits for a slot or token

| window | hours | builds | minutes waited (all `slot-wait` lines) | an hour | tied to a build | a build |
|---|---|---|---|---|---|---|
| before the express lane, 2026-12-19T01:35Z to 13:35Z (489 T47's window) | 12 | 4,100 | 2,231 | 185.9 | 2,220 | 32.6 s |
| the express lane, 2026-12-19T18:21Z to 12-20T04:25Z (494 T22's window) | 10.07 | 3,756 | 2,337 | 232.2 | 2,233 | 37.3 s |
| the express lane, 2026-12-19T19:00Z to 12-20T07:00Z (497 T05's A) | 12 | 4,706 | 2,364 | 197.0 | 2,271 | 30.1 s |
| **494 T22 live, this window** | 8 | 2,250 | **1,078** | **134.8** | 973 (121.6 an hour) | 28.7 s |

- Long (wide) builds waited 686 min, short (lane) 152, critical 125 (`out.txt`). The hours ran from 58 to 227 minutes tied to a build;
  the 227 (13:06Z to 14:06Z) was 196 of wide builds.
- THE 130 BAR: on the falsifier's own words, 134.8 minutes an hour is NOT under 130. But the bar is "the figure before the express
  lane", and the same `extract.py` gives 185.9 an hour for that window; how the 130 and the task line's 193 were got is recorded
  nowhere (494 T22's results and plan section, 489 T47's and 497 T05's records searched). Tied to a build, 121.6 is under it. Against
  the like-for-like figures the live window waited 27% less an hour than the before and 32% to 42% less than the express lane.
- A build waited 28.7 s against 30.1 to 37.3 before: most of the fall an hour is the lighter load (281 builds an hour against 342 to
  392), not a shorter wait a build. The window also holds 497 T46's telling (on `develop` at 04:34Z) and 497 T91, not separated.

## Critical builds

125 minutes in 8 h (15.6 an hour) against 151 in 9 h (16.8 an hour) before it: not over.

## Memory

- No memguard kill (`oom_kill` 0 in 2,630 samples). Seven or eight rustc ran 63.9% of the time.
- At 8 rustc the container's anon memory was 4.65 GiB at p50, 5.50 at p90 (865 samples); each rustc adds about 0.20 (fit 3.10 + 0.203
  x rustc), against 0.175 before.
- Eight samples were over 9 GiB, all at 7 or 8 rustc, from 10:20:02Z to 10:22:24Z, at most 9.88 GiB used; in each an `l7r-gate measure
  tool-yield` stood on top at 2.05 to 2.93 GiB, so the falsifier's "nothing else over 1 GiB" does not hold and it is not met.

## The answer

The memory and critical clauses hold. The waits clause, read literally against 130, is crossed by 4.8 minutes an hour; read against
the figure it names, measured the same way, it holds by 51. Which reading stands is the session's to rule: the places are NOT taken
back here (`echo places > ~/.cache/l7r-build-slots/policy` does it).

Ruled 2026-12-20 (499 T54): the like-for-like reading stands, the bar restated as the before figure by this `extract.py` (185.9 an
hour) in `docs/process/audits/build-slot/part-3.md`; the places stay retired.
