# The measurements dated in November sorted - part 1 of 3

Part 1 of [measurements-a.md](../measurements-a.md), which says what each column means.

## 2026-11-25

| unit | files | what it measured | cited by | verdict and why | moved or deleted by |
|---|---|---|---|---|---|
| `audit-live.txt` | 1 | the disk by place: the build cache at 182.6 GB against its 100 GB budget | nothing by path | **delete**. The budget's audit entry quotes a run of its own, and nothing says this is that run | T47 |
| `evict-dry.txt` | 1 | what a dry eviction run would have removed that day | nothing by path | **delete**. The same | T47 |
| `reversals` | 10 | of the plans a review blocked, how many had their approach reversed | `audits/building-before-review-clears.md`, `feature-work/part-4.md`, `process-decisions/part-3.md` | keep: feature 449. The rule that building may begin before the review clears (`feature-work/part-4.md`) rests on it. No decision of its own yet | T68: goes to a feature |
| `talk-measures` | 30 | 97 builders: how often each size of brief ran into the context cap, and where the coordinator's tokens went | `audits/builder-brief-sizing.md`, `process-decisions/part-3.md`, `measure/src/measure/docs_audit.rs`, `scripts/container/builder-brief.md` | keep: `BUILDER_BRIEF_FROM_TOOLING`. The brief's sizing rules rest on it; made for the talk of 449 | T68: holds `.jsonl`, `.pkl` |
| `task-time` | 1 | `make task-time` over 2026-11-24 to 25, 47 tasks | nothing by path | **delete**. A source of the talk of 449; each decision of the talk has its own entry and figures | T47 |
| `trials` | 16 | the friction notes of the builders of 451 T227 to T249 | nothing by path | **delete**. Notes, not a measurement; no decision was taken from them. The words of the GM they mention are not in them | T47 |

## 2026-11-26

| unit | files | what it measured | cited by | verdict and why | moved or deleted by |
|---|---|---|---|---|---|
| `build-levers` | 3 | three ways to build faster, cold and warm: lighter debug information, a compiler cache (`sccache`) and dropping a coverage build | `audits/declined-build-levers.md`, `process-decisions/part-1.md` | keep: feature 449. The declined levers' entry; item 9 of the talk | T68: goes to a feature |
| `builder-brief-replay` | 5 | a day's 110 dispatches run through the brief's guard | `measure_session/src/measure/hook_output.rs` | keep: `BUILDER_BRIEF_FROM_TOOLING`. The guard was adopted on it (451 T334) | T47 |
| `builder-count` | 9 | minutes and memory at one to four builders at once | `Makefile`, `audits/build-slot.md`, `audits/memory-sampler.md`, `audits/parallel-builder-count.md`, `process-decisions/part-2.md`, `process-decisions/part-4.md`, `measure_time/src/measure/sampler/report.rs`, `rustc/src/rustc/slot.rs` | keep: `MEASURED_MAX_BUILDERS`. Also serves the build slots and the memory sampler (`audits/build-slot.md`, `audits/memory-sampler.md`) | T68: named in a string: `Makefile` (the help of `sampler-report`) |
| `cargo-hashes` | 3 | why one crate has 20 to 31 builds in the cache | nothing by path | keep: feature 451. Goes with `feature-unify`, which is measured by its script `gate-call.sh` | T68: goes to a feature |
| `carry-replay` | 7 | 30 conflicting carries replayed: 24 pass where 16 did | `land_carry/src/carry/tests/files.rs` | keep: feature 451. The merge by section in `make carry` (T300) | T68: goes to a feature |
| `edit-hook` | 37 | which guard makes an Edit's hook slow, and what each fix would save | `base/src/session.rs`, `event_log/src/guards/event_log_hooks/reversal.rs`, `upkeep/src/guards/clone_sync_hooks/claims.rs` | keep: feature 451. Three guards' comments give its figures (T373, T383, T385). `2026-11-27/edit-hook` and `agent-hook` use its method | T68: goes to a feature; holds `.c`, `.rs` |
| `escalation-levers` | 1 | the escalation check on Sonnet, and with a narrower bundle: 30 runs | `audits/declined-escalation-sonnet.md`, `feature-work/part-2.md`, `process-decisions/part-1.md` | keep: `GM_ESCALATIONS_FILTERED`. Both levers were declined on it; also serves AGENT_MODEL_BY_WORK_KIND | T47 |
| `feature-unify` | 10 | compiler runs before and after one feature set a library: 75, then 58 | `rust/Cargo.toml`, `checks/src/checks/guard_deps/feature_sets.rs`, `rustc/src/rustc/lint.rs` | keep: feature 451. The manifests and the check that holds them (T325) | T68: goes to a feature |
| `file-overlap` | 4 | how often two tasks touch the same file, by class of file | `land_carry/src/carry/overlap.rs` | keep: feature 449. `make carry`'s overlap rule cites it; item 15 of the talk | T68: goes to a feature |
| `plan-review-rounds` | 10 | what each of 56 later plan-review rounds was owed for | `process-decisions/part-3.md`, `plan/src/plan.rs`, `plan/src/plan/bundle/task_lines.rs`, `plan/src/plan/lint.rs`, `plan/src/plan/lint/task_line.rs`, `scripts/container/builder/common-end.md` | keep: `PLAN_LINTED_BEFORE_REVIEW`. The lint's rules were chosen from it (451 T308) | T47 |
| `prewarm-link` | 17 | how often a build cut short breaks the next link: 16 of 31 | `audits/builder-prewarm.md`, `rustc/src/rustc/prewarm.rs`, `rustc/src/rustc/stale.rs`, `scripts/hooks/l7r-guard.sh`, `tests/hooks/test-l7r-guard.sh` | keep: `POOL_TREE_PREWARMED`. Also serves COMPILER_RUNS_SUPERVISED (the link heal) and the guard's detached build | T68: holds `.err`, `.jsonl` |
| `report-format` | 6 | 38 builders' reports by length and by what was used of them | `audits/builder-report-format.md`, `process-decisions/part-1.md`, `scripts/container/builder-report-format.md` | keep: feature 449. The report's fixed format; item 14 of the talk | T68: goes to a feature |
| `small-build-memory` | 11 | the memory of a test build of one crate: 0.19 to 0.64 GiB | `audits/build-slot.md`, `audits/build-slot/part-1.md`, `process-decisions/part-4.md`, `rustc/src/rustc/kept/alone.rs`, `rustc/src/rustc/slot.rs`, `base/src/mem_limit.rs` | keep: feature 451. The build slots' small lane (T347). `lint-memory` and `slot-waits` use its sampler | T68: goes to a feature |
| `split-reproduction` | 11 | whether a fix could be built beside its reproduction | `audits/declined-split-reproduction.md`, `process-decisions/part-1.md`, `rustc/src/rustc/prewarm.rs` | keep: feature 449. Declined on it; item 16 of the talk | T68: goes to a feature |
| `task-route` | 9 | what the task route adds over a direct change, over 8 small tasks | `process-decisions/part-2.md` | keep: feature 449. The two tiers of checking; item 11 of the talk | T68: goes to a feature |
| `test-run-split` | 23 | where a builder's test run spends its seconds | `audits/declined-test-run-levers.md` | keep: feature 451. The declined levers' entry (T315) | T68: goes to a feature; holds `.c`, `.jsonl` |
| `tmp-clutter` | 32 | why tests ran slowly in a full temp directory: 5.3 s against 2.1 s | `base/src/tempdir.rs`, `base/src/tempdir/tests.rs` | keep: feature 451. The temp directory code gives its figures (T365) | T68: goes to a feature; holds `.c`, `.rs` |
