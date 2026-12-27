# The measurements of 20 to 22 December, sorted (T39, FR-022)

Load this file when: you are building T49 or T68 and the unit is dated 20 December or later. The result, the columns and what the moves
must mind are in [`../measurements-c.md`](../measurements-c.md).

## 2026-12-20

| unit | what it measured | live files that cite it | goes to | string or refused kind |
|---|---|---|---|---|
| `494-t22-slots-or-tokens` | build places against compiler tokens, replayed: the places are not needed | `audits/build-slot/part-5.md`, `gate:rustc/src/rustc/slot/policy.rs` | feature 494 | no |
| `494-t80-fourth-place` | the fourth wide place judged again on recorded data: kept | `audits/build-slot/part-4.md` | feature 494 | no |
| `494-t88-recovery-causes` | what builders recover from, by cause: 415 of 2,560 turns | `audits/builder-recovery-causes.md`, `guard:command_rules/src/guards/context_cap_hooks/band/reads.rs`, `guard:command_rules/src/guards/shell_check_hooks/prompt.rs`, `guard:session/src/guards/builder_confine_hooks/plan.rs` | feature 494 | no |
| `495-t87-conversion-dry-run` | 88 decisions put through the conversion's checks at once, to find its tools' faults | `audits/citation-trials.md` | feature 495 | no |
| `497-t17-kept-tool-build-day` | a day of kept tool builds: 5,193 s saved, no promotion red caused | `Makefile`, `audits/build-slot/part-6.md`, `audits/event-log-attribution-windows.md`, `gate:measure_lane/src/measure/tool_builds.rs`, `scripts/hooks/lib/tool-source.sh` | feature 497 | string: a `Makefile` help line |
| `497-t46-wide-telling` | why one-crate builds were still told wide: 939 of them | `Makefile`, `audits/build-slot/part-1.md`, `gate:measure_lane/src/measure/slot_tell.rs`, `gate:rustc/src/rustc/kept/alone.rs` | feature 497 | string: a `Makefile` help line |
| `497-t51-wide-after` | the same 16 hours after the fix | `audits/build-slot/part-6.md`, `gate:measure_lane/src/measure/slot_tell.rs`, `gate:rustc/src/rustc/kept/alone.rs` | feature 497 | no |
| `497-t53-tokens-live` | the compiler token rule over 8 hours in use | `audits/build-slot/part-5.md` | feature 497 | no |
| `497-t67-joined-dependents` | where the dependents' test step spends its time, and one joined run | `audits/build-slot/part-6.md`, `gate:rustc/src/rustc/kept/joined.rs` | feature 497 | no |
| `497-t69-cargo-outside-pool` | compilers seen past the machine's token count: 128 samples | `audits/build-slot/part-5.md` | feature 497 | no |
| `497-t76-dependents-check` | the dependents' compile check, joined: 1.20 times as fast, the waiting gone | `audits/build-slot/part-6.md`, `gate:rustc/src/rustc/kept/joined.rs` | feature 497 | no |
| `497-t90-tool-store` | tool builds of one night that made what an earlier one had | `audits/build-slot/part-6.md` | feature 497 | no |
| `497-t92-land-task-split` | what a commit recompiles once the land and task crates are cut in six each | `audits/declined-rust-compile-levers.md` | feature 497 | no |
| `497-t94-quick-waits` | what a quick build waits behind for its first token | `audits/build-slot/part-6.md` | feature 497 | no |
| `497-t98-joined-lint` | the lint fix joined over six crates: 552 s against 935 | `audits/build-slot/part-6.md`, `gate:rustc/src/rustc/lint/joined.rs` | feature 497 | no |
| `499-t09-pids-line` | processes at full load, for the line at which the builder count steps down | `audits/builder-count-auto/part-1.md`, `guard:shared/base/src/pids.rs` | `MEASURED_MAX_BUILDERS` | no |
| `499-t15-builder-context` | what fills a builder's context, over 502 sessions | `audits/builders-context-cap.md` | `BUILDER_CONTEXT_CAP` | no |
| `499-t16-context-cut` | what each of three cuts to that would save | `audits/builder-read-bar.md`, `audits/builders-context-cap.md`, `guard:session/src/guards/builder_confine_hooks/whole.rs`, `guard:shared/lane/src/tiers.rs` | `BUILDER_CONTEXT_CAP` | no |
| `499-t31-gate-split` | build time saved by cutting the gate's one program into one an area | `audits/declined-rust-compile-levers.md`, `gate:land/src/lane_door.rs`, `gate:task/src/lane_door.rs`, `rust/gate/programs/common/src/lane_ask.rs`, `scripts/gates/l7r-gate.sh` | feature 499 | no |
| `499-t32-gate-link` | the same, compiled: seconds of compiling against linking | `audits/declined-rust-compile-levers.md` | feature 499 | no |
| `499-t50-gate-build-seconds` | where a gate build's seconds go: 208 builds | `audits/declined-rust-compile-levers.md`, `gate:measure_session/src/measure/event_log/phase.rs`, `gate:rustc/src/rustc/prewarm/tool.rs`, `gate:rustc/src/rustc/slot/pool.rs` | feature 499 | no |
| `499-t58-manifest-rebuilds` | why some gate builds compiled crates nobody had changed; corrects 499 T50 | `audits/declined-rust-compile-levers.md` | feature 499 | no |
| `499-t69-base-move-utc` | 499 T50's figures run again with the times read right | `audits/declined-rust-compile-levers.md` | feature 499 | refused: `.out` |
| `citation-trials` | minutes and tokens of the trials of 495 T62, T68 and T77 | `audits/citation-trials.md` | feature 495 | string: the folder is built by code, not this date |
| `slot-waits-after-express-lane` | builders' waits before and after the small builds' lane: 30.2% and 30.3% of task minutes | `audits/build-slot/part-4.md` | feature 497 | no |

