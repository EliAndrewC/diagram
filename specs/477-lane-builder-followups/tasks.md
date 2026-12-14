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

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T493 [kind: mechanism/tooling] at run-dispatch=runner the runner's run-list sweep fills every tree the builder count allows (3 of 3, the sampler's lowered count: 477 T484, T488, T489 at ~15:35Z), so the lane's own owed fix-up (r499, batch lane-447, owed since 14:40Z, 'no builder holding them past 30 minutes') gets no tree - the runner's brief and a hand brief are both refused at the count - and main stood still 4 h: an owed lane repair or fix-up is dispatched before any run-list pick, and the run-list sweep leaves a tree for it (or the count lets it past, as 470 T66 says)
      research: rendering
- [ ] T494 [kind: mechanism/tooling] the watchdog the coordinator's one standing wake source (477 T488's third part, left): its checks take the lane's owed lines past l7r-lane/read-mark by make lane-wait's owed-only filter (477 T486; rust/gate/crates/lane/src/wake.rs, watchdog/find.rs), and the pool-idle Stop's Held and Stalled blocks (rust/guard/src/guards/pool_idle_hooks/lane.rs) accept a running watchdog as they accept a lane-wait, so the coordinator restarts no lane-wait after each notice; T488 built the SessionStart start (l7r-guard --watchdog-start) and named the watchdog first in the Unwoken block
      research: rendering
- [ ] T496 [kind: local/tooling] make builder-next says of repairs r501-r503 and r500 'the lane's runner takes it (run-dispatch=runner)' (477 T482's offer change, live) while the runner briefs none of them for 30+ minutes with trees free (2026-12-13 ~16:50Z, lane-447 frozen) - the session's offers and the runner's own walk disagree on who owns a lane repair; make them read one rule, with a test that a repair builder-next passes over is briefed by the runner within a sweep
      research: rendering
- [ ] T497 [kind: local/tooling] make land's tick still judges a box it has just said lands unticked (filed after main, 477 T187/T198): lane-447-3 (/diagram/.git/l7r-lane/attempts/lane-447-3.log) printed 'landed unticked' for 477 T466, T468, T472, then refused all three for no Approach block in the lane tree's plan.md (main's, older than the snapshot's plan part 55), ejecting T466 (23cc17f0f5) whose filled section and CLEAR stood in the snapshot - skip the tick's section check for a box landed unticked
      research: rendering
- [ ] T498 [kind: local/tooling] the correctness tier is red twice (check-2527, check-2529) in hooks-changed: tests/hooks l7r-guard.sh case 'settings: each entry reaches the dispatcher by its event, or the setup (write it as "$CLAUDE_PROJECT_DIR"/scripts/hooks/l7r-hook <event>)' fails - an entry of .claude/settings.json (likely 477 T488's new session-start watchdog hook) does not route through l7r-hook; route it through the dispatcher (or the setup) so the suite passes; whole log /diagram/.git/l7r-hooks-failed/20261213T170713.519683856Z-l7r-guard.sh-p963541.log
      research: rendering
- [ ] T499 [kind: local/tooling] make guard-messages SUITE=set-down-hooks is red (15 of 46 failed) in a builder the lane's runner started: the suite's Stop cases inherit the builder's own L7R_LANE_AGENT (run-477-T489) and CLAUDE_CODE_ENTRYPOINT=sdk-cli, which set_down_hooks::idle_check_with and the Stop read as a runner-started or headless session and stay silent - green with both unset (31+15 of 46, 2026-12-13, 477 T489); tests/hooks/test-set-down-hooks.sh (or guard-shim.sh) clears both for its cases
- [ ] T500 [kind: mechanism/tooling] the correctness tier re-snapshots staging cut short at the eject revert dcd61d460b (check-2527 to check-2536, ~10 min each, 2026-12-13) and so never reaches the commits after it that fix its reds - repair r500's re-apply of 485 T18 (3c6e616e31) and the hooks fix (477 T498) - nor any command to carry it past (the arbiter's ruling ask:tier-dcd61d460b-stuck said 'carry the tier on that head' and no make target does): a tier snapshot whose stuck commit has a repair handed in after it snapshots through that repair; and a make target carries the tier past a commit on the arbiter's ruling, as make lane-end does a batch
      research: rendering
