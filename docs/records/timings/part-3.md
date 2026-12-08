# `/diagram` iteration timings - part 3 of 3

Part 3 of [timings.md](../timings.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T38).

## 2026-08-25 - feature 131: first gate in the diagram repository (hand-recorded, not timings.py)

context: this container (22 threads, laptop), python 3.14, commit 4d2dbdbb in /diagram/.clones/aws

| run | tests | failed (known gitignored-artifact gap) | test phase | hooks-test |
|---|---|---|---|---|
| baseline, gm-assistant clone (`4ecdcedd`) | 3,464 passed | 2 | 223.6 s | 12 suites |
| rehearsal, throwaway extraction | 3,465 passed | 2 | 164.6 s (idle machine) | 12 |
| **real, `/diagram/.clones/aws`** | **3,465 passed** | **2** | 221.2 s (a webapp gate ran beside it) | **12** |

The +1 is `test_main_derives_main_repo_from_this_checkout_when_not_given` (feature 131's
`render_cache` change). The two failures are `test_every_live_pool_png_matches_its_own_svg_viewbox`
and `test_crown_fills_covers_every_recorded_crown`, which need pool renders a fresh clone does not
have (constitution XIII, the 2026-08-24 clause) - they pass once render-sync has run in main.
Nothing slowed: the wall-clock difference between rows is machine contention, not code.

## 2026-08-25 - feature 130 (CodeBuild merge gate): the local baseline (hand-recorded, not timings.py)

context: this container (22 threads, laptop), python 3.14.4, commit bdc43b97, detached worktree /tmp/base130

| run | tests | test phase | `make done` wall | hooks-test |
|---|---|---|---|---|
| **130-start, laptop** (T001/T002, unmodified code) | **3,467 passed** | 224.8 s | **347 s** | 13 suites |

The remote numbers (the same `make done` on CodeBuild `xlarge`, stock image with bootstrap vs the
custom image; `2xlarge`; provisioning; the parked-start saving) are appended below this block as
each paid run lands - one row per build, with its build id, so `make audit` and this ledger agree.

### The remote runs (`gm-assistant-check`, `BUILD_GENERAL1_XLARGE` 36 vCPU, $0.08/min), one row per build

| build | what it proved / where it died | billed min | notes |
|---|---|---|---|
| 6913a24d | died in PROVISIONING: unconditional ECR image override (marker guard lost) | 1 | dispatcher fix |
| c12aca4f | INSTALL: `git checkout --detach <sha> -- path` is invalid; clone of the repo (blob:none) = 56 s | 2 | buildspec fix |
| 93af6342 | reached wait-go, park/release WORKED (go found on first poll); `aws s3 rm -q` is not a flag | 2 | run.sh fix |
| 4483c680 | died silently after the signal: the role lacks `s3:DeleteObject` under `set -e` | 3 | run.sh fix + ERR trap |
| e2511c85 | **the whole gate ran**: provisioning 7 s, INSTALL (clone) 57 s, bootstrap 24 s (uv python 3.14 + lockfiles + resvg + fonts), merge, `make done` 357 s: **3,570 passed, 2 skipped in 241 s**; only `typecheck` red (boto3 absent from the image, an inline ignore cannot serve both environments) | 8 | mypy override |

