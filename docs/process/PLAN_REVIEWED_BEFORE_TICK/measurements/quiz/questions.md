sources:
- /diagram/.git/l7r-decision-quiz/PLAN_REVIEWED_BEFORE_TICK/writer/bundle.md
- rust/gate/crates/plan/src/plan.rs
- rust/gate/crates/plan/src/plan/history/index.rs
- rust/gate/crates/plan/src/plan/status.rs
- rust/gate/crates/plan/src/plan/task.rs
- rust/gate/crates/plan/src/plan/record.rs
- scripts/gates/plan-gate.sh
- git show HEAD:docs/process/PLAN_REVIEWED_BEFORE_TICK/refs.json
- specs/483-process-ident-format/tasks.md
- specs/483-process-ident-format/archive/tasks-done/022-T40-T40.md
- specs/483-process-ident-format/archive/tasks-done/024-T46-T46.md
- specs/483-process-ident-format/archive/tasks-done/026-T45-T45.md
- specs/483-process-ident-format/archive/plan-done/027-T38-T40.md
- specs/483-process-ident-format/archive/plan-done/030-T45-T45.md
- specs/243-plan-decisions-reviewed-before-tasks/research.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/004-T241-T300.md
- specs/451-time-retro-and-efficiency/archive/plan-done/034-T227-T263.md
- specs/451-time-retro-and-efficiency/archive/plan-done/035-T265-T272.md
- specs/451-time-retro-and-efficiency/archive/plan-done/041-T324-T359.md
- specs/451-time-retro-and-efficiency/archive/plan-done/054-T388-T499.md
- specs/477-lane-builder-followups/archive/tasks-done/104-T311-T311.md
- specs/477-lane-builder-followups/archive/tasks-done/107-T317-T317.md
- specs/461-landing-lane/archive/tasks-done/003-T153-T173.md
- specs/464-develop-to-main-tier/archive/tasks-done/009-T141-T141.md

## Q1
kind: scenario
question: A session runs `make tick` for a task with PLAN_REVIEW_OK="unfilled template sections of tasks not started" set out of habit, and the plan gate holds nothing for that task. What happens to the tick and to the escape? And the same at a push?
answer: The tick proceeds on the gate's own answer; the escape is dropped, never honored or recorded - the tick prints "the plan gate owes nothing - drop PLAN_REVIEW_OK", and nothing is written to the guard log or the bypass records. At the push, plan-gate.sh asks the gate first: with nothing owed it prints "plan-gate: the plan gate owes nothing - drop PLAN_REVIEW_OK" and exits 0, recording nothing. The gate is asked before the escape is read. The thing to do is drop the variable.
source: rust/gate/crates/plan/src/plan.rs, tick_gate_in, the line `.map(|_| "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK".to_owned())` (line 182, the return at line 202); scripts/gates/plan-gate.sh line 36; task 451 T262 (specs/451-time-retro-and-efficiency/archive/tasks-done/004-T241-T300.md)