- [ ] T495 [kind: mechanism/tooling] the correctness tier left develop f835d0d3cb behind staging 23cc17f0f5's taken origin/main 1a64a0691d for 75+ minutes on 2026-12-13 (arbiter.jsonl ask:take-main-stall-1a64a0691d) - find why it did not promote (rust/gate/crates/lane snapshot.rs's correctness tier run, its moved/declines lines that hour); 477 T476's stalled-taking repair (closes on develop) is offered meanwhile but its staging handout may hold nothing to merge
      research: rendering
- [ ] T501 [kind: mechanism/tooling] the plan merger (make file-staged, the handout's merge of origin/main onto develop, 477 T427's section rules) stops on a section one side edited while the other archived it at its tick - 477 T457 (plan/53-t456-to-t459.md) and 483 T58 (plan.md): on origin/main 17054e3ccb each section is open and a builder's change edited it; on develop adc24c1342 the correctness tier ticked the task and moved the section to archive/plan-done (483's 050-T58-T58.md) - so every handout since ~16:30Z fails ('the builder changed the section ... which the clone removed') and landing froze (the GM, 2026-12-13): an archived section wins, with the other side's edit carried into its archive part, and the merge never stops for a person; the double tick that sets it up (develop at promotion, main at landing) is 477 T450/T480's
      research: rendering
- [ ] T502 [kind: local/tooling] a fix required before work can move on is never put to the GM (the GM, 2026-12-13: 'If there is a required fix that must be made before moving forward then why should I **ever** need to approve it?!'): escalation-check KEPT 477#3, the round arbiter's process-fault remedy weighed against the GM's earlier instruction, and landing stayed frozen ~2 h waiting on him - escalation-check's rubric cuts any item whose only choice is whether to carry out a required fix (an arbiter's process-fault or continue ruling, a red the lane needs fixed), and the session carries the fix out as the ruling says; .claude/agents/escalation-check.md and docs/process (the ESCALATION ident) state it, with the GM's words
      research: rendering
- [ ] T503 [kind: mechanism/tooling] the plan merge's archived-section rule (477 T501, carry/sections/archived.rs's by_section) reaches the carry's and hand-in's work-tree merges alone: fast_track/spec_files.rs (the promotion's merge under staging, the filing's lay onto develop, a merge-tree with no work tree, its archive parts settled after the plan by archive_index.rs) and pull_archive.rs's by_section still stop on 'the builder changed the section ..., which the clone removed' where one side archived a section the other edited - give each merged_with with an archive test on its commits and carry the open words into the settled tree's part
      research: rendering
- [ ] T504 [kind: mechanism/tooling] the watchdog writes none of make lane-wait's own owed lines - the dead runner, the unserved hand-ins, a stalled batch (STALL_S), the heartbeat with a runner alive, the frozen tier and an unheld repair (rust/gate/crates/lane/src/wake.rs's wait loop, promotion.rs) - so the pool-idle Stop's Stalled hold still asks a lane-wait where a runner lives (477 T494 left it, rust/guard/src/guards/pool_idle_hooks/lane.rs's stall_watched); fold those writes into the watchdog's check so it alone is the coordinator's standing wake source
      research: rendering
- [ ] T505 [kind: local/tooling] the pool-idle Stop's Held and Stalled blocks still name make lane-wait alone though a running watchdog now passes them (477 T494; rust/guard/src/guards/pool_idle_hooks/lane.rs's lane_refusal) - name the watchdog first as the Unwoken block does (477 T488), its message-check owed
      research: rendering
- [ ] T506 [kind: mechanism/tooling] lane-444 formed with 483 T59 (7237f27e26) in its changes though the lane log's eject line (check-2512, r488, lane.jsonl line 24016) read it ejected 3.5 min before (batch line 24024): runner/run/snapshot.rs of_snapshot should drop it by l7r_shared::lane_log::less_ejected; reproduce against the live log and fix; 477 T467 made the resulting eject settled, not a stop
      research: rendering
