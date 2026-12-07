## The knob table (451 plan D14)

When retuning a guard's or the gate's threshold, or adding one, read this. Each knob is labeled at its constant too; `make
tunables` does not walk the tooling crates (its walk skips them on purpose: claims are the engine's), so this table is where the
tooling's knobs are listed. It holds the four knobs of 451's `data-model.md` and every module-level numeric constant of `rust/guard`
and `rust/gate` whose comment labels it GUESS and names feature 451 (`dev/measurements/2026-12-01/472-t01-close/knobs.py` lists
them, 472 T01 (d)); a knob added under 451's rules gets a row. A GUESS is a knob to move on its data, never a target to defend.
Paths are under `rust/guard/src/` (guard), `rust/guard/shared/src/` (shared) and `rust/gate/crates/` (gate).

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `CONTEXT_CAP_TOKENS` (guard `guards/context_cap_hooks.rs`, shared `context.rs` `CAP_TOKENS`) | 300,000 tokens | MEASURED (472 T01, T18) | builders' per-call speed and handoff cost by context: `dev/measurements/2026-12-01/472-t01-close/results.md` (e), `dev/measurements/2026-11-25/ctxcap/` |
| `WRAP_UP_CEILING_TOKENS` (guard `guards/context_cap_hooks/band.rs` `CEILING_TOKENS`) | 340,000 tokens | GUESS (451 T417) | the context builders reach in the band before their stop point's steps end; the falsifier of `dev/audits/builders-context-cap.md` |
| `STATIC_RUNS_A_TASK` (guard `guards/static_runs_hooks.rs`) | 2 | GUESS (451 D11) | runs of `make static` per task between landings (SC-005's count, the event log); moot under the two tiers (472 T01) |
| `POLL_CHECK_S` (guard `guards/no_poll_hooks/pace.rs`) | 60 s | GUESS (451 D13) | the main session's waits between checks of an agent's output (FR-004's data, research R5) |
| `SHARD_BAR_S` (no constant: a measured bar, never a gate) | about 20 s a hook-suite shard | GUESS (451 D17) | each shard's kept seconds in a full `make hooks-test`, `<git common dir>/hooks-test/<guard>.<k>.s` |
| `IDLE_SECS`, `L7R_IDLE_CHECK_SECS` (shared `guards/set_down_hooks/idle.rs`) | 300 s | GUESS (451 T183) | the GM's "a cron that fires every 5 minutes"; the idle check's wakes against the session's real idle spans |
| `STALE_START_S` (shared `guards/event_log_hooks/filed.rs`) | 72 h | GUESS (451 T53) | the age of the task start a task-only brief's lines are filed under (571 briefs: p90 1.8 h, longest kept 34.1 h; `make events-refile DRY=1`) |
| `WAVE_WAIT_S` (shared `checks/rounds.rs`) | 6 h | GUESS (451 T505) | the longest `check-wave` agent's run after its queue (`check-passes.jsonl`'s wall cells: 585 s of 362, 2026-11-27) |
| `CHUNK` (shared `checks/scan.rs`) | 64 KiB | GUESS (451 T508) | the check state's read time by chunk size |
| `CHUNK` (shared `guards/event_log_hooks/reversal.rs`) | 256 KiB | GUESS (451 T392) | the event log's read time by chunk size (`t392-pricing.tsv`: 64 KiB to 1 MiB within noise) |
| `WINDOW` (shared `guards/event_log_hooks/reversal/index.rs`) | 4 KiB | GUESS (451 T443) | the event log's line lengths (250 to 400 bytes, 2026-11-27) |
| `STALE` (same file) | 1 MiB | GUESS (451 T443) | the tail scan's cost a MB (about 0.5 ms, `t392-results.md`) against an index write |
| `SWEEP_AGE` (same file) | 1 h | GUESS (451 T459) | the longest index rebuild (about 12 ms for 44.4 MB, 2026-11-27) |
| `SHOWN` (shared `listed.rs`) | 2 items | GUESS (451 T170) | what a session does with a capped list's rest; the refusals' lengths at their worst case |
| `NOTICE_BUDGET` (guard `suite_tools/messages.rs`) | 900 characters | GUESS (451 T170) | the wordings `make hooks-test HOOKS_ALL=1` renders (longest notice 838 on 2026-11-23; p90 675) |
| `MEASURES_MAX` (shared `builder_brief.rs`) | 6 | GUESS (451 T315) | the hand-off rate of the first measurement builders it sizes (`dev/audits/builder-brief-command.md`) |
| `BUILDERS`, `L7R_BUILDERS` (shared `builder_queue.rs`) | 4 | GUESS, interim | memory and CPU stall by builder count (the sampler, 2026-11-28) and throughput through the lane (461 T35) |
| `CAP`, `L7R_BUILDER_POOL` (shared `builder_pool.rs`) | 4 trees | GUESS (451 T285) | the builder count worth running (451 T284) and each tree's cache, about 9 GB |
| `BOUND` (shared `speckit/archive.rs`) | 64 KiB | GUESS (451 T537) | the Read tool's one-call cap and its 2,000-line default |
| `INLINE` (shared `speckit/archive/report.rs`) | 16 KiB | GUESS (462 T555, beside 451's) | the feature reports' section sizes (451's: 83 to 24,344 bytes) |
| `IDLE_HOURS`, `L7R_CACHE_IDLE_HOURS` (guard `guards/scratch_sweep_hooks/disk.rs`) | 12 h | GUESS | the longest builder run (closing run 601 s, 451 T55) and the cache's growth |
| `STALE_HOURS`, `L7R_CACHE_STALE_HOURS` (same file) | 48 h | GUESS (451 T515) | what the prune takes by idle age (2026-11-27: 30 h 111.6 GB, 48 h 85.0 GB, 72 h 76.5 GB) |
| `FREE_PCT`, `L7R_DISK_FREE_PCT` (same file) | 20% free | GUESS (451 T245) | cold builds' sizes (14 GB a trial, 31 GB a full coverage build) against the 461 GB disk |
| `SNAPSHOT_DAYS`, `SCRATCH_SWEEP_SNAPSHOT_DAYS` (same file) | 7 days | GUESS (451 T246) | the oldest review snapshot read (10.6 h over 245 dispatches, 2026-11-25) |
| `TOLD_ENOUGH` (gate `measure/src/measure/audit/fixtures.rs`) | 20 rows | GUESS (451 T480) | the told rows a rate is given over |
| `NOOP_BELOW_S` (gate `measure/src/measure/where_time/columns/ran.rs`) | 1.0 s | GUESS (451 T522) | compile spans of no-op checks against cargo's `fresh` (`dev/audits/compile-noop-threshold.md`) |
| `TEXTS_CAP` (gate `plan/src/plan/history/index.rs`) | 4 MiB | GUESS (451 T478) | the kept texts a landing check and plan push write (60 texts, 728 KB, 2026-11-27) |
| `DRAIN`, `AGAIN` (gate `rustc/src/rustc/drain.rs`) | 250 ms, 50 ms | GUESS (451 T340, T535) | a leaked pipe's cost on a loaded machine |
| `GRACE` (gate `rustc/src/rustc/left.rs`) | 1 s | GUESS (451 T363) | false leak reports on a loaded machine (load 37, 2026-11-27) |
| `LOCK_S` (gate `rustc/src/rustc/stale.rs`) | 120 s | GUESS (451 T316) | the longest single crate's build (82.7 s) |
| `MAX_MINUTES_CAP` (gate `rustc/src/rustc/under_load.rs`) | 60 min | GUESS (451 T104, T304) | the hand loads' lengths |
| `KEEP` (gate `rustc/src/rustc/alive.rs`) | 50 records | GUESS (451 T473) | slow test runs recorded a week (`dev/measurements/2026-11-27/land-test-time/results.md`) |
| `STAMP_KEEP` (gate `tree/src/stamp.rs`) | 6 keys | GUESS (451 T304) | trees gating at once; hooks-test reruns after another tree's gate (the event log's gate Phase lines) |
