# Where a builder tree's l7r-gate build seconds go (499 T50, 2026-12-20)

The question (`specs/499-lane-builder-followups-7/tasks.md`, T50): 499 T32 (`../499-t32-gate-link/results.md`) rebuilt the whole
`l7r-gate` binary after a one-line body edit in 5.2 to 56.4 s (`-j 4`). 499 T31's builder-tree builds took a median 172 s. Where do
the rest of the seconds go? For each build: the crates cargo recompiled, the jobs it got, its wait for a slot, and whether the tree's
cargo state was older than its last served binary.

**Corrected by 499 T58** (`../499-t58-manifest-rebuilds/results.md`):
- `builds.py`'s `ts()` reads the Phase lines' UTC times as local (`TZ=America/New_York`), 18,000 s late. `heads.py` so took each
  tree's HEAD five hours after its build.
- Wrong, re-run by 499 T69 (`../499-t69-base-move-utc/results.md`): the classes by base move, the base-move seconds (1,573 s,
  6,661 s; now 2,879 s and 11,625 s), the 9,239 s split (now 10,567 s) and the crowding price (33,675 s; now 33,453 s).
- The census's crates past the content were the hand-ins' moves onto `staging`'s tip, not the manifests.

## Method

Nothing compiles in this tree. Every figure is read from the logs, copied first to `/tmp/499-t50-logs/` (the event logs
`.git/l7r-events/*.jsonl`, the sampler's `samples/mem-samples.jsonl`, `~/.cache/l7r-build-slots/holds*.jsonl` and the tool store's
`asks.log`). The scripts beside this file read those copies, in this order: `builds.py`, `heads.py`, `moved.py`, `classes.py`, `edits.py`,
`model.py`, `conc.py`, `served.py`. Their outputs are the `.txt` files here. `rows.tsv` holds one line per build.

- **The builds.** Every `Phase` line of step `tool-build`, binary `l7r-gate`, in a builder tree (`/diagram/.worktrees/b*`) starting on
  2026-12-20 UTC: **208 builds**. A line's span is cargo's own run (`l7r-gate.sh` stamps `t0` after the slot is taken).
  - T31 counted 44 from `asks.log`, 12:16Z to 21:27Z. `asks.log` has a line only when the tool store is on and the build is kept.
    The Phase lines count every build, including the 10 that failed (exit 101). There are 74 in T31's window, 13,921 s.
- **The slot wait.** The same call's `slot-wait` Phase line, joined by tree, ending 0 to 5 s before the build's `t0`. 190 of 208
  builds have one. It covers the wait for a slot and for the first compiler token (`build-slot.sh`'s BUILD_SLOT_T0/T1).
- **What cargo had to recompile, by content** (an ESTIMATE; the log names no crate):
  - *The base move.* The tree's HEAD at the build, from its reflog (`.git/worktrees/b<N>/logs/HEAD`). It is compared with the HEAD
    at that tree's previous green build. The keyed files changed between them (the tool store's rule: no tests, guides or `.md`)
    are mapped to their crates on T31's crate graph (`../499-t31-gate-split/graph.json`). Each changed crate counts together with
    every crate of the binary built on it.
  - *The edit.* The crates changed by the task's own commits (subject `<feature> T<n>`, against their first parent), with every
    crate built on them. This is the whole task's diff, so it is an upper bound on what any one build of the task carried.
  - 16 builds have no reflog (b4 before its 22:39Z re-creation, and b9, removed). 3 have no earlier green build. 22 builds' tasks
    have no commit.
- **The expected seconds.** `1 s + 0.170 s per thousand keyed lines rebuilt`, from T32's `core` edit: 51.1 s for 301.0k lines at
  `-j 4`, mean of 3 builds at load 21 to 65. T32's `checks` and `land_hand_in` edits lie near the same line (20.4 s for 85.4k
  lines, 6.0 s for 33.9k).
- **The jobs** a build got are not logged per build.
  - *Crowding.* The day's 9,578 compiling Phase spans (build, check, lint, prewarm, tool-build, cover-build, guard-cases, any
    tree) give, for each gate build, how many other compiles ran beside it on average over its span (`conc.py`).
  - *The live census.* For the jobs themselves, and the crates actually recompiled, a census ran for an hour (see below).
- **The served state.** A build whose slot call was told `the last build was another tree's` (`l7r-gate.sh`: the tree's
  `<binary>.served` stood). The same set again from `asks.log`: the tree's previous `l7r-gate` ask was `served` or `waited`.

## The day's 208 builds

44,208 s of cargo (12.3 h), median 173 s, plus 20,749 s waiting for a slot (median 38 s, 90th percentile 257 s).

