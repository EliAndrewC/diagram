# Feature work and the subagent-check TDD procedure - part 4 of 4

Part 4 of [feature-work.md](../feature-work.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The development workflow of the root CLAUDE.md, in full (continued)

(the section's last two rules, from "A bundle of small tasks pays the fixed cost once" on, moved here from part 3 when it neared the 20,000-byte bar, 500 T10)

<!-- PROCESS: STATIC_RUNS_PER_TASK.whole_task_counted -->
- **A bundle of small tasks pays the fixed cost once** (feature 451 T141; the GM 2026-11-22, `specs/451-time-retro-and-efficiency/request.md`, "The GM, 2026-11-22, on bundling small tasks (T141)"). Open tasks tiny enough to be worked at the same time go as one: `make task-start F= T=Ta,Tb,Tc` (commas or spaces) marks
  the bundle - every member's refusal asked first, nothing written while one stands; a phase task is never a member - under its
  first task, which the event log, the static-runs guard and the plan-round tripwire count it by, so its `make static` runs and its
  review rounds count once. Its ONE plan section is `### Ta, Tb, Tc (bundle)` (the alone-off table) and `### Ta, Tb, Tc Approach
  (checklist part A)` (the 12 items, each answered per task where they differ), with each member's own template headings, which
  `make task-add` wrote, deleted - `make decide` refuses a member whose section stands apart, or a `T=` that is not the heading's
  list. `make closing-checks T=Ta,Tb,Tc F=` judges the members' files together as one task's, another task's red still apart;
  `make decide F= T=Ta,Tb,Tc` prints one MODE 4 dispatch judging every task in it; its one verdict, recorded under the first task,
  is written under each member, so the tick, the push, `plan decided` and the builder-stop guard read it as each task's; the hand-in,
  `make builder-done F= T=Ta,Tb,Tc MSG=`, ticks them all, and the lane lands them.
  Median fixed cost a bundle shares, over 451's 107 landed tasks (measured 2026-11-22,
  `make where-time` and `make feature-report`): 1 builder, 2 review rounds, about 10 min of closing-run time.
- Run the chain end to end, unattended. The GM starts work and leaves: answer each stage's own
  questions, record each decision in the artifact where it arose, and stop only when a wrong guess
  would cost an hour-plus to unwind or the thing genuinely cannot be done. Persistence means
  PROGRESS, not changes: when stuck, the next step is a measurement. A PROCESS stop - a cap, a waiver,
  a stuck choice of route - goes to the round arbiter first (`make arbiter-ask`), never straight to
  the GM (feature 379, GM 2026-10-10, `specs/379-arbiter-fix-made-not-lost/request.md`, "Amendment 2 (2026-10-10, same session)"); what to build stays the GM's question.
- Do the literal thing. Asked for X, build X, never "X except where Y". An
  exception that still looks necessary is put to an independent `spec-fidelity` subagent with the
  GM's request verbatim; if it agrees, carry on and raise it with the GM once the implementation
  works.
<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.start_not_held -->
<!-- PROCESS: SPEC_REVIEWED_BEFORE_BUILD.independent_review -->
<!-- PROCESS: SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused -->
- A spec is reviewed against the GM's own words by `spec-fidelity` before implementation
  (`scripts/gates/review-gate.sh` refuses the push otherwise). **Building may begin before the PLAN review returns** (the GM
  2026-11-25, pre-approving the talk's item 6, `specs/503-top-level-tidy/rulings-2026-11-25.md`, "A bundle of small tasks pays the fixed cost once (2026-11-25)"): once the spec is FAITHFUL, a new feature's first task may
  be BUILT while its plan review runs, the builder adjusting the code to the verdict when it comes; the spec review still comes
  before implementation, and what the plan review gates is the TICK and the landing, and neither moves. Why: of 301 task-level plan reviews since 2026-11-19, 224 (74%) were CLEAR on the first
  round, and of the 69 blocked tasks read 5 (about 7%) reversed built work
  (`docs/records/measurements/2026-11-25/reversals/summary.txt`), so work begun early is rarely thrown away; the decision, its falsifier
  and its audit are `docs/process/process-decisions.md` ("Building begins before a new feature's plan review returns") and
  `docs/process/audits/building-before-review-clears.md`. While any review runs the session goes on with work that review does not judge. A plan block is still held from edits while its own review runs
  (`rust/guard/shared/check_rounds/src/checks/planhold.rs`): the code moves, the block under review does not. The spec review's rule ([part-1.md](part-1.md)) is unchanged and
  governs: its sentence ("reviewed against the GM's own words before implementation begins") still holds for the spec review. The
  rounds: up to five rounds on the initial acceptance,
  then the round arbiter rules (a sixth round waits for it; feature 379); an amendment after acceptance resets the counter. A plan's decisions are
  reviewed by the same agent before a task is ticked (`make tick`, `scripts/gates/plan-gate.sh`) - block by block since 375
  amendment 11: a changed block owes `make plan-delta F=<n>` (a review of that block alone, on a lean bundle), never the whole
  plan again, and `make plan-archive F=<n>` moves finished sections to `plan-done.md`, which no review reads. The tick
  also moves a task's file to the `closed/` folder beside it (498), and a task that is still a line, its lines with it, from `tasks.md` to
  `tasks-done.md` (feature 449 T142), so what is left holds the open tasks; every tool that counts ticked tasks reads both (`l7r_records::features::tasks`), and `make plan-archive` runs the same move by hand (`scripts/gates/l7r-gate.sh tick --archive <F>` the tasks' alone). A later
  round is handed the previous verdict and the diff by `rust/guard/session/src/guards/review_round_hooks.rs`.
- No known regressions ([part-2.md](part-2.md)). A regression is measured, never remembered: the baseline
  is taken in a detached worktree (`git worktree add --detach /tmp/base HEAD`, never a stash) and
  each failure is checked against your own tree, because a fresh worktree carries no gitignored artifacts.
  A pre-existing failure does not block a push, but one you find is fixed in the work at hand
  (GM 2026-10-01: "We should definitely fix the pre-existing failure"). Three exits: fix it,
  revert it with a written impossibility investigation, or the round arbiter's waiver (`make arbiter-ask`; the GM
  reviews it after landing); fixing is the expected one. A regressed state stays in your tree, unfiled and unpushed.
- Fix defects where you find them (a defect is a wrong outcome, never a difference), in the same work with the same verification.
  The only deferrable fix is a complete overhaul, and deferring one delivers the measurement, the
  mechanism and a sketch. Record a fix that FAILED at the point of change.
<!-- PROCESS: REVIEW_OWED_ON_OCCASION.change_detected -->
<!-- PROCESS: REVIEW_OWED_ON_OCCASION.occasion_declared -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.reading_names_sonnet -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.judging_inherits_session -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.undecided_refused -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.other_names_refused -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.line_on_measured_types -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.scripts_held_alike -->
<!-- PROCESS: AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file -->
<!-- PROCESS: AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused -->
<!-- PROCESS: GM_ESCALATIONS_FILTERED.review_filtered -->
<!-- PROCESS: REVIEW_ONE_UNIT_PER_DISPATCH.one_unit_each -->
- Review checks (`glyph-check`, `settlement-review`, `fix-check`, `building-review`, `size-audit`) run ON
  THEIR OCCASION (feature 294): an element new to a map, a glyph redrawn or re-placed, a map or sheet new to the
  pool, or an occasion the feature declares in its `tasks.md` `## Occasions` - never because a manifest moved
  (`l7r-gate reviews owed`; `docs/process/reviews.md` has the table). One unit per agent, on a green gate,
  two rounds at most; every pass is a row of the ledger's measured table with its cost (`make review-cost`). To improve one, add
  the general rule, prove it fires on the unfixed artifact, then fix the artifact. Findings for the
  GM go through `escalation-check` first. Every check runs on the TIER its file pins - a model and an
  effort, never inherited (`rust/gate/crates/checks/src/checks/documents/agent_models.rs` holds the table; judgment is on Opus, and a
  downgrade stands only after seeded-fault runs on known findings - THREE a leg, because one run of a
  judging agent is not a stable oracle; which checks were tried on which model, and how they did: `docs/process/feature-work.md`
  "Models tried"). An ad-hoc agent is dispatched with
  its model DECIDED: `model: sonnet` to read, fetch, translate or extract (`haiku` only for a plain description of a page -
  it misread a table's columns where sonnet did not); for anything that judges or builds, no `model` and a line of the
  prompt `SESSION_MODEL: <what it judges or builds, two words or more>`, so it runs on the session's model and follows the
  GM when they switch it (feature 451 T216, the GM 2026-11-24, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-24, an ad-hoc agent that judges or builds runs on the session's model"). The line passes only on a type measured to inherit -
  `general-purpose`, `Plan` or `claude`; an `Explore` runs its own definition's model, so it reads, on `sonnet`, or the work
  goes to `general-purpose` (feature 451 T217, measured 2026-11-24). `agent_model_hooks.rs` refuses a dispatch with neither -
  reading work must not land on the session's model by omission - and one that names any other model (`opus`, `fable`),
  which would not follow the switch; a Workflow script's ad-hoc `agent()` call is held to the same rule (`workflow_hooks.rs`). A DEFINED agent launches without this file, the nested `CLAUDE.md` files and the memory index
  (`omitClaudeMd: true`, feature 256, GM 2026-09-19, `specs/256-defined-subagents-without-claude-md/request.md`, "The GM's words (2026-09-19), on being shown R5") - a rule a check needs is written in its contract, and a new agent file carries the field;
  an ad-hoc agent keeps all three (the tier test enforces the field on every agent file; `spec-fidelity`'s exception ended
  2026-10-17 when three runs a leg found every recorded item without the files - feature 383 research R14). **What every dispatch of a check shares lives in its
  agent file** (feature 383 amendment 6, the GM 2026-10-17, `specs/383-tooling-caches-and-hourly-step-back/request.md`, "Amendment 6 (2026-10-17, same session)"): only a subagent's system prompt - its agent
  file - is reused across launches; text placed first in a launch prompt is not (feature 383 research R16, a proxy capture),
  so a bundle or a prompt carries only its unit; `agent_prefix_hooks.rs` refuses a large block a prompt repeats from an
  earlier dispatch of its type wherever it sits, and a 4th hand launch of a type within ten seconds (a wave goes through
  `check-wave`, amendment 7), `make agent-sync` writes a shared source
  into its agents' files, and `make subagent-cache` measures what each type writes fresh. The review agents are pre-authorized through
  `scripts/container/append-system-prompt.md`; if one is skipped, check `type claude` first.
- **A decision is recorded where it is made** (feature 451 T320; the GM 2026-11-26, `specs/503-top-level-tidy/rulings-2026-11-26/part-2.md`, "A decision is recorded where it is made (2026-11-26)" -
  that day three declined options had a saved measurement and no entry until he asked). Whichever way a decision went - adopted,
  declined, or left for more data - its entry goes in `docs/process/process-decisions.md` (the question, the GM's words if he decided it,
  the measurement with its date and command, the alternatives weighed, its falsifier) or `docs/process/audits/<slug>.md` (`kind: adopted`
  or `declined`). A measurement saved under `docs/records/measurements/` (a `<date>/<name>/` directory or a loose `<date>/<file>`) is
  named by that entry in the landing that saves it: the push's `audit-register` row refuses one no entry names
  (`rust/gate/crates/checks/src/checks/audit_register/measured.rs`, escape `AUDIT_ENTRY_OK="<reason>"`, recorded). A decision
  made in conversation with no measurement is written the same way in the turn it is made - no check reads that one. Every plan
  section asks it (`**Decided by a measurement?**`), and a `[perf]` task's checklist as its question 7
  (`docs/process/performance-checklist.md`).

### Added since 2026-10-17

(moved VERBATIM from the root CLAUDE.md on 2026-12-04 by feature 470 T101, which slimmed the root to what every session needs every time; lines this section already held in fuller form were not repeated)

<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.asked_is_approved -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.proposed_last -->
- **A feature is filed only with the GM's approval** (GM 2026-10-10), proposed in the turn's FINAL message; its `spec.md`
  carries `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"`. A feature the GM asked to be filed - including a
  money research request gm-assistant opens for him - is approved by asking; file it without an approval round. Where he
  asked in this session, its `**Approved**:` line quotes that message. Where gm-assistant filed the request, no message of his is in the
  session, so the line quotes his standing approval instead (GM 2026-10-18, `specs/395-shrine-building-costs/request.md`, "The GM's standing approval (2026-10-18, verbatim, dictated)"). `make open-features` lists what is open. Each spec carries an `**Affects**:` line; its stage is derived from it
  (`make open-features BY=affects`, `CHECK=1` at the push). An item owed at a tier goes into that tier's placeholder (380 village,
  381 town, 382 provincial city), never filed alone. A feature closes when every task is ticked, or when its status line opens
  `Done`, `Superseded by NNN` or `Withdrawn` with the evidence beside it.
<!-- PROCESS: CHECKS_DECIDE_THEN_FREEZE.decided_first -->
<!-- PROCESS: GM_REVIEW_AFTER_LANDING.for_gm_asked -->
<!-- PROCESS: GM_REVIEW_AFTER_LANDING.rulings_stay_logged -->
- Decide first, then check: a task's decisions carry a verdict before its checks run (`make decide`). The TRIPWIRES -
  a check's third round on one subject, a block an earlier version had and a later dropped coming back,
  a second red gate in a row, check dispatches past 1.0 a changed line - each owe the `round-arbiter`'s ruling
  (`make arbiter-bundle`) before the next check or gate. A ruling stays in the arbiter's log; the ONE door to the GM is a
  `for_gm` question, owed escalation-check until `make gm-escalated` keeps or cuts it (feature 432). `make gm-review` lists his
  kept questions first.
<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_required -->
<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first -->
- A builder's brief is SIZED - one task, at most three jobs - and opens with the block `make builder-brief T= F= KIND=` prints
  (`scripts/container/builder-brief.md`); a one-turn edit is the session's own.
- `specs/` - the features and the standalone tasks. There is deliberately no single active-plan pointer; current status
  is the highest-numbered spec, its `tasks.md` and `git log`. A path in a spec before 329 that starts with
  the old skill directory (`.claude/skills/` + the project's name) now drops that prefix (the specs are history and keep their words); the Markdown that
  feature 329 moved or retired is listed in `specs/329-unskill-the-repo/audit.md`.
