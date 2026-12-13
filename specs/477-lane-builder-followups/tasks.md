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
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T423 [kind: structural/tooling] a row-index CLAUDE.md is no rolling series (RN-190, T411's left half): rust/gate/crates/*/CLAUDE.md and their guide/ parts grow one row a task (lane-382: rust/gate/crates/lane/CLAUDE.md past the bar ejected 477 T151; land/CLAUDE.md 16,155 bytes on 2026-12-12) and are split by hand (468 T281); declare them a series in docs/settings/md-rolling.jsonl with a tool that moves a topic's rows into its guide/ part where the row is written, or the hand-in's md-size refusal (477 T411, hand_in/md_size.rs) stays their only guard
      research: rendering
- [ ] T421 [kind: local/tooling] measure 477 T416's run-list dispatch after its trial (make tiers SET=run-dispatch=runner): the coordinator's wakes per task ticked on origin/main (its transcript's user entries that are no tool result, by kind, against git log origin/main's ticked commits) beside 2026-12-12's baseline of 151 wakes, 40 builder-report wakes (6 nothing owed) and 34 tasks ticked on main, and the lane log's run-dispatch, run-ended (owes true/false), run-refused and run-landed moves
      research: rendering
- [ ] T428 [kind: local/tooling] the working-tree archive resolver (rust/guard/shared/src/speckit/archive/merge.rs, resolve) judges a same-name part (465 T06) by listed() over the MERGED index, which names the stopped side's own unrenamed parts too: a task archived on both sides where the incoming side added no part (collide false, its task filed into a part the base held) is reported folded but never cut, its box left twice in the stopped side's part; the fast track's tree merge (477 T372, archive_index.rs) judges it by the incoming side's index and cuts it in place - give resolve the same test (side 3's index), with the in-place case's test
      research: rendering
- [ ] T429 [kind: local/tooling] the archive index merge keeps a part's old name when the other side renamed it in an earlier merge (477 T383's finding, 2026-12-12: the root of T381's dangling 097-T343-T343) - T381's spec-lint check catches the result; fix the merge rule (rust/gate archive merge resolve) so the renamed part's old entry is dropped, red-first; withdraw if T381 (bd37fc6404) already changed the rule
      research: rendering
- [ ] T431 [kind: mechanism/tooling] a spec-cycle's plan-review round 2, dispatched in spec-cycle.md's one MODE 2 form, is rewritten by rust/guard/src/guards/review_round_hooks.rs as a spec VERIFY round (spec-fidelity-verify, the spec's FAITHFUL as previous verdict, 'round 1 of a new pass'); 485's first plan 2026-12-12: returned unreviewed 19:38:49Z-19:39:04Z, re-sent with REVIEW_ROUND_OK 19:41:43Z, about 3.5 min lost (docs/records/measurements/2026-12-12/477-t391-frozen-spec-cycles/record.md)
      research: rendering
- [ ] T430 [kind: local/tooling] check-tool-signals red in check-2433's hooks-test: rust/gate/crates/checks/src/checks/procedures.rs records check-procedures (485 T02), which scripts/tool-registry.json lacks - add its row with its kind and what it does
      research: rendering
- [ ] T432 [kind: mechanism/tooling] rust/guard/src/guards/review_round_hooks.rs's later-round preamble quotes a spec-cycle's STOPPED reply as the previous verdict and counts the round as 'round 1 of a new pass after FAITHFUL'; 485's first spec rounds 2 and 3 (2026-12-12 19:10:13Z, 19:14:45Z), the judges rebuilding round 1's items by hand (/diagram/.git/l7r-spec-cycle/485-r2-fidelity.md, 485-r3-fidelity.md)
      research: rendering
- [ ] T434 [kind: speed/tooling] make scratch-sweep with no build running walks the build cache up to three times - sweep.rs budgeted()'s targets() byte sum, cargo.rs plan()'s bytes() and evict::choose, then prune::plan - over 797,864 entries (697,618 under incremental/, 19 build directories, 2026-12-12): one DRY=1 run on that branch took 9.2 s at load 33 against 0.62-0.92 s with a build running after 477 T370's parallel prune; one walk serving all three
      research: rendering
- [ ] T435 [kind: local/tooling] a plan amendment run to FAITHFUL by spec-cycle leaves its changed plan blocks without a CLEAR in plan-review.json, so the landing's plan gate refuses every batch carrying the feature's ticked tasks (485, 2026-12-12: lane-435 refused, halved; the session ran make plan-delta F=485 and a MODE 4 review by hand, CLEAR for 3 blocks) - the spec-cycle records the changed blocks' plan review (or runs MODE 4 on them) before it returns FAITHFUL
      research: rendering
- [ ] T436 [kind: mechanism/tooling] priority is a property the tools carry, not a list the session rebuilds by hand (the GM, 2026-12-12: 'when I ask for something to be prioritized that's not something our tooling supports, i.e. you need to remember to do something about it?'): make prioritize T= F= moves a task to the run list's head AND pulls ahead what it waits on (its Blocks:, its line's 'after T<n>' / 'once T<n> lands', a follow-up it names as owed before switching on) and its own follow-ups as they are filed (FOLLOW joins them beside the parent, not at the end); make pool-run re-sets keep the order without the session re-typing the list. Measured 2026-12-12: T416's prerequisites T419/T420 sat at places 27/28 for ~2 h after the GM named T416 top priority; six hand re-sets of the list, each dropping ids by hand
      research: rendering
- [ ] T438 [kind: mechanism/tooling] a run list at run-dispatch=runner whose runner idled out (LANE_IDLE_S, 3600 s, no hand-in and no run builder) is not taken again when a tree is freed by make builder-tree-release by hand, the one release with no hand-in left after 477 T420 (make pool-run and builder-done ALREADY_BUILT= start it): start the runner from builder-tree-release where the knob is runner and a run list stands, or hold the idle clock while the run list has an unsettled task (rust/gate/crates/lane/src/runner.rs work, rust/gate/crates/lane/src/dispatch/run.rs after_verb)
      research: rendering
- [ ] T440 [kind: local/tooling] make wait-for refuses its own documented ref: form - COND="ref:refs/heads/develop <commit>" (short or full sha) answers 'is no condition' while its usage names 'ref:<ref> <commit>' (2026-12-12, twice) - parse the form it prints, with a test on each form the message names
      research: rendering
- [ ] T437 [kind: local/tooling] the run list's left count (rust/guard/shared/src/builder_queue/policy/run.rs, confine) counts only names with an open box the ranking reads, so a name make pool-run keeps with its line in a builder's tree alone, or in a feature the coordinator's tree lacks, is not left and the run can read done while it waits (477 T424, 2026-12-12)
      research: rendering
- [ ] T443 [kind: mechanism/tooling] make file-staged stops on docs/process/reviewer-notes/part-<n>.md where one side moved an item out (staging's roll-over took RN-190 from part-15) and the other appended an item after it (the clone's RN-191): carry/words.rs says 'both sides changed the same words: ``' - the session's hand merge ebad2a52ac on 2026-12-12, replayed by 477 T427 through take_main::merge_as, still stops; merge a notes part by item (<!-- item: RN-<n> --> blocks) as a set
      research: rendering
- [ ] T444 [kind: docs/tooling] rust/guard/guide/03-guards.md is 19,908 bytes (measured 2026-12-12, wc -c), so 477 T413's row for builder_confine_hooks/sleep.rs (~125 bytes) would pass the 20,000-byte md-size bar: split the part by whole lines (plan D1 of 481) and add the row
      research: rendering
- [ ] T445 [kind: local/tooling] make wait-reply FORM=plan-review misses a CLEAR worded 'I recorded **CLEAR** ...' (bold, mid-sentence) and waits its full 160 s (477 T413's builder, 2026-12-12) - read the verdict the reviewer recorded (plan-review.json) or match the bold form, with a test on each wording seen
      research: rendering
- [ ] T446 [kind: mechanism/tooling] make lane-wait still wakes the coordinator for every lane event (a batch landed, a red, a fix-up owed and alive, a 60-minute stall line) - the GM's RN-191 asked for a wake only when something is owed the session or the run list has all landed on develop and again on main: give lane-wait a quiet mode at run-dispatch=runner that wakes on (a) a repair or question owed the session, (b) the run list wholly on develop, (c) wholly on main, (d) a stall past a ceiling with nothing alive working it; measure the coordinator's wakes per landed task before and after (T421)
      research: rendering
- [ ] T447 [kind: local/tooling] specs/477-lane-builder-followups/archive holds 2 parts its index.json lists nowhere, plan-done/142-T397-T402.md and tasks-done/187-T402-T402.md, on staging 4b99c9c07e and main a7104f6867 alike (found by repair r481)
      research: rendering
- [ ] T450 [kind: local/tooling] 477 T402 ticked twice - by the lane on main (2c16efbc98) and by the session's make tick on staging (38589fb764, archive plan-done/142-T397-T402.md) - and the lane now owes it a third tick it cannot make ('no ### T402 Approach block in plan.md'; the section is in archive plan-done on develop) and says so on every lane-wait wake (2026-12-13): a tick owed for a task whose box is already archived is settled, not owed; and make tick refuses a task the lane owes its tick (the session should not tick a landed task by hand)
      research: rendering
- [ ] T451 [kind: local/tooling] the coordinator guard (rust/guard/src/guards/coordinator_hooks.rs, COORDINATOR_ONLY_ORCHESTRATES) refuses a write under specs/*/archive/** while a merge is in progress in the coordinator's tree (MERGE_HEAD set), even with COORDINATOR_EDIT_OK, naming git merge --abort then make archive-split F=<feature>; and make file-staged's stop message (rust/gate/crates/land/src/land/file_staged.rs ~920) names that route, not 'merge it by hand', when an archive path conflicts (escalation-check EXTEND, 2026-12-13: the session's hand merges of 477's archive on 2026-12-12 renumbered parts, left a broken index.json in a merge base, and with a fast-forward filing stopped the correctness runner twice)
      research: rendering
- [ ] T452 [kind: mechanism/tooling] the clone-sync hook's automatic merge of GitHub main into the coordinator's tree (7e997e81f6, 2026-12-13) gave the tree an archive staging did not hold, so every later make file-staged stopped on 477's archive (a merge base whose index.json is not JSON) and the runner's handouts were refused for the clone's unfiled commits; the session moved the tree back onto staging's tip by hand and re-filed two tasks (T448 to T450, T449 to T451) - under the staged tiers the coordinator's tree takes staging (or develop), never main directly; promotion's integrate brings main
      research: rendering
- [ ] T453 [kind: mechanism/tooling] at run-dispatch=runner the lane's runner tries the run list's next brief only when a tree frees, so one refused brief (04:39Z, 477 T446: the clone held an unfiled commit) left five free trees idle with 26 tasks listed and no retry - a re-set of the list (04:55Z) started nothing either: the runner retries the run list on every sweep while a tree is free and the count allows, and a refusal whose cause clears (the clone filed) is retried at once (2026-12-13; the GM saw '0 / 4 builders active')
      research: rendering
- [ ] T455 [kind: local/tooling] a task built inside another's hand-in (477 T437 in T424, T441 and T442 in T436; ALSO= on builder-done) keeps its unfilled make task-add plan stub, so its tick at promotion is refused ('section is the unfilled make task-add stub', check-2464, 2026-12-13) and is owed again on every promotion: builder-done ALSO= writes each also-task's section from the carrying task's (a pointer to it) so the tick goes, or the tick reads ALSO's carrier
      research: rendering
- [ ] T457 [kind: local/tooling] make builder-done commits the tree whole, so a builder's own output redirected under the tree (483 T54, 2fd9ab81de: an empty scratchpad/483-t54-done.log) lands in the repository - refuse or leave out new files under scratchpad/ and other untracked scratch paths at the hand-in, naming them; and remove scratchpad/483-t54-done.log from the tree (2026-12-13)
      research: rendering
- [ ] T461 [kind: local/tooling] the Stop hook's 'A MAKE RUN THIS SESSION STARTED IS STILL RUNNING' names the lane runner's own make builder-brief (run-dispatch=runner) as the session's, blocking the coordinator's Stop each time the runner briefs (2026-12-13, pids 3825500, 3441702) - count only make runs whose process ancestry is the session's shell, not the runner's
      research: rendering
- [ ] T464 [kind: mechanism/tooling] a task filed while a run list stands is held 'for the GM's go (filed under make pool-run)' unless it is a listed task's follow-up, so the session's own filings sat unworked overnight (15 on 2026-12-13: 477 T435, T440, T447, T453, T455-T457, T459, T461, T462, 483 T58, 485 T05, T06, among them T453, the runner's retry) against the GM's rule that filed fixes are worked at once - a tooling or bug filing by the session joins the run list (at its end, or by make prioritize), and a hold is said in the filing's own output
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