| class | builds | cargo s | median | p25 | p75 | slot wait s | load | machine rustc |
|---|---|---|---|---|---|---|---|---|
| base unchanged since the tree's last green build | 107 | 20,033 | 124 | 38 | 272 | 13,521 | 25.7 | 7.0 |
| base moved, under 25% of the binary to rebuild | 2 | 323 | 161 | 88 | 235 | 21 | 28.7 | 6.8 |
| base moved, 25-75% | 7 | 1,552 | 175 | 115 | 371 | 1,191 | 31.3 | 7.5 |
| base moved, over 75% | 62 | 15,199 | 218 | 106 | 316 | 4,529 | 23.4 | 7.5 |
| the last build was another tree's (served) | 5 | 1,212 | 264 | 143 | 278 | 416 | 28.4 | 7.0 |
| base unknown | 15 | 3,963 | 220 | 54 | 327 | 914 | 42.8 | 7.0 |
| failed | 10 | 1,926 | 209 | 77 | 243 | 157 | 39.3 | 7.0 |

By make target: builder-done 69 builds (18,634 s, 4,789 s waiting); none named 35 (8,185 s, 7,970 s); builder-checks 47 (7,313 s,
3,239 s); decide 30 (5,296 s, 2,731 s); process-refs 5 (1,659 s).

### Against what the rebuilt crates should cost (`model.txt`)

| class | builds | cargo s | expected at -j 4, base and edit | of it, the edit alone | median cargo / expected |
|---|---|---|---|---|---|
| base unchanged | 107 | 20,033 | 3,482 | 3,471 | 5.16 |
| base moved >75% | 62 | 15,199 | 3,838 | 2,395 | 3.55 |
| base moved 25-75% | 7 | 1,552 | 385 | 306 | 2.76 |
| base moved <25% | 2 | 323 | 57 | 52 | 11.2 |
| served | 5 | 1,212 | 70 | 66 | - |
| unknown, failed | 25 | 5,889 | 1,407 | 1,377 | 3.5 |
| **all** | **208** | **44,208** | **9,239** | **7,666** | |

- **The edit's own rebuild** is at most 7,666 s of the 44,208, at T32's `-j 4` rate.
- **The base moving under the tree's cargo state** adds 1,573 s at that rate. 69 builds found more than a quarter of the binary
  to rebuild for it, mostly `builder-done` building on staging's tip.
- **The other 34,969 s** are the builds running slower than T32's rate on the same crates.

### Crowding: the jobs a build got (`conc.txt`)

Other compiles running beside each build, mean over its span:

| other compiles beside it | builds | cargo s | expected at -j 4 | median cargo / expected |
|---|---|---|---|---|
| under 1 | 8 | 529 | 433 | 1.14 |
| 1 to 2 | 10 | 1,058 | 344 | 4.18 |
| 2 to 3 | 33 | 5,048 | 1,276 | 3.45 |
| 3 to 4 | 35 | 6,911 | 1,720 | 3.52 |
| 4 or more | 122 | 30,663 | 5,466 | 4.79 |

- **Alone, a build runs at T32's rate.** The 8 builds with under one other compile beside them ran at 1.14 times it.
- **Crowded, it runs 3.5 to 4.8 times slower.** 200 of 208 builds had company: a median 4.4 other compiles. The sampler counted a
  median 7 rustc on the machine during them: the pool's 8 tokens, shared. Load was a median 27.6 on 22 cores.
- **Priced:** the cargo seconds past 1.14 times the expected cost are **33,675 s** (561 min) this day.

### The served state (`served.txt`)

5 builds followed a served binary: b7 at 13:05, 13:22 and 13:59 (497 T90 itself, 461, 278 and 264 s), b2 at 15:24 (143 s) and b5
at 18:42 (65 s). `asks.log` gives the same 5 of the 87 builder builds after the store began. Their 1,212 s are 3% of the day. The
store did not leave many trees' cargo state stale. Where it did, the build was told wide, as 497 T90 meant.

## The live census, 23:02Z to 00:02Z

`make census SECONDS=3600 EVERY=2 OUT=/tmp/499-t50-census.jsonl`: every compiler process, its tree, profile and crate, every
2 s. Its tables are in `census_report.txt`. `census_builds.py` groups each tree's tool-profile rustc into builds (`census_builds.txt`).
`census_join.py` joins them to their Phase lines and to the content estimate above (`census_join.txt`; the event logs copied again
at 00:02Z). A crate compiling for under 2 s can fall between two looks, so the crates seen are a lower bound.

The 9 builder-tree `l7r-gate` builds of the hour:

| tree | start | make | cargo s | slot wait s | told | crates seen | crates the content asks | seen outside it | jobs, mean (max) | compilers on the machine |
|---|---|---|---|---|---|---|---|---|---|---|
| b2 | 23:07:14 | builder-checks | 75 | - | newer: lane_batch | 42 | 52 | 0 | 3.3 (8) | 7.0 |
| b4 | 23:07:57 | builder-done | 69 | 28 | newer: Cargo.lock | 10 | 0 | 10 | 1.7 (4) | 7.9 |
| b3 | 23:10:12 | builder-done | 104 | 26 | newer: Cargo.lock | 37 | 13 | 25 | 3.8 (7) | 7.1 |
| b3 | 23:15:47 | builder-done | 73 | 11 | newer: checks/Cargo.toml | 28 | 13 | 17 | 3.7 (7) | 5.8 |
| b3 | 23:18:48 | builder-done | 33 | 1 | newer: checks/Cargo.toml | 16 | 13 | 6 | 1.9 (4) | 4.6 |
| b7 | 23:28:02 | (none) | 422 | 35 | a listed source is gone | 41 | 53 | 0 | 4.3 (7) | 7.9 |
| b1 | 23:36:50 | (none) | 153 | 69 | newer: Cargo.lock | 25 | 26 | 2 | 2.0 (4) | 5.9 |
| b2 | 23:41:07 | builder-done | 109 | 10 | no record of a green build | 47 | 52 | 0 | 3.2 (7) | 6.8 |
| b2 | 23:52:04 | builder-done | 114 | 45 | newer: lane_batch | 40 | 52 | 0 | 2.2 (3) | 8.5 |

- **The jobs a build got**: a mean 2.9 rustc of its own at a look (1.7 to 4.3), never more than 8. The machine ran a mean 6.8
  compilers at those looks. T32 built at `-j 4` outside the token pool.
- **Crates past the content.** In 4 of 9 builds cargo compiled 6 to 25 crates that the changed files' closure does not reach. All 4
  followed a manifest edit (`Cargo.lock`, or `checks/Cargo.toml` for 497 T06). b3's three builds of 497 T06, a `checks` edit, compiled
  37, 28 and 16 crates. A `checks` edit reaches 13. The other 5 builds compiled what the content asks.
- **The one-line rate understates a real change.** b7's build (499 T28, a base move over the whole binary, 369k lines) held 4.3 jobs
  and still took 422 s, against 64 s at T32's rate. T32's edits changed one body line, so the incremental cache kept nearly every
  dependent's code. A base move or a multi-file edit changes many function bodies, and less of the cache is kept.

## What it shows

1. **Most of the gap is past what the crates rebuilt explain at T32's rate.** At T32's one-line `-j 4` rate those crates cost 9,239
   of the day's 44,208 s. The rest comes from three sources these logs cannot separate:
   - *Crowding.* Builds alone ran at 1.14 times T32's rate. Builds with company ran at 3.5 to 4.8 times, and held a mean 2.9 jobs.
   - *Edits bigger than one line.* b7's base-move build took 422 s at 4.3 jobs.
   - *Crates rebuilt past the content after a manifest edit.* 4 of the census's 9 builds.

   33,675 s is past 1.14 times the modeled cost. Slot waits add 20,749 s.
2. **The base move.** 69 builds (a third) found over a quarter of the binary to rebuild for commits landed since the tree's last
   green build. Their cargo seconds, times the base move's share of their rebuilt lines, come to 6,661 s. The pre-warm builds the
   test profile only, never the tool profile.
3. **The served state is rare.** 5 builds, 1,212 s.
4. **T31's 44 builds were a subset.** The Phase lines count 208 builder-tree builds that day, 74 of them in T31's window. Its
   8,310 s is 13,921 s by the Phase lines. The whole day is 44,208 s.

## Levers filed

| task | lever | priced |
|---|---|---|
| 499 T55 | each tool build's Phase line names the crates cargo recompiled and the most tokens it held | none: it makes this question a read of the log |
| 499 T56 | the handout's pre-warm builds the tool profile's `l7r-gate` too | 6,661 s (111 min) a day, a ceiling |
| 499 T57 | trial: a builder's `l7r-gate` build takes the pool's tokens ahead of test, lint and pre-warm builds | 33,675 s (561 min) a day, a ceiling; tokens move from other compiles |
| 499 T58 | measure why a manifest edit rebuilds crates outside its closure | unknown: 4 of 9 census builds, 6 to 25 crates each |

## Limits

- **The crates recompiled per build are estimated from content.** The reflog gives the base, and the task's whole diff stands in
  for the edit. An uncommitted edit that was later dropped, or a file's time moved with its content unchanged, would rebuild crates
  that this count does not see. The census is the direct check, over one hour.
- **The expected rate is T32's three `core` builds at `-j 4`**, under load 21 to 65. Each was a one-line edit, so the rate is
  a floor for a real change.
- **The census is one hour**: 9 gate builds, at 2 s a look.
- **Only 8 builds ran alone.** The 1.14 rests on few.
- **The jobs a build held are not logged.** Crowding is counted from the other compiles' spans, not from the tokens held.
- **Today's crate graph** is used for the whole day. That includes builds before 497 T92's split at 18:19Z.