## Q2
kind: scenario
question: A tick is refused because a feature's plan blocks have no current CLEAR review. The session retries with PLAN_REVIEW_OK=yes. What does the gate do, and what does an escape need to be honored, and what does an honored one leave behind?
answer: Refused again: "PLAN_REVIEW_OK needs a REASON, not just a value - two words and eight characters", logged to the guard log under the rule PLAN_REVIEW_OK-no-reason. An escape with a real reason (two words or more, eight characters) is honored only where the gate holds something: the tick passes as "plan gate BYPASSED", logged `escaped` (plan-review-ok) and written to the bypass records (`make audit` lists them) with what was held - each feature, its rule and the blocks listed - and the task the tick asked for. The compliant route is instead to get the blocks reviewed (`make plan-delta F=<n>`, spec-fidelity's PLAN REVIEW mode, `make plan-verdict`).
source: rust/gate/crates/plan/src/plan.rs, tick_gate_in, the refusal at line 207 ("tick: refused - ... have no current CLEAR review (feature 243)"), the no-reason exit at line 211, the bypass at lines 213-218; scripts/gates/plan-gate.sh lines 41-46; tasks: feature 243 (the escape with a reason), 451 T262 and 474 T12 (the held blocks and the task in the record)

## Q3
kind: scenario
question: In a busy feature under review-tier builder, a builder's task T308 has its own plan section reviewed CLEAR, but the preamble, ## Summary and other builders' sections were edited since their reviews. The builder runs `make tick`. Is it refused?
answer: No. A tick asks only its own section, the ticked tasks' sections it cites, and the blocks outside every task's section that hold a feature-level decision (D<n>) it cites. The tick passes, and names the rest still owed - "not asked of T308, which neither owns nor cites them: N other block(s) of plan.md owe a review (...) - `make plan-delta F=<n>` builds it" - without refusing on them. Those blocks are left to `make plan-delta` and the push.
source: rust/gate/crates/plan/src/plan.rs, tick_gate_in, the unasked note at line 200 (the pass at line 202), the scope from status.rs `cited_scope` / `tick_held`; task 477 T311 (specs/477-lane-builder-followups/archive/tasks-done/104-T311-T311.md)

## Q4
kind: scenario
question: A push lands one newly ticked task of a feature whose plan has other blocks owed a review. The push itself also edits the plan's ## Summary block, which nobody re-reviewed, and leaves the other owed blocks as they were. What does the push's plan gate ask, and what is the result?
answer: The push asks what it lands (each task it ticks: its section and what it cites, as a tick's scope) and what it changes or removes that a ticked task or no task owns (a ticked task's section, a block outside every task's section), read against the range's base; a block the push leaves as it was is not the push's to ask, and an open task's section stays its own tick's. So the edited ## Summary is held: `l7r-gate plan push` prints the feature, rule (plan-review-stale) and reason and exits 1, and plan-gate.sh refuses the push ("PLAN GATE: a feature with ticked tasks has no current CLEAR plan review"). Fix: review the changed block (`make plan-delta`, spec-fidelity, `make plan-verdict`); or PLAN_REVIEW_OK with a reason, recorded with the blocks held. Only a feature with a ticked task is asked at all; with no base readable, the whole 451 T84 scope applies.
source: rust/gate/crates/plan/src/plan.rs, the `push` verb, `reply(lines, String::new(), i32::from(!found.is_empty()))` (lines 777-792, via task::push_owed and status::push_scope); scripts/gates/plan-gate.sh lines 54-62; task 477 T317 (specs/477-lane-builder-followups/archive/tasks-done/107-T317-T317.md)

## Q5
kind: scenario
question: The review tier is develop-to-main. A builder whose task has no plan section runs `make decide`. What is it told, and what does the plan gate ask at the push in place of each builder's plan review?
answer: `make decide` answers (exit 0, not a refusal) that at review-tier develop-to-main the task owes no plan section and no make decide: commit with a Decisions: list - each choice the task line did not dictate, with its why - which the tier's batched review reads. At the push, the builder's per-task plan review is not asked; the tier's one batched review is: for the lane's snapshot batch (L7R_LANE_BATCH named, hand-in-base staged), one row `tier-review-owed` while its review is owed (make tier-review DO=bundle, one spec-fidelity agent, DO=record) or `tier-review-red` while its findings are open (the fix-up builder, then DO=fixed); nothing for a push by hand, a tooling landing, an origin batch or another tier. At review-tier builder both behave as before (section, decide, per-task review).
source: rust/gate/crates/plan/src/plan.rs, decide, the tier line at line 283; the push verb's tier branch (lines 781-786) and tier_review_owed_for's rows (lines 845-846); tasks 461 T173 (specs/461-landing-lane/archive/tasks-done/003-T153-T173.md) and 464 T9 / T28

## Q6
kind: scenario
question: The plan history's kept texts directory (`texts/` beside the history index) grows past 4 MiB. What does the code do, is 4 MiB a researched or measured target, and what does a text dropped from it cost?
answer: Keeping a new text prunes the directory, dropping the files read least recently (by mtime; the text just written is never dropped; every file counts) until it is at most TEXTS_CAP, 4 MiB across every plan. The number is a GUESS knob (451 T478), sized from a measurement: one 35-task landing check and plan push kept 60 texts, 728 KB, and the clone's directory held 108, 1.3 MB, that day, so the cap holds about five such passes. A text past the cap costs one version's fetch from git when asked again - never a wrong answer.
source: rust/gate/crates/plan/src/plan/history/index.rs, the PROCESS citation over `pub(super) const TEXTS_CAP: u64 = 4 << 20;` (lines 268-272) and keep_text / prune; task 451 T478

## Q7
kind: history
question: Why does the project have a gate that refuses a tick without a plan review at all, and why does the reviewer read every decision in the plan rather than only those the author marks as narrowing the spec?
answer: Feature 239 (2026-09-13) shipped two narrowings of a rule the GM had accepted - its plan's P2 limited spec-lint check 5 to features 239 and later, and the code added an unwritten condition - with every task ticked and both pushes made; the spec-fidelity check constitution XVI requires before an exception never ran, and once run it ruled both NOT LEGITIMATE (the first exempted feature 236's amendment, the very case the rule was for), costing a second fix, gate, push and filter round. A plan is written after the spec's verdict and nothing read it. P2 was framed as a question the spec left open, not as a narrowing, so a gate reviewing only author-marked narrowings would not have seen it.
source: specs/243-plan-decisions-reviewed-before-tasks/research.md R1; scripts/gates/plan-gate.sh header; plan.rs module doc (feature 239's P2)

## Q8
kind: history
question: Why is the plan gate asked at the push as well as at `make tick`, and why does it check only that a review was recorded and current, not that it was good?
answer: A box can be ticked by a hand edit of tasks.md, which nothing refuses (feature 243 spec D4), so the push - where a gate holds - checks every feature its delta touches that has a ticked task, read at HEAD because HEAD is what lands; a feature with no ticked task (a plan still being drafted) passes (D3). It is deliberately coarse, like review-gate.sh: whether the review was good is spec-fidelity's judgment in its PLAN REVIEW mode, not the gate's.
source: scripts/gates/plan-gate.sh header (feature 243, spec D3, D4); specs/243-plan-decisions-reviewed-before-tasks/research.md

## Q9
kind: history
question: On 2026-11-25/26 most plan-gate escapes cited "unfilled template sections of tasks not started", and a task was filed to stop the gate counting unstarted tasks' stubs. What happened to that task, what was done instead, and why?
answer: 451 T261 was withdrawn: its premise was false. Its builder replayed 12 escape records at their commits before writing any code and found the briefed change would be a no-op - since 451 T84 the gate's scope (`in_scope`) already drops every block of an unticked, unasked task's section, so a stub was never counted (a fix proposed for something 451 T84 had already settled). The high figure counted the WORDING of a standing reason the session carried from push to push: in 7 of 12 replays the gate owed nothing, and 155 of 160 records named a cause the gate never had; what was truly held was 449's withdrawn tasks' edited sections, three ticked tasks' stubs and a renumbered Approach block. 451 T262 did the real fix: the gate is asked before the escape is read, a clean gate says "drop PLAN_REVIEW_OK" and records nothing, and an honored escape's record carries the blocks actually held, so audits classify escapes by what was held, never by the reason's wording.
source: 451 T261 and T262 task lines (specs/451-time-retro-and-efficiency/archive/tasks-done/004-T241-T300.md); specs/451-time-retro-and-efficiency/archive/plan-done/034-T227-T263.md item 12; plan.rs bypass_record WHY; plan-gate.sh header

## Q10
kind: history
question: Feature 451 T84 had a tick answer for its own task, every task ticked before it and every block outside a task's section. Why was that narrowed for the tick (477 T311) and the push (477 T317)?
answer: Under review-tier builder each builder's review clears only its own section, while other builders write theirs in parallel, so in a busy feature the whole-feature scope was never CLEAR: check-2132 refused 477 T308's tick on "preamble, ## Summary, ## Task sections" (3 blocks changed) though T308's own section was CLEAR in round 1, and the BUILDER_PRE_REVIEW trial could not tick in 477. So the tick asks its own section and what it cites, naming the rest unasked; the push was likewise held on blocks no landing task touched (477's plan.md 33 KB), so it asks what it lands and what it changes, a block it leaves as it was being the tick's and `make plan-delta`'s.
source: tasks 477 T311 and T317 (specs/477-lane-builder-followups/archive/tasks-done/104-T311-T311.md, 107-T317-T317.md); status.rs cited_scope and push_scope WHY

## Q11
kind: history
question: A later session wants to fold the builder-stop hold and `make decide`'s deferral form and lint under PLAN_REVIEWED_BEFORE_TICK, since 481 T16 sorted their guard rows into its history. What was ruled, and why?
answer: 483 T40's conversion ruled them out of this decision (its other_holds): neither refuses a tick or a push, nor cites the ident. Their home is a separate open question filed as 483 T42 (the builder-stop hold and the deferral form, DEFER_FORM_OK); 483 T45 likewise ruled make decide's lint out, and its own task 483 T46 was withdrawn 2026-12-12, folded into T42 as the same home question. The Approach block refusal is TASK_APPROACH_ANSWERED's (approach.rs cites it), not this decision's.
source: specs/483-process-ident-format/archive/plan-done/027-T38-T40.md (Choices); specs/483-process-ident-format/archive/plan-done/030-T45-T45.md (findings 23-24); tasks 483 T42 (specs/483-process-ident-format/tasks.md), 483 T46 (archive/tasks-done/024-T46-T46.md)
