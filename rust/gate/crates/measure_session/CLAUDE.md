# `rust/gate/crates/measure_session/` - the `measure_session` crate

Split from `measure` by its module graph (494 T35): its modules keep their paths under `src/measure/`, and `measure` re-exports each and
keeps the command line (`measure.rs`'s `cli`).
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise, `lane_<x>/src/...` another lane crate's.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `measure_session` | what the sessions, their hooks and the reviews cost: `event-log`, `reads`, `step-back`, the yields, `turn-time`, `pre-review`, `handover`, `guard-log`, `hook-output`, `wave-report`, `fresh-tally`; | core, tree, cohort, trials, reviews, measure_time |
|  | `measure step-back` (`stepback_bundle.rs`, `stepback_bundle/words.rs`; the checkpoint and git directory read from `reviews` in process), `fix-yield` (`fix_yield.rs`), `tool-yield` (`tool_yield.rs`, `tool_yield/records.rs`) and `turn-time` (`turn_time.rs`) (T120); |  |
|  | `measure handover` (`handover.rs`, `make coordinator-handover`, 470 T59: the coordinating session's state, run by hand since 477 T269 retired the restart - each section a make target's output, the held trees' briefs, the GM's messages since the last handover - written under `<git common dir>/l7r-handover/` and logged); |
|  | `measure reads` (`reads.rs`, `make reads`, 472 T24: the bytes builders' tool calls return from named files by UTC day, whole-output and line-matched against the files and their `git log --all -p` since the window's first day - 472 T05's method, the analysis three scratch scripts had copied); |  |
|  | `reads/rank.rs` (`measure reads --rank`, `make reads RANK=1 SINCE= UNTIL=`, 477 T113: every transcript's reads of every `.md` file - sessions, every agent type, a builder by its `BUILDER-BRIEF`, `nested_memory` attachments - ranked by entry and carried token cost, streamed one transcript at a time; 477 T102's `md_reads.py` promoted); |  |
|  | `measure pre-review` (`pre_review.rs`, `pre_review/builders.rs`, `make pre-review-figures`, 477 T296: the builder pre-review trial's five figures, ident `BUILDER_PRE_REVIEW` - follow-ups filed and tier-review findings a landed change, changes to main an hour, builder wall minutes and tokens a task - over `HOURS` before `UNTIL` and the last `N` changes, `START` the sample's start (tasks first briefed at or after it); 477 T289's `baseline.sh` promoted, 7 min 04 s to 16.7 s) |  |
|  | `measure hook-output` (`hook_output.rs`, `make hook-output`, 468 T133: a session transcript's `l7r-hook` `UserPromptSubmit` notes and `Stop` holds per window, each block's bytes and form, a hold alone counted - 468 T116's `replay.py` promoted, its patterns the defaults) |  |
|  | `pre_review/kinds.rs` (477 T343): figure (1) by the kind of change - a landed change under the `[kind: <kind>/<domain>]` tag its tasks' lines carry in the tree (tasks.md, its parts, tasks-done.md, the archive), its follow-ups rolled up to it, each kind's mean beside its expected rate (`core`'s `change_kind::KINDS`), the untagged last |  |
|  | `guard_log.rs`'s index (477 T408): `guard-log-index.v1.jsonl` beside the entries, a line a firing (its name, time, guard, event and short line), appended by each listing for the entries new to it, so `make guard-log` reads one file - 32.9-40.1 s to 2.5 s over 221,841 entries on 2026-12-12 |  |
|  | `guard_log/archive.rs` (483 T62): the days the host's nightly `claude-tidy` packed into the log's `archive/<day>.tar.gz` (30 kept) read beside today's - each archive on or after `--since`'s day unpacked once, its rows kept in `guard-log-archive-index.v1.jsonl` keyed by the archive's name and size, rewritten to the archives still there; `--full` unpacks an archived entry's day - 172,439 archived rows listed in 2.0 s on 2026-12-21 |  |
