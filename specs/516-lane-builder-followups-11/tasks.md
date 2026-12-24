# Tasks - feature 516, 511's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t09.md`
- `tasks/02-t11-to-t12.md`
- `tasks/03-t14-to-t25.md`
- `tasks/04-t30-to-t33.md`
- `tasks/05-t32-to-t48.md`
- `tasks/06-t50-to-t49.md`
- `tasks/07-t53-to-t66.md`
- `tasks/08-t70-to-t89.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T91 [kind: local/tooling] hook_guards in rust/gate/crates/core/src/measure/tool_inventory.rs finds no guard: its pattern scripts/hooks/<name>-hooks.sh matches 0 of the 12 hook commands in .claude/settings.json, all scripts/hooks/l7r-hook, so check tool-signals looks at no guard for a record of its runs and make tool-yield lists none from the wiring (read from the code, neither command run)
      research: rendering
- [ ] T83 [bugfix] [kind: local/tooling] make lane-eject's reply says the runner 'reverts it on staging and the candidate' (asked() in rust/gate/crates/lane_batch/src/eject_ask.rs), but the runner holds the change out of the candidate and reverts nothing (rust/gate/crates/lane_snapshot/src/run/snapshot/asked.rs, red.rs): correct the reply and its test. Found by reading in 505 T82
      research: rendering
- [ ] T87 [bugfix] [kind: local/tooling] keeper() in rust/gate/crates/lane_batch/src/fixup_carry.rs drops a failure of git update-ref, while the owed line says the fix-up's commit is kept at refs/l7r/fixup-ended/<id>; the batch's ref is then deleted, so the commit could be lost unsaid: say the failure, or state why it is safe to ignore. Found by reading in 505 T82, not seen happen
      research: rendering
- [ ] T93 [kind: local/tooling] landed_on's comment in rust/gate/crates/lane_base/src/log.rs says a task main ticks would have its first pass refused as already ticked and be ejected, but a landing drops a ticked task and refuses nothing (rust/gate/crates/land_run/src/ticked.rs): correct the reason, and say whether reading such a hand-in as landed is still needed. Found by reading in 505 T82
      research: rendering
- [ ] T90 [bugfix] [kind: local/tooling] an ejection the tripwire holds is said as made though nothing was reverted: on_top in rust/gate/crates/land_carry/src/eject_revert.rs writes, for a held change whose revert would reach past its own files, an eject line with the red's own why (not revert) and an empty revert, so tier_eject in rust/gate/crates/lane/src/segment.rs reads it as an ejection (rechecking, one run too many) and held in rust/gate/crates/lane_tier/src/snapshot/red.rs words it ejected from staging by an empty revert; found by reading, not reproduced (505 T90)
      research: rendering
- [ ] T92 [bugfix] [kind: local/tooling] a carried review finding with no one feature is filed into closed feature 464 and refused: HOME in rust/gate/crates/lane_dispatch/src/review.rs is 464, whose spec Status is Done, make task-add refuses a closed feature (task_add/closed.rs) and FOLLOW_UPS in review/follow_ups.rs maps 468 and 470 alone, so the finding is left red with no task; found by reading, not reproduced (505 T90)
      research: rendering
- [ ] T72 [kind: docs/tooling] GM_ESCALATIONS_FILTERED: once its decision is converted, which no task files yet, the entries of part 3 on a question the documentation answers (2026-08-24) and on what goes to the GM (2026-09-12) of docs/gm-rulings/ held by 503 T43 joins it: the words copied whole into specs/503-top-level-tidy/rulings-2026-08-24.md and rulings-2026-09-12.md and compared the same, the rule in its card, the dated file named in its history.md
      research: rendering
- [ ] T74 [kind: docs/tooling] DOWNLOAD_COPY_MARKED_BY_GM: once its decision is converted, which no task files yet, the entry of part 3 on a page the container cannot fetch (2026-09-07) of docs/gm-rulings/ held by 503 T43 joins it: the words copied whole into specs/503-top-level-tidy/rulings-2026-09-07.md and compared the same, the rule in its card, the dated file named in its history.md
      research: rendering
- [ ] T76 [kind: docs/tooling] GATE_TIME_ATTRIBUTED: once its decision is converted, which no task files yet, the entry of part 3 on a task clock read, never estimated (2026-08-27) of docs/gm-rulings/ held by 503 T43 joins it: the words copied whole into specs/503-top-level-tidy/rulings-2026-08-27.md and compared the same, the rule in its card, the dated file named in its history.md
      research: rendering
- [ ] T78 [kind: docs/tooling] README_WRITTEN_BY_GM: once its decision is converted, which no task files yet, the entry of part 12 on a README written by a human (2026-08-24) of docs/gm-rulings/ held by 503 T43 joins it: the words copied whole into specs/503-top-level-tidy/rulings-2026-08-24.md and compared the same, the rule in its card, the dated file named in its history.md
      research: rendering
- [ ] T80 [kind: docs/tooling] MEASURED_MAX_BUILDERS: once its decision is converted, which no task files yet, the entry of part 12 on the 5-builder trial (2026-12-04) of docs/gm-rulings/ held by 503 T43 joins it: the words copied whole into specs/503-top-level-tidy/rulings-2026-12-04.md and compared the same, the rule in its card, the dated file named in its history.md
      research: rendering
- [ ] T82 [kind: docs/tooling] HOOK_SUITES_RUN_BY_CHANGE: once its decision is converted, which no task files yet, the entry of part 12 on hook tests skipped when no hook changed (2026-12-05) of docs/gm-rulings/ held by 503 T43 joins it: the words copied whole into specs/503-top-level-tidy/rulings-2026-12-05/part-2.md and compared the same, the rule in its card, the dated file named in its history.md
      research: rendering
- [ ] T84 [kind: docs/tooling] TARGET_TIME_RATCHETED: once its decision is converted, which no task files yet, the first sentence of the entry of docs/gm-rulings/part-3.md on several sessions relying on a short make done (2026-09-07) joins it: its rule in the card, specs/503-top-level-tidy/rulings-2026-09-07.md, where 503 T43 copied the words whole, named in its history.md
      research: rendering
- [ ] T86 [bugfix] [kind: local/tooling] the status line job segment still runs past its 0.5 s limit: 1,220 timeouts since 2026-12-17 and 423 on 2026-12-22 in ~/.cache/usage-cap-segment/failures.log, past the threshold docs/process/audits/status-segment-kept.md sets (any timeout in a day of builder load); the cause is not looked for yet, the last lines of segment-blank.log say another refresh held the lock - rust/gate/crates/lane/src/segment/kept.rs
      research: rendering
- [ ] T94 [bugfix] [kind: local/tooling] two small faults of rust/gate/crates/research, found while its comments were read (509 T05): (1) src/citations.rs footnote_form reads KEY_LINK and HREF_OF_KEY on the whole body, comments included, so a note of no form whose HTML comment holds a linked key is classed a citation, though the comment above it says a key only a comment names is no citation; (2) src/record/archive.rs refusals says 'its upload pending since' of a row whose outcome is missing or unknown, which covered refuses for another reason. Read in the code, not seen happen
      research: rendering
- [ ] T95 [kind: local/tooling] the work-budget tool drops or misstates what it is given (rust/gate/crates/trials/src/measure/budget_change/, read from the code, not run; found by 509 T21): sheets.rs change_cli checks ITEM_FLAGS[1..], so --items-at-10 on a pool-sheet stage is ignored without a word where the other three are refused; rules.rs set_budget ignores an ITEMS_AT_<h> of a size the derivation does not have, which change_budget refuses; set_budget holds a ruling to one raise by the entry's latest raised_on alone, so after a raise on another ruling or a lowering the first ruling opens a second raise; the growth refusal says 1.15 is n log n at most, but n log n reads 1.27 from 20 to 80 households; and shared.rs no_raise tells a pool-sheet stage to re-pin with LOWER=1, which set_cli refuses there
      research: rendering
- [ ] T96 [kind: local/tooling] the command measure depiction-replay always reports 0 for "owed now among the About-only edits": replay in rust/gate/crates/trials/src/measure/depiction_replay.rs builds about_only from the edits depiction_owed_by does not hold for and then counts those it does hold for (read from the code, not run; found by 509 T21)
      research: rendering
- [ ] T98 [bugfix] [kind: local/tooling] record modal-triage bundle with a --root that is not there exits 0 and says no pop-up is owed (rust/gate/crates/owed/src/record/triage.rs cli, its canonicalize falling back to the words given; rust/gate/crates/owed/src/record/triage/tests.rs asserts the 0), where translation-owed refuses such a root (rust/gate/crates/owed/src/record/translation.rs no_directory): a mistyped root reads as a clean record; found by reading, 509 T27
      research: rendering
- [ ] T97 [bugfix] [kind: local/tooling] a compiler-token wait under a scratch slot directory is booked to no category though the tokens are always the machine's: rust/gate/crates/rustc/src/rustc/phase.rs marks every slot-wait line scratch by world.slots.scratch, slot.rs's joined writes the token's wait by the same step
      research: rendering
- [ ] T99 [bugfix] [kind: local/tooling] L7R_COVER_JOBS likely does nothing while the token pool is on: rust/gate/crates/rustc/src/rustc/cover.rs passes its -j in cargo's words, which a cargo with a jobserver ignores (slot/jobs.rs says so); unmeasured, seen by reading
      research: rendering
- [ ] T23 [kind: docs/tooling] from 2026-12-27, compare the promotions turned red in the three days after 516 T19 reaches the coordinator's tool with the three before (25 of 327): docs/records/measurements/2026-12-23/516-t19-builder-steps/promotions.py, each red read for a crate that does not compile or a stale refs.json; write the verdict in docs/process/audits/builder-steps-taken-out.md
      research: rendering
