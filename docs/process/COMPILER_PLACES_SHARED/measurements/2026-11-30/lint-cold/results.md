# 461 T261: the memory of a COLD lint pass in the small lane

Measured 2026-11-30, 13:28Z-13:30Z UTC, in the pool tree `diagram-backlog-b1` (a measurement brief: no source file changed).
Since 461 T258 every clippy pass takes the one-wide small lane (`rust/gate/crates/rustc/src/rustc/lint.rs`, `Told::lane_with`),
a lane sized for a 1.42 GiB class (`dev/measurements/2026-11-26/small-build-memory/results.md`). Its one measured lint figure was
0.30 GiB, a pass told wide after a `core` edit (461 T249 `runs.txt`); a COLD pass - a target directory with no check units, so
every dependency, registry crates too, is checked from nothing at cargo's `-j` 22 - was unmeasured.

**The answer.** A cold pass is 0.38-0.58 GiB anonymous at its peak (two crates, one run each), 11-12 compilers at once, about 45 s,
no wait: well under the lane's 1.42 GiB class (2.4x headroom on the larger), so **the lane's width and budget stand; no job cap on
a told-wide pass and no cold pass sent wide.** The falsifier of `dev/audits/build-slot.md` ("a pass told wide seen over 1.42 GiB")
does not fire.

## Method

Recorded runs could not answer it: the sampler's 10 s samples are the whole container's (every tree's work mixed in), and the one
census on disk (`l7r-census/census-2026-11-29T225513Z.jsonl`) holds no cold lint. So ONE controlled run a crate, after checking the
shared cap had room: the `claude-containers.slice` (memory.max 10,737,418,240, shared by every Claude container) at 13:27Z held
anon 1.42 + kernel 1.12 = 2.54 GiB of its 10 (`memory.stat`, read through `host-diag`; never `memory.current`, which counts the
7.2 GiB of page cache); this container 0.90 + 1.04, the three others 0.20, 0.40 and 0.00 GiB.

`cold-run.sh` (this directory): a NEW empty `CARGO_TARGET_DIR` under `~/.cache/l7r-cargo-target/` (disk, not the tmpfs scratchpad,
whose pages the container would be charged; removed after; the gate honors the override since 451 T440, and its own tool build
keeps its own target), then `scripts/gates/l7r-gate.sh rust lint --crate <crate>` through the slots as any builder's lint, sampled
by 451 T355's `dev/measurements/2026-11-27/lint-memory/lint-sample.py` (the run's session read from `/proc` every 20 ms, RssAnon
and VmRSS summed, `clippy-driver` and `rustc` counted, the pass read from cargo's own words), and the container's `memory.stat`
anon + kernel every second beside it. Each run's Phase lines (`461-landing-lane.jsonl`): `slot-tell` code 1 (told wide: a first
lint in that target directory) and `slot-small` code 0 (the lane, taken with no wait, 1-7 ms) for each pass.

Crates: `rust/guard` (the largest warm pass of 451 T355, 344 MiB, and the regex stack) and `rust/gate` (the binary crate, 31
workspace path dependencies - every gate crate checked).

## Figures

| crate | pass | s | anon MiB peak | rss MiB peak | compilers at once max | linkers (build scripts) | units seen | load1 at start |
|---|---|---|---|---|---|---|---|---|
| rust/guard | targets | 45.12 | 594 | 1029 | 11 | 5 | 19 lib crates + its bin and tests | 10.15 |
| rust/guard | features | 0.47 | 34 | 80 | 0 | 0 | nothing | |
| rust/gate | targets | 44.02 | 387 | 1006 | 12 | 6 | 48 lib crates + its bin and tests | 20.30 |
| rust/gate | features | 0.13 | 34 | 79 | 0 | 0 | nothing | |

Container anon + kernel (every tree's work, not the pass's own): 2.03 -> 3.60 GiB max during the `rust/guard` run, 2.23 -> 2.34
during the `rust/gate` run (`t261-*.cg.txt`). Raw rows: `t261-*.tsv` (time, anon, rss, compilers, linkers, processes, pass);
logs `t261-*.log`.

## Limits

- One run a crate, two crates: the figure is a measured range, not a distribution. The larger peak (594 MiB) came from the crate
  with fewer units; the order of units and how many run at once move it, so a third crate could land elsewhere - but a 2.4x margin
  to 1.42 GiB is wide against a 1.5x spread between two runs.
- A spike shorter than the read gap is missed (largest gap 64 and 79 ms).
- Kernel memory per process is not readable; the container's kernel moved under 0.02 GiB in either run (1.01 GiB throughout).

## Commands

    timeout 20 /host-scripts/claude-diagnostics/client/host-diag '<anon and kernel of claude-containers.slice and each libpod scope, from memory.stat>'
    dev/measurements/2026-11-30/lint-cold/cold-run.sh dev/measurements/2026-11-30/lint-cold rust/guard
    dev/measurements/2026-11-30/lint-cold/cold-run.sh dev/measurements/2026-11-30/lint-cold rust/gate
