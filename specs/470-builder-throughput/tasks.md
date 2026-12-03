# Tasks - feature 470, builder throughput: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, the pool trees, pre-warm, build slots, briefs and handouts, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 470 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `470 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T15 (462 T616) a SendMessage carrying a BUILDER-BRIEF marker while the builder-reuse knob is fresh is refused by nothing (builder_brief_hooks.rs reads Agent dispatches only), so the knob's value is held by the doc alone (scripts/container/builder-brief.md, 462 T588); a guard of its own, two builders
      research: rendering
- [ ] T20 [measurement] why a pre-warm's cargo test/lint of rust/guard sat 5h36m in one build on 2026-12-01 (diagram-backlog-t270, its slot-tell at 17:24:46Z, no prewarm Phase line after; its pre-warm before at 17:24:43Z rust/gate/crates/core exited 101): T18 bounds and kills such a build at L7R_PREWARM_HUNG (rust/gate/crates/rustc/src/rustc/prewarm.rs) but the cause - a lock wait, a rustc hang - was never read; on the next hung kill, read its /proc (wchan, children, cargo's lock files) before the kill
      research: rendering
- [ ] T21 (470 T06 part 2, split out as a second mechanism) a background writer the session launches - a page session (make page-session), any agent that edits - gets a pool tree as a builder does, and builder-confine-hooks (rust/guard/src/guards/builder_confine_hooks.rs, which confines only a BUILDER-BRIEF marker today) confines it to that tree: measure first what a page session needs there that a builder does not (the built record, make record; the archive, make archive-find) and how its brief would carry the marker; then note in specs/455-*/ where a page session runs (answers 455's open question; change nothing else in 455)
      research: rendering
- [ ] T23 shared::tree::program names a Python literal written when the program writes anything, though the literal is only read through a loop variable: for path in ["/home/agent/.claude/projects/x.jsonl"]: open(path) beside json.dump(out, open("t.json","w")) is a write of the transcript (rust/guard/shared/src/tree/program/uses.rs) - 470 T06's replay: 1 of its 3 remaining builder-confine refusals (agent a40c2e70, 2026-12-01); the coordinator and make-only read the same reader (467's domain)
      research: rendering
- [ ] T59 the coordinating session's context grows past 400k-590k tokens re-read on every call (2026-12-02: cache reads 87-93% of its input-equivalent cost; reviewer notes' fiftieth entry): a handover at a context threshold - make coordinator-handover writes the state a fresh session needs (open owed items, builders in flight with their briefs, lane batches and repairs, the GM's standing directions) and the session restarts from it; the threshold a GUESS knob (start 200k), measured by cost per closed task before and after
      research: rendering
- [ ] T73 Owed 99's trigger (10 workspace coverage builds under T48, then step builders 4 to 5) has no command that counts it: two read-only agents on 2026-12-02 counted the same window from the lane's event log and got 6 builds and 0. Add make cover-builds [SINCE=]: each workspace cover-build (T51's definition) with its wall time, the window's peak memory and its memguard or oom kills, so the step-up is decided from one counted answer; a test on a fixture log
      research: rendering
- [ ] T74 The develop tools refresh's Phase lines are filed by the mirror clone's fallback feature, not one owner: l7r-tools tool-build lines sit in 358 (95), 464 (252), 471 (109), 474 (34), 475 (28) and 4 more logs, each marked fallback - dc7abca978's of 2026-12-02T08:35:34Z (slot-wait from 08:35:01) is in 475-layout-followups.jsonl, so a one-feature census reads it absent (470 T46 found it present) and make task-time F=<n> books the shared refresh to whatever feature.json names - scripts/hooks/lib/tool-source.sh tools_refresh's build_slot_phase, rust/guard/shared/src/guards/event_log_hooks/filed.rs
      research: rendering
- [ ] T75 Join ~/.cache/l7r-build-slots/holds.jsonl (470 T49's start marks) in dev/measurements/2026-12-02/470-t45-holder-peaks/holders.py, or a measure census, so a killed holder's span reads from its mark to the kill (470 T49's builder, 2026-12-02: the writer side is built, the reader is not)
      research: rendering
- [ ] T76 At -j 10 the workspace coverage build fits ONE wide slot: post-T48 (2026-12-02 11:00-20:00Z, holders.py, dev/measurements/2026-12-02/470-t51-cover-jobs/holders-out.txt) it added 1.83 GiB median, 1.95 max over its base with no other wide holder (5 holds), under slot.rs's 2.0 GiB a wide build, yet rust/gate/crates/rustc/src/rustc/cover.rs holds both wide slots (slot::around_every) for 46-542 s a build, idling the second for every other tree. Measure a workspace build in one wide slot beside another wide holder (the priced sum 4.5 + 1.95 + 2.0 + 1.42 = 9.87 GiB is past memguard's 9.3, so price on observed sums first) and decide whether L7R_COVER_WIDE_CRATES's both-slots hold can go (470 T51)
      research: rendering
- [ ] T77 make task-time and the fiftieth entry's measure do not yet READ the coordinator's calls-per-wake lines 470 T60 writes (event log Phase lines src coordinator-wake, step = wake kind, turns, calls, t0 and the writer's t (no t1), sid): a per-window line of wakes by kind with median and mean turns and calls per wake belongs in rust/gate/crates/measure/src/measure/task_time.rs beside the soft-cap reader, so the reviewer sees calls per wake fall or not without a hand script
      research: rendering
- [ ] T78 A guard-cases build holds a wide slot and writes a start mark but no Phase line ever closes it (scripts/hooks/lib/build-slot.sh), so make holder-peaks cannot span it: 24 of 1,271 marks 2026-12-02 19:00Z-23:15Z (470 T75's tally); write a Phase line at its end so the census reads its span and a kill
      research: rendering
- [ ] T79 (470 T21's build half, left for the session's decision) a page session (make page-session) held in a pool tree and confined by builder-confine-hooks (rust/guard/src/guards/builder_confine_hooks.rs): the record dev/measurements/2026-12-02/470-t21-page-session-tree/results.md prices it at 0 misplaced writes caught of 4,790 in 201 page sessions (2026-11-03..26) and 1,575 /tmp writes in 196 of them refused under today's OPEN list; its marker cannot ride the brief (the guard judges only payloads with agent_id; a page session is a top-level claude -p, 0 of 201 first rows hold a marker), so it needs a runner-set environment variable (rust/gate/crates/pages/src/runner.rs) read by the guard - build, or withdraw on the record
      research: rendering
- [ ] T80 page sessions' scratch files in their session scratchpad, not named /tmp paths: of 547 /tmp names 201 page sessions wrote (2026-11-03..26), 33 were written by more than one session (/tmp/owed.txt by 16, /tmp/pb-checks by 12), 26 of them on the same day - harmless while the runner ran briefs one after another, a clobber once 455 runs page sessions side by side; one line in scripts/container/page-session-rules.md (dev/measurements/2026-12-02/470-t21-page-session-tree/results.md)
      research: rendering