## 2026-12-21

| unit | what it measured | live files that cite it | goes to | string or refused kind |
|---|---|---|---|---|
| `497-t75-dependents-tests-after` | the joined test step a day later: 19.7 s a crate against 72.5 | `audits/build-slot/part-6.md` | feature 497 | no |
| `497-t93-queue-split` | which of six large crates to cut first, and the first cut's effect | `audits/declined-rust-compile-levers.md`, `guard:shared/event_log/Cargo.toml` | feature 497 | no |
| `499-t01-tool-repeats` | tool builds still repeated with the store of built tools in use | `audits/build-slot/part-6.md` | feature 499 | refused: `.out` |
| `499-t68-gate-first-trial` | nothing yet: a trial read 15 minutes after it began, no build under it | `audits/declined-rust-compile-levers.md` | feature 499 | no |
| `499-t91-checks-split` | what a commit recompiles after the checks crate was cut | `audits/declined-rust-compile-levers.md` | feature 499 | no |
| `499-t97-records-split` | the same for the records crate, cut in three | `audits/declined-rust-compile-levers.md`, `guard:shared/check_rounds/Cargo.toml`, `guard:shared/records/Cargo.toml`, `guard:shared/tree_walk/Cargo.toml` | feature 499 | no |
| `499-t99-lane-batch-split` | the same for the lane's batch crate | `audits/declined-rust-compile-levers.md` | feature 499 | no |
| `501-t46-run-state-split` | the same for the guard's `run_state` crate | `audits/declined-rust-compile-levers.md`, `guard:command_rules/Cargo.toml`, `guard:guide/06-guards-more.md`, `guard:upkeep/Cargo.toml` | feature 501 | no |
| `citation-trials` | minutes and tokens of the trials of 500 T04 and T22 | `audits/citation-trials.md` | feature 500 | string: the folder is built by code, not this date |
| `test-census` | every test's own time again: 4,516 of 10,749 take 100 ms or more | `process-decisions/part-10.md` | feature 491 | refused: `.rules` |

## 2026-12-22

| unit | what it measured | live files that cite it | goes to | string or refused kind |
|---|---|---|---|---|
| `501-t58-repair-minutes` | where a lane repair's minutes go, over 102 repairs | `audits/repair-minutes.md` | feature 501 | no |
| `501-t73-staging-tip-tools` | how soon the tools of `staging`'s new tip are built | `audits/build-slot/part-6.md`, `gate:land_base/src/tools_look.rs` | feature 501 | no |
| `501-t75-carry-span` | how long a hand-in takes to follow a `staging` that moved | `audits/hand-in-tries.md` | feature 501 | no |
| `501-t80-context-cap-causes` | what filled the context of the builders that passed the cap: file reads, 61% | `audits/builders-context-cap.md` | `BUILDER_CONTEXT_CAP` | no |
| `501-t89-dead-units` | the wider rule for dead builds, run: 82.2 GB freed | `DISK_SWEPT_BY_AGE/history.md`, `audits/dead-builds.md` | `DISK_SWEPT_BY_AGE` | refused: `.jsonl` |
| `501-t90-four-crate-splits` | what cutting each of four more crates would save | `audits/declined-rust-compile-levers.md` | feature 501 | no |
| `citation-trials` | minutes and tokens of the trials of 500 T33, T50 and T58 to T61 | `audits/citation-trials.md` | feature 500 | string: the folder is built by code, not this date |
