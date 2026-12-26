# The compile places never lent, a day after (511 T60)

Load this file when: you are judging or re-measuring the places never lent (`KEPT` in `rust/gate/crates/rustc/src/rustc/slot/policy.rs`),
or counting promotion's waits for a compile place.

**The answer.** `token-0` and `token-1` stay kept back from ordinary builds. In the day after 511 T14 promotion waited 4,320 s for places,
against 11,156 s on the busy day before it and 4,488 s on the quieter one. Builders waited 96 minutes an hour, against 159 and 68. Neither
half of the falsifier fired, but the first held by little, and other changes of the same day share in both falls.

## The days

T14 (`a24e7dc9fc`) reached `develop` at 2026-12-23T12:52Z (develop's reflog). The day after ends before the next change of the rule, one
idle place lent as a first, reached it at 2026-12-24T21:45Z. No `policy` file stood at either look, 2026-12-23T12:43Z and 2026-12-25T02:20Z.
Every `Phase` line of each window is read, none sampled.

| waits for a place | busy: 12-22T11:00Z to 12-23T11:00Z | quiet: 12-21T21:55Z to 12-22T21:55Z | after: 12-23T13:00Z to 12-24T13:00Z |
|---|---|---|---|
| promotion, `waits.py` | 10,284 s | 4,143 s | 568 s |
| promotion, every `slot-wait` line of its tree, `outside.py` | 11,156 s | 4,488 s | 4,320 s |
| promotion's longest single wait | 868 s | 365 s | 244 s |
| promotion's builds that compiled | 744 | 975 | 303 |
| ordinary builds (`extract.py`, `wide`), minutes an hour | 143 | 61 | 91 |
| short builds (`lane`), minutes an hour | 16 | 8 | 5 |

The two days before overlap by 10 h 55 min. `extract.py` counts only the waits it ties to a job: 4,024 of 4,955 minutes, 1,775 of 2,167,
and 2,326 of 3,010.

## `waits.py` no longer sees most of the waits

It counts a wait inside a `build` line's span. The builds joined into one cargo call wait first and open their `build` line afterwards
(2026-12-23T21:00:48Z: 175 s of waiting, the build's line from 21:03:43Z), so their waits fall out of it. `outside.py` counts every one:

| where the wait stands | busy | quiet | after |
|---|---|---|---|
| in a `build` span | 10,300 s | 4,173 s | 570 s |
| in no span | 596 s | 153 s | 2,416 s |
| before a tool's build | 279 s | 193 s | 728 s |
| in a `test` span | 0 | 0 | 620 s |

So 568 s must not be read against 4,143 s; 4,320 s against 4,488 s is the like pair.

## The falsifier (`docs/process/audits/build-slot/part-6.md`)

- **Promotion's waits not under the quiet day's.** Not fired: 568 s by `waits.py` as it is worded, 4,320 s against 4,488 s with every
  wait counted, 4% under.
- **Builders' waits more than a quarter up on the busy day's.** Not fired: 91 minutes an hour for ordinary builds, where 179 was the bar.

Keeping back `token-0` alone (the word `one`) or lending both (`all`) would buy ordinary builds a shorter wait at promotion's cost. Their
waits fell without it, so neither is taken.

## What this does not show

- **How much is T14's.** The builder count was 6 at the window's start and moved between 5 and 9 in it, after up to 9 the day before. The
  compiler places moved between 6 and 10 (`knob` lines of `lane.jsonl`). Fewer builds of promotion's compiled anything.
- **The hours at one setting.** From 13:00Z to 00:21Z the places stood at 8 and the builders at 6: ordinary builds waited 129 minutes an
  hour, against 145 in the same hours a day before.
- **Whether promotion waits less for its work.** Its waits were 0.29 of its compile minutes on the busy day, 0.11 on the quiet one and
  0.10 after.
- **What the 4,320 s waited on.** Not measured: another critical build on the two places is one candidate.

## To run it again

    python3 docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-22/502-t51-tier-joined/waits.py 2026-12-23T13:00Z 2026-12-24T13:00Z
    python3 docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/511-t60-lent-places-after/outside.py 2026-12-23T13:00Z 2026-12-24T13:00Z
    python3 docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/494-t22-slots-or-tokens/extract.py /tmp/<out>.json 2026-12-23T13:00 2026-12-24T13:00
