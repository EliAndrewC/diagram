# measurement-doc-reading - part 2 of 3

Part 2 of [measurement-doc-reading.md](../measurement-doc-reading.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Section 5, how the data is captured (lines 195-252)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| E1 | 199 | event-log-hooks is event_log_hooks.rs | HOLDS | event_log_hooks.rs:47 | |
| E2 | 199-200 | one JSON line a hook event | HOLDS | event_log_hooks.rs:2,9 | |
| E3 | 200 | the events: six named | WRONG | event_log_hooks.rs:48-57 also takes `PostToolUseFailure`; `ev` is the payload's | `PostToolUseFailure` added and `ev` named the payload's event; re-read HOLDS (event_log_hooks.rs:56-65,336-340) |
| E4 | 201 | the log's path | HOLDS | event_log_hooks.rs:10,453-468 | |
| E5 | 201 | `_unassigned.jsonl` with no feature | HOLDS | event_log_hooks.rs:468 | |
| E6 | 201 | never refuses, never prints | HOLDS | event_log_hooks.rs:3-4 | |
| E7 | 202-204 | the GM's 2026-10-10 words, quoted in the module | HOLDS | event_log_hooks.rs:7-8 | |
| E8 | 208 | `t` UTC | HOLDS | event_log_hooks.rs:10 | |
| E9 | 209 | `sid` | HOLDS | event_log_hooks.rs:339 | |
| E10 | 210 | `ev` | HOLDS | event_log_hooks.rs:341 | |
| E11 | 211 | `tool`, `id` | HOLDS | event_log_hooks.rs:347-348 | |
| E12 | 212 | `ms` | HOLDS | event_log_hooks.rs:356-357 | |
| E13 | 213 | `cat` by `BUCKETS` | HOLDS | event_log_hooks.rs:11,349 | |
| E14 | 214 | `make`, `makes` | HOLDS | fields.rs:186-201 | |
| E15 | 215 | `task`'s sources | HOLDS | event_log_hooks.rs:11-13 | |
| E16 | 216 | `fallback` | HOLDS | event_log_hooks.rs:13-14,565 | |
| E17 | 217 | `by` | HOLDS | event_log_hooks.rs:352-353 | |
| E18 | 218 | `agent`, `aid`, `manifest`, `unit`, `waiver` | HOLDS | fields.rs:238-268 | |
| E19 | 219 | `gm` | HOLDS | event_log_hooks.rs:360 | |
| E20 | 220 | `verdict` | HOLDS | event_log_hooks.rs:369-371 | |
| E21 | 221 | `blocks` | HOLDS | fields.rs:193,245 | |
| E22 | 222 | `bg` | HOLDS | fields.rs:288 | |
| E23 | 223 | `inflight` | HOLDS | fields.rs:290-305 | |
| E24 | 224 | `tok`, `ctx` | HOLDS | fields.rs:367,431-434 | |
| E25 | 225 | `path`, `old`, `new`, `heading`: path and digests | HOLDS | fields.rs:218-232: `heading` is a flag, not a digest | reworded: `heading` true where the new string is a heading alone; re-read HOLDS (fields.rs:227-229) |
| E26 | 227-228 | BgEnd's fields | HOLDS | event_log_hooks.rs:22-23,612-660 | |
| E27 | 228 | BgEnd written at the notification | HOLDS | event_log_hooks.rs:612-619 | |
| E28 | 229 | the model's time: PostToolUse to next PreToolUse | HOLDS | event_log_hooks.rs:24 | |
| E29 | 229-231 | measure event-log is event_log.rs | HOLDS | event_log.rs:24 | |
| E30 | 230 | `hook` | HOLDS | event_log.rs:37 | |
| E31 | 230-231 | `from-transcript` | HOLDS | event_log.rs:49 | |
| E32 | 231 | `refile`, make events-refile | HOLDS | event_log.rs:47; Makefile:650 | |
| E33 | 231 | `phase` | HOLDS | event_log.rs:48 | |
| E34 | 234 | the phase command's usage | HOLDS | event_log/phase.rs:35,40-100 | |
| E35 | 235 | written by event_log/phase.rs | HOLDS | event_log/phase.rs | |
| E36 | 235-236 | a Phase line's fields | HOLDS | event_log_hooks.rs:746-770 | |
| E37 | 236 | `nested` | HOLDS | event_log/phase.rs:18,113-114 | |
| E38 | 236 | `findings` | HOLDS | event_log/phase.rs:21,116-117 | |
| E39 | 236 | `crates` | HOLDS | rust/gate/crates/rustc/src/rustc/phase.rs:139,197 | |
| E40 | 237 | the checks' wrapper writes them | HOLDS | scripts/gates/closing-checks.sh:111 | |
| E41 | 237 | make land writes them | HOLDS | rust/gate/crates/land_run/src/phase.rs:31-56 | |
| E42 | 237 | make hooks-test, one a suite | HOLDS | Makefile:433-434 | |
| E43 | 237 | other recipes write them | HOLDS | Makefile:591; scripts/gates/static-run.sh:91 | |
| E44 | 237-239 | wake-calls-hooks is wake_calls_hooks.rs | HOLDS | rust/guard/questions/src/guards/wake_calls_hooks.rs | |
| E45 | 238-239 | one coordinator-wake line a wake | HOLDS | wake_calls_hooks.rs:56,205-220 | |
| E46 | 239 | kind, `turns`, `calls` | HOLDS | wake_calls_hooks.rs:212-216 | |
| E47 | 239 | read by task_time/wakes.rs | HOLDS | task_time/wakes.rs:1-18 | |
| E48 | 241 | session transcripts' path | HOLDS | where_time/columns/spent.rs:19 | |
| E49 | 241-242 | subagent transcripts and meta.json | HOLDS | spent.rs:19,267,282 | |
| E50 | 242-243 | message id, model, time, usage | HOLDS | spent.rs:19 | |
| E51 | 243 | the one source of tokens and model calls | HOLDS | task_time/turns.rs:1-3 | |
| E52 | 244 | read by turns.rs and spent.rs | HOLDS | both exist | |
| E53 | 246 | the run log's path | HOLDS | rust/guard/shared/records/src/records.rs:4-27 | |
| E54 | 246-247 | elapsed seconds, scope, result, commit | CANNOT-TELL | rust/gate/crates/core/src/logs.rs:126-146 (`run_record`: target, scope, seconds, result, commit) | checked by this builder: HOLDS; no text change |
| E55 | 247 | a bypass log | HOLDS | audit.rs:2 | |
| E56 | 247 | the guard log's path | HOLDS | rust/guard/shared/base/src/log.rs:2 | |
| E57 | 247-248 | block, rewrite, reminder, escape | HOLDS | log.rs:16 | |
| E58 | 248 | the review ledger and its cost cells | HOLDS | rust/guard/shared/records/src/ledger.rs:1-4 | |
| E59 | 248 | the lane's log | HOLDS | rust/guard/shared/lane/src/lane_wake.rs:25 | |
| E60 | 249 | the pool's log | HOLDS | rust/guard/shared/queue/src/builder_queue.rs:94-95 | |
| E61 | 249 | the sampler's samples | HOLDS | sampler.rs:12 | |
| E62 | 197 | four sources | HOLDS | docs/process/measurement.md:199-246 | |

## Section 6, the reports, first half (lines 253-299)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| F0 | 255 | most reports only read; one that writes says so | WRONG | Makefile:653 (`SINCE=last`), 1093 (`WRITE=1`), 1104 (`OUT=`); turn_time.rs:247 (`--record`) | now names the targets whose work is writing and the four that write on an option, "most only read" dropped; re-read HOLDS (rows 47-53) |
| F0b | 256 | the measure crate's paths given whole | (re-read) | re-read WRONG: rows at 276, 277, 322 short | the three rows given whole; third reading WRONG on `sampler/report.rs` alone, given whole; fourth reading HOLDS (every section 6 path starts `rust/` and exists) |
| F1 | 262 | task-time's question | HOLDS | task_time.rs:1-20 | |
| F1b | 262 | landings apart; tokens by model | HOLDS | task_time/models.rs:1-5 | |
| F2 | 263 | task-progress's question | HOLDS | task_time/progress.rs:1-15 | |
| F2b | 263 | machine minutes, no blocking | HOLDS | task_time/progress.rs | |
| F3 | 264 | measure-compare | HOLDS | task_time/compare.rs:1-5 | |
| F4 | 265 | where-time, `BY=tick` | HOLDS | Makefile:677; where_time.rs:1-11 | |
| F5 | 266 | feature-report | HOLDS | feature_report.rs:9-14,280,345 | |
| F6 | 267 | turn-time's arguments | HOLDS | turn_time.rs:247-259 | |
| F6b | 267 | the least-squares fit | HOLDS | turn_time.rs:4-6 | |
| F6c | 267 | no make target runs it | HOLDS | Makefile (no `turn-time`) | |
| F7 | 268 | tree-idle | HOLDS | tree_idle.rs:1-15 | |
| F8 | 269 | pool-count | HOLDS | pool_count.rs:1-12 | |
| F9 | 270 | tier-counts, the knob's settings | HOLDS | tier_counts.rs:1-19 | |
| F9b | 270 | conflicts, waits, trees, load | HOLDS | tier_counts.rs:7-30 | |
| F10 | 271 | fixup-builders | HOLDS | fixup_builders.rs:1-14 | |
| F11 | 272 | fixup-prewarm | HOLDS | fixup_prewarm.rs:1-20 | |
| F12 | 273 | fixup-reruns | HOLDS | fixup_reruns.rs:1-13 | |
| F13 | 274 | coordinator-handover writes to l7r-handover/ | HOLDS | handover.rs:1-15 | |
| F14 | 280 | agent-census | HOLDS | agent_census.rs:1-8 | |
| F15 | 281 | review-cost | HOLDS | Makefile:1406 | |
| F16 | 282 | subagent-cache | HOLDS | trials/src/measure/subagent_cache.rs:1-3 | |
| F17 | 283 | wave-report | HOLDS | wave_report.rs:1-2 | |
| F18 | 284 | hook-output | HOLDS | hook_output.rs:1-12 | |
| F19 | 285 | reads | HOLDS | reads.rs:1-9 | |
| F20 | 286 | tool-yield | HOLDS | tool_yield.rs:1-11,441 | |
| F21 | 287 | guard-log | HOLDS | guard_log.rs:1-4 | |
| F22 | 288 | audit | HOLDS | audit.rs:1-3; Makefile:536-552 | |
| F23 | 294 | review-census | HOLDS | reviews/census.rs:1-5 | |
| F24 | 295 | review-yield | HOLDS | review_yield.rs:1-41 | |
| F25 | 296 | reviewer-calibration | HOLDS | reviews/calibration.rs:1-22 | |
| F26 | 297 | tier-findings | HOLDS | tier_findings.rs:1-3 | |
| F27 | 298 | fix-yield: did each fix save what it was meant to | HOLDS | fix_yield.rs:1-2 | |
| F27b | 298 | its measure's rate before its ruling and since | WRONG | fix_yield.rs:1-11,280,336: uses, interventions, misfires since the fix; five readings; no before-rate | rewritten from the module doc; re-read HOLDS (fix_yield.rs:8-11,280-311) |

## Section 6, the reports, second half (lines 300-356)

| # | line | claim | first | evidence | fix and re-read |
|---|---|---|---|---|---|
| G1 | 304 | test-times runs rustc times.rs | HOLDS | Makefile:1642-1644 | |
| G2 | 304 | each test alone, over 0.1 s listed | HOLDS | rustc/times.rs:1-2,23 | |
| G3 | 305 | cover-builds | HOLDS | Makefile:635-636 | |
| G4 | 305 | wall time, peak, tree, kills | HOLDS | cover_builds.rs:1-17,197 | |
| G5 | 306 | holder-peaks | HOLDS | Makefile:624-625 | |
| G6 | 306 | alone, beside no wide holder, upper bound | HOLDS | holders.rs:1,16-17 | |
| G7 | 307 | census | HOLDS | Makefile:662-663 | |
| G8 | 307 | tree, profile, crate, slot, origin | HOLDS | census.rs:1-20 | |
| G9 | 308 | sampler, -start, -stop | HOLDS | Makefile:845-850 | |
| G10 | 308 | a line every ten seconds | HOLDS | sampler.rs:12-14 | |
| G11 | 308 | into l7r-events/samples/ | HOLDS | sampler.rs:13-14 | |
| G12 | 309 | sampler-report is sampler's `report` | HOLDS | sampler.rs:23; sampler/report.rs | now named whole with `sampler/report.rs` (F0b) |
| G13 | 309 | a row per count of trees held | HOLDS | sampler/report.rs:1-15 | |
| G14 | 309 | memory, stalls, load, compilers, OOM kills | HOLDS | sampler/report.rs:2-5 | |
| G15 | 310 | callgrind.sh | HOLDS | Makefile:656-657 | |
| G16 | 310 | total instructions at a commit | HOLDS | scripts/measure/callgrind.sh:3-7 | |
| G17 | 311 | inline-census.sh | HOLDS | Makefile:488-489 | |
| G18 | 311 | inline Python sites in named groups | HOLDS | scripts/measure/inline-census.sh:3-18 | |
| G19 | 317 | work-budget | HOLDS | Makefile:29-30 | |
| G20 | 317 | 10, 20, 40, 80 households | HOLDS | trials/src/measure/work_budget.rs:3-19 | |
| G21 | 318 | work-budget-review | HOLDS | Makefile:35-36 | |
| G22 | 318 | held to its figure and twice its budget | HOLDS | work_budget_review.rs:1-9 | |
| G23 | 319 | budget-sheets reaches budget_change/ | HOLDS | Makefile:44-45 | |
| G24 | 319 | per-sheet budget, past twice it | HOLDS | budget_change/sheets.rs:1-11 | |
| G25 | 320 | fresh-tally | HOLDS | Makefile:1532-1533 | |
| G26 | 320 | failed share by form and cause | HOLDS | fresh_tally.rs:1-2 | |
| G27 | 321 | maps-moved | HOLDS | Makefile:227-228 | |
| G28 | 321 | moved against HEAD, else NOT COMPARED | HOLDS | maps_moved.rs:1-24 | |
| G29 | 327 | figures | HOLDS | Makefile:1036-1038 | |
| G30 | 327 | a moved count fails, a timing reported | HOLDS | figures.rs:1-6 | |
| G31 | 329 | no target runs push-check-times or measure spec | HOLDS | Makefile (no match) | |
| G32 | 329 | figures re-runs push-check-times | HOLDS | specs/449-rust-codebase/measurements.json | |
| G33 | 329-330 | push-check-times times each push check | HOLDS | push_check_times.rs:1-6 | |
| G34 | 330-331 | measure spec: ported measurement scripts | HOLDS | spec.rs:1-4 | |
| G35 | 330-331 | figures re-runs measure spec | HOLDS | specs/239-*/measurements.json:3 | |
| G36 | 335 | make done is the whole gate, tier 3 | HOLDS | Makefile:74 | |
| G37 | 335-336 | runstats: snapshot, failures, phases | HOLDS | Makefile:81-91; runstats.rs:1-6 | |
| G38 | 337 | the runtime ratchet, the median of green runs | HOLDS | Makefile:121-123; gatecost.rs:5-6 | |
| G39 | 337-338 | gatecost.rs, tree ratchet.rs | HOLDS | both exist | |
| G40 | 339 | make help lists every target | HOLDS | Makefile:558-559 | |
| G41 | 339 | help prints done's median | HOLDS | Makefile:560-562 | |
| G42 | 340 | make map draws one pool map | HOLDS | Makefile:214 | |
| G43 | 340 | then maps-moved | HOLDS | Makefile:216 | |
| G44 | 341 | hooks-test runs every suite | HOLDS | Makefile:360-372 | |
| G45 | 341 | one Phase line a suite | HOLDS | Makefile:428-434 | |
| G46 | 342-343 | events-refile re-files pre-451-T26 lines | HOLDS | Makefile:650-651 | |
| G47 | 342-343 | it prints its counts | HOLDS | Makefile:650 | |
| G48 | 344 | coordinator-handover in the first table | HOLDS | docs/process/measurement.md:274 | |
| G49 | 346 | step-back writes the arbiter's bundle | HOLDS | stepback_bundle.rs:1-2 | |
| G50 | 346-347 | time, dispatches, refusals, fix yields | HOLDS | stepback_bundle.rs:11-13 | |
| G51 | 349-350 | events.rs: every clone's log, deduplicated, in order | HOLDS | events.rs:1-5 | third reading WRONG: `event_logs` (events.rs:368-374) reads the one log in the common directory since 476 T79; the module doc's "every clone's" is stale (filed: T38); fourth reading WRONG on "one for every tree" (events.rs:374-381 returns one path); now "the one log in the git common directory that every tree writes to, and any transcript"; fifth reading HOLDS (events.rs:370-391,538-564) |
| G52 | 350-351 | lean.rs reads a few fields | HOLDS | lean.rs:1-4 | |
| G53 | 351 | for transcripts and event logs | HOLDS | lean.rs:6-8 | |
| G54 | 351-352 | task_phases.rs tells session's from subagents' | HOLDS | task_phases.rs:1-10 | |
| G55 | 352 | for feature-report and where-time | HOLDS | feature_report.rs:45; where_time.rs:33 | |
| G56 | 353-354 | regressions.rs: `REGRESSES=` per task landed | HOLDS | regressions.rs:1-9 | |
| G57 | 353-354 | for task-time and feature-report | HOLDS | regressions.rs:1-4 | |