- [ ] T508 [kind: local/tooling] spec-cycle stops for a session ruling on items its own reviewers could rule: on 2026-12-13 486's spec and plan cycles stopped six times (open items, a disputed fact, a figure's re-count, a hook notice) each needing a fresh dispatch of ~2-20 min, the session's every ruling a restatement of the record or 'carry on'; a drafter's open item that spec-fidelity or the plan review can rule goes to that reviewer the same round, and only an item no reviewer can rule (the GM's words silent, a genuine fork) stops the cycle
      research: rendering
- [ ] T509 [kind: local/tooling] the stall watchdog marks a headless builder's stall on the GM's own tab: session 59455a97 (claude -p BUILDER-BRIEF 485 T17, cwd b1, pid 3362157) finished its report at 13:07Z 2026-12-13 but never exited, held 4h46m by the user-level memwatch 'wait' asyncRewake Stop hook (a 5 s loop up to 86400 s), and from 22:32Z every pass logged 'stalled b1-db ... marked %0 (own)' - %0 is the GM's terminal pane, so his title read `STALLED 4h38m - b1-db`: a session with no pane of its own is never marked on another's pane (its stall logged, and a runner-started builder whose report is written and whose process outlives it is ended and said in the lane's line)
      research: rendering
- [ ] T510 [kind: local/tooling] segment::tests::kept's a_blank_redraw_logs_its_cause_beside_the_kept_line asserts the kept line's age as exactly 600 s by the wall clock, so a loaded run reads 605 s and fails (rust/gate/crates/lane/src/segment/tests/kept.rs:237; red in 477 T500's builder-checks 2026-12-13, 1130 passed 1 failed, green alone): pin the clock or assert the age at least 600 s
      research: rendering
- [ ] T511 [kind: local/tooling] the round arbiter's tooling fix of ask:lane-465-stale: the lane runner ends by itself, as make lane-end would, a batch whose run stops on a row naming no change of the batch when develop has moved past the batch's snapshot, with one info line naming the row and the newer develop commit, so the next batch snapshots develop's tip without an arbiter ask or a hand lane-end (lane-444, 11.5 min measured, and lane-465 both waited on that step); red-first on a batch stopped by a stale gate; hand in with ARBITER_FIX=ask:lane-465-stale
      research: rendering
- [ ] T512 [kind: local/tooling] spec-cycle commits text that make quick's house-style check refuses - 488's pass copies (2026-12-14) kept British spellings in our own prose, ruled verbatim by the cycle, and lane-467's preflight failed on them, its bisection ending on 483 T59 and landing nothing: a spec-cycle or spec-amend commit runs the house-style check over what it wrote, and only text inside quotation marks keeps another's spelling
      research: rendering
- [ ] T513 [kind: local/tooling] a fix-up of a batch of many changes is never dispatched by the runner: lane-468's fix-up r512 (43 tasks) took tree b1 at 2026-12-14T02:03Z, but builder-tree could not check out its task branch (git checkout -B task/477-T468+485-T20+...+T511 failed - the name of 43 task ids) and no builder started; the lane sat 40+ min 'awaiting its fix-up' with no line saying why, and a runner restart did not help - name a fix-up's branch by its repair (task/r512) and say a failed dispatch in the lane's line
      research: rendering
- [ ] T514 [kind: mechanism/tooling] rebuild 477 T488's session-start watchdog (l7r-guard --watchdog-start, pool_idle_hooks/autostart.rs, its SessionStart asyncRewake entry routed by T498's l7r-hook Watchdog, the Unwoken block naming make watchdog first), reverted from staging by repair r514: batch lane-468's rust/guard cover red on autostart.rs lines 72 and 81 (the gate's spawn and its map_or_else over the spawn's result, no test reaching them) - with a test of a gate that runs and one that cannot be spawned
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
