# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T71 the correctness tier starts the tools' refresh (scripts/hooks/lib/tool-source.sh) right after it moves develop, not at the next gate call or runner query (464 T62's candidate); take_main::verified's failure text names staging, not origin/main, for a file-staged merge; the root CLAUDE.md's stop-work sentence says make file-staged under the staged tiers (464 T61's notes)
      research: rendering
- [ ] T124 [bugfix] a tier review's scope finding that only a restated task line answers has no route: lane-34's f56 (T228's box still claimed part (3), split to 461 T232) stayed OPEN through its fix-up, whose brief forbids reopening or editing a task, and the fix-up check (lane-34-fixup.reply.md, 2026-11-30 ~07:30Z) printed no stops: line (464 T64); the session restated the box and landed by the direct route. Let the fix-up restate a task line a finding names (constitution XIV: a claim the code does not match, the behavior fine, is fixed by restating the claim), and have the check always print stops:
      research: rendering
- [ ] T130 [bugfix] under the staged tiers the prompt hook's auto sync-in merges origin/main into the coordinator's clone as a commit staging lacks, and every make builder-brief then refuses ('the clone's HEAD holds 1 commit(s) refs/heads/staging lacks') until the session runs make file-staged by hand (2026-11-30: three times, ~07:40Z, ~09:00Z, ~09:35Z): the sync files its own merge onto staging, or builder-brief does so itself before handing out
      research: rendering
- [ ] T147 [bugfix] a builder's make task-add after its hand-in leaves the filing uncommitted in its released tree (461 T247's builder filed T250 in t269, 2026-11-30 ~12:30Z; 464 T58's builder T112 in b2 the night before), so the task is unbriefable ('no task T250') and the tree refuses its next handout until the coordinator carries the work by hand: make task-add in a pool tree whose hand-in is done commits the filing onto staging itself (as make file-staged does), or builder-done runs last after every filing
      research: rendering
- [ ] T150 [bugfix] the check tier's lint-changed ejects a change for lint debt already in its base: r65 (464 T104, check-235, 2026-11-30 05:12Z) was ejected on rust/guard's format_push_string, many_single_char_names and similar_names, the set the land tier showed red on rust/guard at 04:30-05:13Z before T104 - eject only a lint the base's same crate did not already show; dev/measurements/2026-11-30/464-t145-builder-lint/record.md (464 T145)
      research: rendering
- [ ] T152 [bugfix] land/cheap.rs every_row_said keeps ONE 600-char tail over every push-checks row's output: a refusing row's own lines (audit-register's item line, which 464 T146 put last and names its file) are cut when a later row in the push table (cohort/src/push.rs, audit-register at row ~233) also prints output, and the lane then reads the row as naming no change (attribute.rs touches) and stops; keep each refusing row's last lines, or its last line, beside its sync-with-main line
      research: rendering
- [ ] T154 builder queue policy reads tasks.md from develop, so 464 T144's staging-read brief and the policy disagree on a filing not yet promoted - lane-43's tier review f77 (edge, .git/l7r-lane/reviews/lane-43.reply.md): the policy's spec_text reads staging as the brief does
      research: rendering
- [ ] T159 [blocking] [bugfix] the develop-to-main lane never lands a develop that holds only filings: snapshot::of_snapshot (rust/gate/crates/lane/src/runner/run/snapshot.rs) forms a batch only from hand-ins in origin/main..develop, so make file-staged commits and take-main merges with no hand-in beside them form no batch and the runner stops idle after LANE_IDLE_S - lane runner pid 1993820 started 00:56:31Z 2026-12-01 and stopped idle 01:57:20Z with develop (6397dd87c0) 6 commits ahead of main 1df5d3fa7f, all six file-staged/take-main/session-entry commits, none a hand-in (found by 464 T158): land such a snapshot (a batch of no tasks, gate and push) or hold the idle clock while develop is ahead of main
      research: rendering
- [ ] T160 the session's own wake while tasks are handed in (464 T158's line, part 3, not built by T158): a heartbeat check that origin/main moved within N hours (a GUESS knob) while hand-ins wait or a batch is open, so a lane silent for hours wakes the coordinator even where no runner or lane-wait writes a line - lane-43 held the lane 12 h (12:26Z 2026-11-30 to 00:56Z 2026-12-01); T158 built only parts 1 and 2 (rust/gate/crates/lane/src/runner/run/fixup/stuck.rs)
      research: rendering
- [ ] T161 [bugfix] the direct route (461 T232/T233) ticks a blocking hand-in that built a round arbiter's tooling fix only by refusing it ('the round arbiter's tooling fix is open') - 464 T158 built ask:lane-43-end's fix and reached main by check-360's direct route at ~02:40Z 2026-12-01, but its tick waits for a lane landing to settle the fix in a tick commit: let the direct route's tick settle a pending arbiter fix its hand-in names (ARBITER_FIX= or the fix recorded by make arbiter-fix-done LANDING=)
      research: rendering
- [ ] T162 [bugfix] a develop ahead of main by an integrate repair alone (snapshot::review_only, no hand-in) forms no batch: 464 T159's filings route (rust/gate/crates/lane/src/runner/run/snapshot/filings.rs) only says it once (owed why filings-held) and the runner can still idle with develop ahead - land such a snapshot through the tier review (a batch of no change but its review_only commits), or the direct route once reviewed (found by 464 T159)
      research: rendering