**What e2511c85 says about the number this feature was argued from**: the test phase on 36 vCPU
took 241 s against 221-225 s on the 22-thread laptop - `pytest -n auto` here is not CPU-bound at
that width (the pool's map-rolling tests and the regression replay set the floor), so the stock
image buys NO speedup on reference scope; the gate's remote wall was 357 s vs 347 s locally, plus
7 + 57 + 24 s of provisioning, clone and bootstrap, for a session-side wall of 473 s. The wins the
GM asked for are elsewhere: the laptop's CPU is free during the run, the merge is verified against
the LATEST main sequentially, and `FULL=1` / `cohort` (the 25-minute class) are where 36 cores
should tell - measured when those run. Stock-image bootstrap cost (24 s) vs the custom image's
pull time is the `make ci-image` decision, the GM's to trigger.
| d73cac86 | **GREEN end to end** (T024): provisioning 7 s, clone 57 s, bootstrap 20 s, `make done` 355 s (3,570 passed, 2 skipped in 240 s), verified record written | 8 | first SKIP-VERIFIED lookup followed |

Other numbers from the same day: `sync-in --mirror-only` (the every-turn mirror refresh) **1.17 s**;
console-derived spend 25 min vs run-log 24 min (SC-005, one run's rounding); parking saves the
whole local lint+reference window (~30 s) because `go` was already present when every released
build reached wait-go (T078, derived). Compute type: XLARGE kept without buying the 2xlarge run
(T028) - the suite is not CPU-bound at 36 vCPU.
| 81359962 | **`make cohort N=48`** (T082, `ci-check TARGET=`): bootstrap 24 s, reference then 48 seeds in **856 s** on 36 vCPU - the laptop's 20-25 min run; 34/48 passed (the cohort's standing residue) | 16 | $1.28 - the number the feature was argued from |
| 6277e60a | `ci-check NO_GO=1` (T076): parked with the signal withheld, aborted itself after 120 s - the dead-dispatcher ceiling | 5 | $0.40 |
| 1d2c16de | **`make cohort N=48` on `BUILD_GENERAL1_2XLARGE` (72 vCPU)** - the T028 comparison the GM asked for: bootstrap 7 s, cohort **824 s** vs 856 s on xlarge (-4%), 34/48 as before | 18 | **$3.60** vs $1.28 - 2.8x the money for 32 s |

**T028 decided by measurement**: the cohort gains 4% from doubling the cores (it is bounded by
its slowest seeds, not by width - `cohort_audit` fans 48 seeds over cpus-2 workers and the wall
clock is the worst seed either way) at 2.5x the per-minute rate and 2.8x the bill. `xlarge` stays
the default for every target; the `COMPUTE=` knob remains for the next workload that might scale.
| b3617f0d, 5b376edc, b2056da1 | `make ci-image` (T019): system pip on 26.04 refused Debian deps; Docker Hub 429'd CodeBuild; then **built and pushed in 96 s wall** from an ECR Public base through a uv venv | 2+1+2 (MEDIUM, $0.01/min) | ~$0.05 - the image exists; dispatches now pull it instead of bootstrapping |
| a6e2afe6 | **`ci-check FULL=1`** (T080): the whole FULL sweep on 36 vCPU - test-full 280 s (3,599 passed, 2 failed: the pre-existing ratchet seed 41 `fields_clear_of_road`, and a test of this feature that read the build's SPECIFY_FEATURE - fixed), then perf-gate took BOTH bookends in-build (~9 min) | 18 | $1.44; the first two `codebuild` snapshots exist |
| 8f16f7df, 7fb2f3b6, dc0dc235 | **CodeBuild noise floor** (feature 129 T005, `ci-check TARGET="perf LABEL=129-noise-x"`): totals 290.2 / 292.4 / 291.8 s - spread 0.8% total, 1.1% worst seed (laptop: 0.7% / 1.7%) | 6+7+6 | ~$1.52; the first runs on the custom image - ~6 min wall each vs 8 with the bootstrap |

## 2026-08-29 - feature 158, the hamlet-tier test-cost pass

Not a `timings.py` block: these are the three tiers the GM named, measured before and after, on the
`diagram-tests` clone at merge base `77fc359a` with 8 xdist workers. Full record in
`specs/158-hamlet-test-cost/ledger.md`.

| tier | before | after |
|---|---|---|
| `make quick ALL=1` (the pytest half) | 40.6 s, 2,206 tests | **10.5 s**, 2,199 tests |
| the non-rolling suite (`make durations`, no coverage) | 45.2 s, 2,390 tests | **9.9 s**, 2,376 tests |
| the full sweep | 390.6 s | **246-366 s** (it rolls for real and serves nothing from the cache, so it is a range) |

The hamlet-path coverage floor is unchanged at **99.78%** - the same 36 lines in the same 8 modules
that main already carried.

Two levers measured and REJECTED, recorded in `docs/guidance/engine/lessons.md` so they are not re-tried: shrinking a
test's `plan.envelope` (the fan is 1,985 plots at every size from 600 px down to 150) and
`COVERAGE_CORE=sysmon` (slower here than the C tracer, on byte-identical coverage tables).

