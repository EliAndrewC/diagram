# Feature work and the subagent-check TDD procedure - part 3 of 4

Part 3 of [feature-work.md](../feature-work.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The development workflow of the root CLAUDE.md, in full

(moved VERBATIM from the root CLAUDE.md on 2026-10-17, feature 383 amendment 6, plan D44: the root keeps one line per rule and an index)

How feature work goes, step by step. The
full doctrine with the GM's rulings and the incidents behind them: `docs/process/feature-work.md`.

- Feature work (a new generator, tier, tool or guard) takes the route of [part-1.md](part-1.md),
  "The route": the claim, the GM's words, the spec and its review, the plan sections, the tasks. A
  tweak (a wording fix, one bug, one regenerated map) is done directly. Ask before starting the route
  on an ambiguous case.
- A spec number comes from `make claim SLUG=<slug>` (one lock over every tree; `PEEK=1` looks
  without claiming). It prints the `SPECIFY_FEATURE` and `SPECIFY_FEATURE_DIRECTORY` exports; export
  BOTH. Commit the spec directory and land it (`make file-staged` under the staged tiers) as soon as
  `spec.md` exists. No feature branches: commit in your own tree (`/diagram/.worktrees/coordinator`);
  `staging`, `develop` and the task branches are the tools' (`docs/process/worktrees.md`).
- Open work lives in `specs/` only (feature 330: the old backlog directory became features). **A feature is filed only
  with the GM's approval** (feature 377, GM 2026-10-10, `specs/377-feature-filing-needs-approval/request.md`, "The GM's request (verbatim, 2026-10-10, session "Diagram research")"): propose it in the turn's FINAL message, never only mid-stream, and prefer extending and reopening the
  feature the work came from over a new one. A session may reopen a feature to do work itself and close it again
  without asking; a reopen that LANDS open needs the approval too (amendment 1: the count of features with open work
  never grows without the GM). Once the GM says yes, the `spec.md` carries
  `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"`; from 377 on, a commit staging a new feature without
  it, or with words the GM did not write in the session, is refused (`feature-approval-hooks.sh`). An overflow feature, a successor of one at its task cap, carries `**Approved**: overflow of <its number> (the GM, 2026-12-18)` instead (the GM, 2026-12-18; 489 T53). Ask `make
  open-features` what is open: filed, planned, in progress. Each spec names what it touches in an `**Affects**:` line (tags from
  `.tooling/affects.json`: the diagram kinds, tooling, research, ...), and its stage - `now`, `village`, `town`, `provincial city`,
  `capital` - is derived as the earliest among its tags (`BY=affects` groups by tag, `AFFECTS=<tag>` lists only that tag's; `CHECK=1`, run at the push, holds it). Everything owed when a tier is scripted is ONE feature, that tier's placeholder
  (`placeholders` in `.tooling/affects.json`: 380 village, 381 town, 382 provincial city; GM 2026-10-10): a new item owed at
  a tier is added to its placeholder, never filed on its own (`CHECK=1` refuses one). A feature closes when every task is ticked, or when its status line opens
  `Done`, `Superseded by NNN` or `Withdrawn` with the evidence beside it.
- Every task is `research: rendering` or `research: physical`; a physical task carries the boxes
  `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed` and
  `source-applicability confirmed`, ticked before the task is (`rust/gate/crates/checks/src/checks/documents/research_boxes.rs`, the port of `tests/test_task_research_boxes.py`, feature 449 T131).
- Every feature ends with `make feature-report F=NNN WRITE=1` - where its time and dispatches went, from the hooks' event
  log; its last `make tick`, a closing status line and `make gm-reviewed` refuse without it, and without any measurement
  another spec carried to it (`Carried: SC-nnn -> NNN <key>`). A feature lands with the GM's review open when it has a row
  for him (a kept question, `make accept`); `make gm-review` lists them, his decisions first (feature 432). (Feature 375.) A row the GM discussed in the session and
  agreed needs no more action IS his review: run `make gm-reviewed F=NNN WORDS="<his words, verbatim>"` in that turn (GM 2026-10-10).
- Decide first, then check (feature 375): a task's decisions carry a verdict before its checks run - the plan-stage review,
  or `make decide F= T=` on a plan section naming the task (`make task-start` names the task). A tripwire is not the session's
  to judge: its refusal names `make arbiter-bundle`, and an advisor asked about a loop is handed that MANIFEST too.
<!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.built_here_stands -->
- **A task built inside another task's section** (feature 451 T307 part 2; T393 in T391, T398 in T394, T366 in T359, T395 and half
  of T297 in T313, T410 in T308 had no way out: their stubs refused the tick, their carried code the withdrawal). The host's
  section says so on a line of its own, `Built here: T<n> - <what>`, which `make decide` holds to an OPEN box whose plan section
  is its unfilled stub (or none) and the host's plan review therefore rules on. The host's hand-in (`make builder-done`) then
  ticks T<n> in its one commit (494 T79) with ` built inside T<host>` appended to its box, removes its stub and writes a
  `TaskBuiltInside` event line; one left open under a ticked host is a line of `make owed`, and `make tick` ticks it. T<n> is
  judged by the host's plan gate and its current CLEAR verdict, not an Approach block of its own. Refused at the tick: its own
  section filled in, the host's section not CLEAR, the host neither in the hand-in nor ticked. `make task-withdraw` still refuses
  a task whose code is carried.
- **The two ways back out of a task** (feature 451 T359; 2026-11-26: `make land` refused T322, T323, T356 and T358 for their
  unfilled plan stubs, and a task started by mistake held every landing that carried its edits until its mark was moved by hand).
  `make task-withdraw F= T="<task(s)>" WHY="<two words or more>"` closes a FILED task found to be a duplicate or no defect, with no
  landing: its box is ticked with ` Withdrawn YYYY-MM-DD: <why>` appended to its line (a ticked box, so every reader of a closed
  task takes it and the next tick archives it), its unfilled plan stub leaves plan.md, and who and why go to the feature's event
  log as a `TaskWithdrawn` line; it commits nothing and prints the paths it changed. It refuses, every reason together, a task
  started in any tree, already ticked, with a plan section filled in or reviewed, with a commit of its own since `origin/main`, with
  an open research box under its line, or the feature's last open box - each of those is a landing or a tick, not a withdrawal.
  `make task-unstart F= T=<task>` undoes a `make task-start` in THIS tree: the mark is removed and an `unstart` row appended to
  `task-starts.jsonl`, which every reader of that file takes, with every earlier start of that task in that tree, as no start
  (the mark is one a task and the log agrees with it) - but for the static-runs guard's count, which reads every start as written:
  an unstart and a new start reset no count of `make static` runs; another tree's mark is refused with the command to run there, and a
  bundle is unstarted whole under its first task. `make task-withdraw` also refuses a task a builder holds a pool tree for
  (`make builder-tree-release` first, 451 T366), and a withdrawn box's removed stub owes no plan review: where a box is
  ticked `Withdrawn YYYY-MM-DD:` (`features::withdrawn_box`) and its removed block was a block of the unfilled template
  (`plan::template::stub_block`, the test the command removes a section by), the plan gate's scope passes over it, so it holds no
  later tick or push; a FILLED block removed beside a box written by hand in that form is answered for as any ticked task's is.
- **A bundle of small tasks pays the fixed cost once** (feature 451 T141; the GM 2026-11-22, `specs/451-time-retro-and-efficiency/request.md`, "The GM, 2026-11-22, on bundling small tasks (T141)"). Open tasks tiny enough to be worked at the same time go as one: `make task-start F= T=Ta,Tb,Tc` (commas or spaces) marks
  the bundle - every member's refusal asked first, nothing written while one stands; a phase task is never a member - under its
  first task, which the event log, the static-runs guard and the plan-round tripwire count it by, so its `make static` runs and its
  review rounds count once. Its ONE plan section is `### Ta, Tb, Tc (bundle)` (the alone-off table) and `### Ta, Tb, Tc Approach
  (checklist part A)` (the 12 items, each answered per task where they differ), with each member's own template headings, which
  `make task-add` wrote, deleted - `make decide` refuses a member whose section stands apart, or a `T=` that is not the heading's
  list. `make closing-checks T=Ta,Tb,Tc F=` judges the members' files together as one task's, another task's red still apart;
  `make decide F= T=Ta,Tb,Tc` prints one MODE 4 dispatch judging every task in it; its one verdict, recorded under the first task,
  is written under each member, so the tick, the push, `plan decided` and the builder-stop guard read it as each task's; `make land
  F= T=Ta,Tb,Tc` lands and ticks them all. Median fixed cost a bundle shares, over 451's 107 landed tasks (measured 2026-11-22,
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
- A spec is reviewed against the GM's own words by `spec-fidelity` before implementation
  (`scripts/gates/review-gate.sh` refuses the push otherwise). **Building may begin before the PLAN review returns** (the GM
  2026-11-25, pre-approving the talk's item 6, `docs/gm-rulings.md`, "A bundle of small tasks pays the fixed cost once (2026-11-25)"): once the spec is FAITHFUL, a new feature's first task may
  be BUILT while its plan review runs, the builder adjusting the code to the verdict when it comes; the spec review still comes
  before implementation, and what the plan review gates is the TICK and the landing, and neither moves. Why: of 301 task-level plan reviews since 2026-11-19, 224 (74%) were CLEAR on the first
  round, and of the 69 blocked tasks read 5 (about 7%) reversed built work
  (`docs/records/measurements/2026-11-25/reversals/summary.txt`), so work begun early is rarely thrown away; the decision, its falsifier
  and its audit are `docs/process/process-decisions.md` ("Building begins before a new feature's plan review returns") and
  `docs/process/audits/building-before-review-clears.md`. While any review runs the session goes on with work that review does not judge. A plan block is still held from edits while its own review runs
  (`rust/guard/shared/records/src/checks/planhold.rs`): the code moves, the block under review does not. The spec review's rule ([part-1.md](part-1.md)) is unchanged and
  governs: its sentence ("reviewed against the GM's own words before implementation begins") still holds for the spec review. The
  rounds: up to five rounds on the initial acceptance,
  then the round arbiter rules (a sixth round waits for it; feature 379); an amendment after acceptance resets the counter. A plan's decisions are
  reviewed by the same agent before a task is ticked (`make tick`, `scripts/gates/plan-gate.sh`) - block by block since 375
  amendment 11: a changed block owes `make plan-delta F=<n>` (a review of that block alone, on a lean bundle), never the whole
  plan again, and `make plan-archive F=<n>` moves finished sections to `plan-done.md`, which no review reads. The tick
  also moves each ticked task, its lines with it, from `tasks.md` to `tasks-done.md` (feature 449 T142), so `tasks.md` holds the open
  tasks; every tool that counts ticked tasks reads both (`l7r_records::features::tasks`), and `make plan-archive` runs the same move by hand (`scripts/gates/l7r-gate.sh tick --archive <F>` the tasks' alone). A later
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
- **A decision is recorded where it is made** (feature 451 T320; the GM 2026-11-26, `docs/gm-rulings.md`, "A decision is recorded where it is made (2026-11-26)" -
  that day three declined options had a saved measurement and no entry until he asked). Whichever way a decision went - adopted,
  declined, or left for more data - its entry goes in `docs/process/process-decisions.md` (the question, the GM's words if he decided it,
  the measurement with its date and command, the alternatives weighed, its falsifier) or `docs/process/audits/<slug>.md` (`kind: adopted`
  or `declined`). A measurement saved under `docs/records/measurements/` (a `<date>/<name>/` directory or a loose `<date>/<file>`) is
  named by that entry in the landing that saves it: the push's `audit-register` row refuses one no entry names
  (`rust/gate/crates/checks/src/checks/audit_register/measured.rs`, escape `AUDIT_ENTRY_OK="<reason>"`, recorded). A decision
  made in conversation with no measurement is written the same way in the turn it is made - no check reads that one. Every plan
  section asks it (`**Decided by a measurement?**`), and a `[perf]` task's checklist as its question 7
  (`docs/process/performance-checklist.md`).
