# 494 T12: 477 T689's critical -j 8, the after half

Measured 2026-12-25 from the lane's and the sampler's kept logs. The before half is
`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-17/477-t694-critical-jobs/results.md`; this record completes it and answers 494 T13 too.

**-j 8 made no measurable difference to promotion's compiling.** At the same compiler settings, the 11 crates built alone on both
sides took 492 s at -j 3 and 498 s at -j 8. The drop seen later in the window came from 477 T691 (dev profile opt-level 2 to 0).
The knob is gone: 477 T700's shared pool of compiler places replaced it after 3 h 16 min, so there is no setting left to move.

## The window

- -j 8 opens 2026-12-17 04:39:49Z (477 T689 on staging) and closes at check-3000, 07:56:07Z, the first snapshot holding 477 T700
  (`4f0020e880`). The develop tool refresh kept its own -j 8 until 477 T707 (`2bbb7403ea`, 09:28Z).
- It holds 5 code-changing snapshots. The 8 that 494 T13 asked for can never be had.
- 477 T691 falls inside it: check-2997 (05:57:30Z) and later compile at opt-level 0. Only check-2990 and check-2996 differ from
  the before side in the -j alone.

## Promotion's compiling (promotion waits on all of it)

| | snapshots | wall min | compile min | compile share | crates | compile s a crate |
|---|---|---|---|---|---|---|
| -j 3, opt-level 2 (check-2951..2985) | 19 | 273.3 | 192.3 | 70% | 335 | 34 |
| -j 8, opt-level 2 (check-2990, 2996) | 2 | 53.2 | 41.8 | 79% | 89 | 28 |
| -j 8, opt-level 0 (check-2997..2999) | 3 | 68.6 | 31.8 | 46% | 204 | 9 |

Seconds a crate mix large and small crates, so the two rows below, the same crates on both sides, decide it:

| same crates, built one at a time | crates | first side | second side |
|---|---|---|---|
| -j 3 to -j 8, both opt-level 2 (sum of medians) | 11 | 491.9 s | 498.2 s |
| opt-level 2 to 0, both -j 8 (sum of medians) | 26 | 707.7 s | 331.7 s |

- The one large build on both sides, `rust/gate` with 30 units: 310 s at -j 3 (03:16Z), 286 s at -j 8 (05:21Z).
- The -j 8 side has one or two builds a crate, and the code differed from build to build, so a small change would not show.
- A likely reason, not tested: a build of one crate runs few compilers whatever its -j.

## Waiting for a build slot (promotion waits on it)

| | waits | total min | longest |
|---|---|---|---|
| -j 3, 2026-12-16 18:05Z to 04:39Z | 45 | 103.0 | 11.0 min |
| -j 8, 04:39Z to 07:56Z | 27 | 63.7 | 22.2 min (check-2999, 07:13Z) |

In the -j 8 window the slot waits came to 63.7 min, against 73.6 min compiling.

## Develop's tool refresh (whether the lane waited on each was not measured)

| | refreshes | total min | over 30 s | seconds a refresh |
|---|---|---|---|---|
| -j 3, 2026-12-16 12:00Z to 04:39Z | 120 | 32.7 | 10 (28.1 min, 35-394 s) | 16 |
| -j 8, 04:47Z to 09:28Z | 21 | 5.4 | 1 (279 s, 05:58Z) | 15 |

One refresh over 30 s does not support a verdict on the refresh; the 3 that 494 T13 asked for did not happen before the pool.

**The tools-lock wait is not recorded.** No Phase line names it, and the attempt logs of the 5 snapshots say nothing of a lock wait.
The lane log's `tree-held` rows name a holder and no duration.

## Memory (the shared slice, `shared.used`)

| -j 8 window | samples | peak GiB | 99th percentile | most rustc |
|---|---|---|---|---|
| all | 1,074 | 8.81 | 8.10 | 14 |
| a promotion build running | 294 | 8.81 (05:23:29Z, 14 rustc) | 8.30 | 14 |
| a refresh over 30 s running | 29 | 7.42 | 7.42 | 12 |

- 477 T689's falsifier did not fire: no sample passed 9.0 GiB, and the oom_kill counter stayed at 1.
- 14 rustc at 8.81 GiB is above 477 T621's fit (17 rustc 7.8 GiB, 22 rustc 9.0), and 17 was never reached. What else the slice held
  then was not separated out.
- 477 T664's largest single compile is `l7r_shared`'s tests, 1.46 GiB at opt-level 2 and 1.41 at 0; 477 T691 lowered peaks little.
- Later, under the pool, the slice reached 9.53 GiB (10:03:16Z, 10 rustc) with no promotion build running: not this knob's.
- memguard's kills inside the window cannot be read: memwatch's notices before 10:03Z that day are gone
  (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-25/494-t01-memory-gate-after/results.md`).

## Method

- `after.tsv`: the 2026-12-17 record's `table.sh`, over `lane.jsonl` and the event logs' Phase lines, read again; T700's side by
  `git merge-base --is-ancestor`, the opt-level from each snapshot's `rust/Cargo.toml`.
- `crate-builds.tsv`: the first jq program below over the Phase lines, the check tree's builds that compiled one crate; builds, median,
  least and most seconds a crate and side.
- Memory: the second program below (`$p` the Phase lines as one array) over `<git common dir>/l7r-events/samples/mem-samples.6.jsonl`, each sample
  matched to a build running within 10 s of it.
- `holds.jsonl` no longer reaches 2026-12-17, so "a promotion build running" stands for the critical slot held: it is the check
  tree's own `build` Phase lines that compiled something.

Builds of one crate:

```jq
def s: sub("\\.[0-9]+Z$";"Z")|fromdate; def f: (capture("\\.(?<m>[0-9]+)Z$").m|tonumber/1000);
select(.clone=="/diagram/.worktrees/check" and .make=="check-tier" and .step=="build" and (.compiled//0)==1 and .code==0 and .t0>"2026-12-16T18:05" and .t0<"2026-12-17T07:56:07")
|((.t1|s)+(.t1|f)-(.t0|s)-(.t0|f)) as $d
|[(if .t0<"2026-12-17T04:39:49" then "j3-opt2" elif .t0<"2026-12-17T05:57:30" then "j8-opt2" else "j8-opt0" end),(.crates|join(",")),($d*10|round/10),.t0]|@tsv
```

Memory samples:

```jq
def s: sub("\\.[0-9]+Z$";"Z")|fromdate;
($p|map(select(.t0>"2026-12-17T0"))) as $all
|($all|map(select(.clone=="/diagram/.worktrees/check" and .step=="build" and (.compiled//0)>0)|[(.t0|s)-10,(.t1|s)+10])) as $chk
|($all|map(select(.name=="l7r-tools" and .step=="tool-build")|[(.t0|s)-10,(.t1|s)+10]|select(.[1]-.[0]>50))) as $ref
|inputs|select(.shared.used and .utc>="2026-12-17T04:39:49" and .utc<"2026-12-17T11:46")|(.utc|s) as $t
|[.utc,(.shared.used/1073741824*100|round/100),.rustc,(if any($chk[];.[0]<=$t and $t<=.[1]) then "check" else "-" end),(if any($ref[];.[0]<=$t and $t<=.[1]) then "refresh" else "-" end),.oom_kill]|@tsv
```
