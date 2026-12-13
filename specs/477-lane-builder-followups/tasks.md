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
- `tasks/04-t407.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T411 [kind: structural/tooling] the md-size bar stalls the lane on files that only grow by appending (RN-190; at least seven stalls 2026-12-10 to -12, each a repair or hand split and a lane round): every rolling-series file (request.md, plan.md, tasks.md, a row-index CLAUDE.md) is rolled over where it is written - make task-add, make file-staged, a builder's hand-in and the lane's own landing roll it with the existing tools instead of refusing - and a non-rolling .md over the bar is refused at commit time in the writer's tree, never first at the lane
      research: rendering
- [ ] T414 [kind: local/tooling] the plan review's bundle (make plan-delta, make decide) holds only its own feature's request.md, so a task filed from another feature's request (477 T408 from 483's request.md, the GM's four cuts of 2026-12-12) was reviewed without the GM's words - the reviewer said so on 2026-12-12; pull in the request a block or task line cites
      research: rendering
- [ ] T416 [kind: structural/tooling] the run list dispatched without the coordinator (RN-191; the GM, 2026-12-12): the lane's runner, which already dispatches its own fix-up builders, briefs and dispatches the run list's next task as a tree frees, so a builder's finish wakes the coordinator only when its report owes the session something (a FOR THE SESSION item, a refusal, a GM question, a filed follow-up to place) or the run list is done or has landed on develop and main (one summary wake); measure the coordinator's wakes per landed task before and after
      research: rendering
- [ ] T413 [kind: mechanism/tooling] a builder's fixed sleep while its plan review is unanswered is told by rule alone (scripts/container/builder/common.md FOREGROUND, the brief's Long runs line, 477 T407): over 151 plan reviews to 2026-12-12, 48 fixed sleeps (timeout 170 tail -f /dev/null, sleep 150, tail --pid=$$) outlasted the reply, 4,636 s idle - a builder guard (builder_confine_hooks) naming make wait-reply FORM=plan-review on a Bash call that only sleeps while the builder's plan-review dispatch has no reply
      research: rendering
- [ ] T417 [kind: local/tooling] the status line's head reads '<Y> / <X> builders active' in place of '<X> build slots' (the GM, 2026-12-12: 'instead of X build slots, it will say Y / X builders active'): Y the builders working now (trees held by a live builder, the runner's repairs included), X the count it reads today (l7r_shared::builder_queue::builders); rust/gate/crates/lane/src/segment.rs slots(), its tests segment/tests/slots.rs, the doc comment's example and 470 T150/T155's history kept
      research: rendering
- [ ] T423 [kind: structural/tooling] a row-index CLAUDE.md is no rolling series (RN-190, T411's left half): rust/gate/crates/*/CLAUDE.md and their guide/ parts grow one row a task (lane-382: rust/gate/crates/lane/CLAUDE.md past the bar ejected 477 T151; land/CLAUDE.md 16,155 bytes on 2026-12-12) and are split by hand (468 T281); declare them a series in docs/settings/md-rolling.jsonl with a tool that moves a topic's rows into its guide/ part where the row is written, or the hand-in's md-size refusal (477 T411, hand_in/md_size.rs) stays their only guard
      research: rendering
- [ ] T419 [kind: mechanism/tooling] the run list's picks kept from the session at run-dispatch=runner (477 T416's follow-up): make builder-next, the pool-idle Stop and make lane-wait's offer wake still name a run-list pick the lane's runner takes within its 5 s poll (rust/gate/crates/lane/src/dispatch/run.rs), so a session that hand-briefs it in that window hands the task's held tree back to a second builder; pass such a pick over as the runner's (as repairs::runner_owned passes the runner's repairs) while a runner lives
      research: rendering
- [ ] T421 [kind: local/tooling] measure 477 T416's run-list dispatch after its trial (make tiers SET=run-dispatch=runner): the coordinator's wakes per task ticked on origin/main (its transcript's user entries that are no tool result, by kind, against git log origin/main's ticked commits) beside 2026-12-12's baseline of 151 wakes, 40 builder-report wakes (6 nothing owed) and 34 tasks ticked on main, and the lane log's run-dispatch, run-ended (owes true/false), run-refused and run-landed moves
      research: rendering
- [ ] T424 [kind: local/tooling] make pool-run TASKS= refuses a re-set naming the list's own joined follow-ups or in-flight tasks whose box is not open on develop yet (485 T03, T09; 477 T419-T423; 2026-12-12, three re-sets refused) - and a lane repair of a run-list task ejected at the lane (r474, 477 T407) is not offered until the task is re-listed: keep in-flight and joined entries through a re-set, and offer a listed task's repair
      research: rendering
- [ ] T425 [kind: local/tooling] a builder tree whose base (develop) lacks a sibling task's plan-review.json, still on staging, judges every changed plan block fresh (485 T02, 2026-12-12: 9 blocks judged, not 2; BLOCKED round 1 on D3-D6, plan decisions not its own, one plan amendment and a resume to clear) - make plan-delta reads staging's plan-review.json verdicts for blocks whose hashes match, as it reads its own
      research: rendering
- [ ] T426 [kind: local/tooling] an integrate repair superseded by a later one stays open and wakes the session every 30 minutes as 'owed with no builder' (r476, 2026-12-12 21:40: main into staging on segment/active.rs; r477 at 21:44 names the same unit and more, owned by the correctness tier's runner) - close an integrate repair whose units a later open one of the same kind covers, and offer neither to the session while the runner owns the later
      research: rendering
- [ ] T427 [kind: mechanism/tooling] make file-staged stops on plan.md/tasks.md conflicts where both sides only appended task stubs (### T<n> sections, task lines) - four hand merges by the session on 2026-12-12 (CARRY_HERE_OK, about 10 min each, one of which dropped a plan amendment's text until a three-way redo): resolve an append-only stub conflict by keeping both sides' sections and lines in task order, and stop only on a changed hunk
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
- [ ] T445 [kind: local/tooling] make wait-reply FORM=plan-review misses a CLEAR worded 'I recorded **CLEAR** ...' (bold, mid-sentence) and waits its full 160 s (477 T413's builder, 2026-12-12) - read the verdict the reviewer recorded (plan-review.json) or match the bold form, with a test on each wording seen
      research: rendering
- [ ] T446 [kind: mechanism/tooling] make lane-wait still wakes the coordinator for every lane event (a batch landed, a red, a fix-up owed and alive, a 60-minute stall line) - the GM's RN-191 asked for a wake only when something is owed the session or the run list has all landed on develop and again on main: give lane-wait a quiet mode at run-dispatch=runner that wakes on (a) a repair or question owed the session, (b) the run list wholly on develop, (c) wholly on main, (d) a stall past a ceiling with nothing alive working it; measure the coordinator's wakes per landed task before and after (T421)
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
