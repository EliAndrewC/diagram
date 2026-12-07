# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T72 [bugfix] the coordinator's (switch home's) scripts/gates/l7r-gate.sh runs develop's tools build against whatever its tree has checked out, with nothing saying so: on 2026-12-07 at staging 64c5a43296 a check process-idents run there printed 8 false problems (develop 7462489ea4's build had 479 T22's reader but not T25's, judging T25's re-keyed baseline), and the session filed and dispatched a [blocking] task (479 T30, withdrawn). When the tree's checked-out sources differ from the tools build's commit in a crate the command runs, build the tree's own (or refuse, printing the L7R_GATE_TARGET line that does), never judge silently with the other build. Red-first in its suite
      research: rendering
- [ ] T73 test-l7r-guard.sh red 26 of 159 in the correctness tier's tree only (check-1591, check-1592 twice; kept logs /diagram/.git/l7r-hooks-failed/20261207T08*-l7r-guard.sh-*): every failing check reads build.log, which holds none of the detached build's stderr (E0308, the lld fix, the link-heal lines) though the fake cargo ran; green 159/159 in pool tree b4 at the same scripts (direct, hookrun.sh --suite, make hooks-changed, with L7R_GATE_TOOLS=1 too); first red at the first snapshot holding 477 T45 (cda05a2f47, scripts/hooks/l7r-guard.sh), green at check-1582/1583 - find what the tier's environment changes (repair r315)
      research: rendering
- [ ] T77 [bugfix] no-poll's detached-amp rule let a lone & through: on 2026-12-07 ~10:20Z the coordinator ran `echo "..." >> <file>; make -C /diagram/.worktrees/coordinator lane-wait > <log> 2>&1 &` then a newline and `echo started`, with no wait, and no-poll logged nothing (make guard-log GUARD=no-poll: no firing after 03:57 local). The untracked lane-wait would have woken no one, and pool-idle's 'a make lane-wait of this clone runs' check counts it as running. Find which part hides the job (the -C argument, the redirect before &, the newline after it, or the quoted echo with parentheses before it), red-first with this exact command in the suite
      research: rendering
- [ ] T78 [bugfix] check passes left unlogged while every hook read no input (2026-12-07 04:10Z until 477 T76's l7r-guard.sh fix reaches main): about 127 agents' passes absent from <git common dir>/check-passes.jsonl - in the coordinator's session 1 spec-fidelity (a9fa52f862f170a4f, 479's 04:12Z cycle), 7 message-check, 1 escalation-check; in the other project dirs (the page sessions') 41 source-reader, 34 source-applicability, 13 record-format, 11 translation-check, 10 quote-check, 6 spec-fidelity, 3 intro-check. Backfill each by replaying its SubagentStop through the guard into a scratch repo and appending the line (477 T76's method), then write their rows by AGENT= from each owning session; the event log and checks-open.json lost the same window
      research: rendering
- [ ] T79 [bugfix] a red promotion snapshot is nobody's: at check-1594 (staging 2b515f7256, red in make-only-hooks.sh and rust-changed from 479 T15's Makefile $(KIND) and T10's dispute.rs message) make lane said 'no repair open' and builder-next 'no lane repair is ready', so develop stayed at d5b8a81e8b and every task filed since waited behind it (468 T186) with nothing naming the red; the session found it by reading the log on 2026-12-07 ~10:50Z. A red promotion snapshot whose reds are hand-ins' (not an integrate of main) should file a repair onto the hand-ins it names, as an integrate red does, and builder-next offer it ahead of every queue
      research: rendering
      folded in: [bugfix] the repair T79 files for a red promotion snapshot must start its tree at staging's tip, not develop's: the code it fixes exists only on staging (2026-12-07, 479 T15's fix of check-1594 had to move its own tree from develop to staging)
