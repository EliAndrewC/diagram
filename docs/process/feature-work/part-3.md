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
<!-- PROCESS: NO_LOCAL_BRANCHES.hand_branch_refused -->
- A spec number comes from `make claim SLUG=<slug>` (one lock over every tree; `PEEK=1` looks
  without claiming). It prints the `SPECIFY_FEATURE` and `SPECIFY_FEATURE_DIRECTORY` exports; export
  BOTH. Commit the spec directory and land it (`make file-staged` under the staged tiers) as soon as
  `spec.md` exists. No feature branches: commit in your own tree (`/diagram/.worktrees/coordinator`);
  `staging`, `develop` and the task branches are the tools' (`docs/process/worktrees.md`).
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.overflow_line -->
<!-- PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.proposed_last -->
- Open work lives in `specs/` only, as features and standalone tasks ([part-1.md](part-1.md), "A standalone task or a feature"). **A feature is filed only
  with the GM's approval** (feature 377, GM 2026-10-10, `F377/request.md`, "The GM's request (verbatim, 2026-10-10, session "Diagram research")"): propose it in the turn's FINAL message, never only mid-stream, and prefer extending and reopening the
  feature the work came from over a new one. A session may reopen a feature to do work itself and close it again
  without asking; a reopen that LANDS open needs the approval too (amendment 1: the count of features with open work
  never grows without the GM). Once the GM says yes, the `spec.md` carries
  `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"`; from 377 on, a commit staging a new feature without
  it, or with words the GM did not write in the session, is refused (the hook `feature-approval-hooks`, `rust/guard/shared/hooks/src/guards/feature_approval_hooks.rs`). An overflow feature, a successor of one at its task cap, carries `**Approved**: overflow of <its number> (the GM, 2026-12-18)` instead (the GM, 2026-12-18; 489 T53). Ask `make
  open-features` what is open: filed, planned, in progress. Each spec names what it touches in an `**Affects**:` line (tags from
  `.tooling/affects.json`: the diagram kinds, tooling, research, ...), and its stage - `now`, `village`, `town`, `provincial city`,
  `capital` - is derived as the earliest among its tags (`BY=affects` groups by tag, `AFFECTS=<tag>` lists only that tag's; `CHECK=1`, run at the push, holds it). Everything owed when a tier is scripted is ONE feature, that tier's placeholder
  (`placeholders` in `.tooling/affects.json`: 380 village, 381 town, 382 provincial city; GM 2026-10-10): a new item owed at
  a tier is added to its placeholder, never filed on its own (`CHECK=1` refuses one). A feature closes when every task is ticked, or when its status line opens
  `Done`, `Superseded by NNN` or `Withdrawn` with the evidence beside it.
- Every task is `research: rendering` or `research: physical`; a physical task carries the boxes
  `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed` and
  `source-applicability confirmed`, ticked before the task is (`rust/gate/crates/checks/src/checks/documents/research_boxes.rs`, the port of `tests/test_task_research_boxes.py`, feature 449 T131).
<!-- PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks -->
<!-- PROCESS: FEATURE_CLOSES_WITH_REPORT.report_stands -->
<!-- PROCESS: FEATURE_CLOSES_WITH_REPORT.carried_key_held -->
<!-- PROCESS: GM_REVIEW_AFTER_LANDING.review_recorded -->
- Every feature ends with `make feature-report F=NNN WRITE=1` - where its time and dispatches went, from the hooks' event
  log; its last `make tick`, a closing status line and `make gm-reviewed` refuse without it, and without any measurement
  another spec carried to it (`Carried: SC-nnn -> NNN <key>`). A feature lands with the GM's review open when it has a row
  for him (`make accept`); `make gm-review` lists them, his questions first (feature 432), which stand on one list outside git and hold nothing. (Feature 375.) A row the GM discussed in the session and
  agreed needs no more action IS his review: run `make gm-reviewed F=NNN WORDS="<his words, verbatim>"` in that turn (GM 2026-10-10).
<!-- PROCESS: CHECKS_DECIDE_THEN_FREEZE.decided_first -->
- Decide first, then check (feature 375): a task's decisions carry a verdict before its checks run - the plan-stage review,
  or `make decide F= T=` on a plan section naming the task (`make task-start` names the task). A tripwire is not the session's
  to judge: its refusal names `make arbiter-bundle`, and an advisor asked about a loop is handed that MANIFEST too.
<!-- PROCESS: PLAN_LINTED_BEFORE_REVIEW.built_here_stands -->
<!-- PROCESS: TASK_APPROACH_ANSWERED.where_section_owed -->
- **A task built inside another task's section** (feature 451 T307 part 2; T393 in T391, T398 in T394, T366 in T359, T395 and half
  of T297 in T313, T410 in T308 had no way out: their stubs refused the tick, their carried code the withdrawal). The host's
  section says so on a line of its own, `Built here: T<n> - <what>`, which `make decide` holds to an OPEN box whose plan section
  is its unfilled stub (or none, or the text its filing wrote) and the host's plan review therefore rules on. The host's hand-in (`make builder-done`) then
  ticks T<n> in its one commit (494 T79) with ` built inside T<host>` appended to its box, removes its stub and writes a
  `TaskBuiltInside` event line; one left open under a ticked host is a line of `make owed`, and `make tick` ticks it. T<n> is
  judged by the host's plan gate, its current CLEAR verdict and its Approach, which answers part A for T<n> too and names it in the
  items its own constraints touch. Refused at the tick: its own section filled in, the host's section not CLEAR where it owes
  a plan review (a filing checklist, a small change and wording alone owe none, S152), the host's Approach not naming T<n> or leaving an item unanswered (`make decide` asks this too), the host neither in the hand-in nor ticked. `make task-withdraw` still refuses
  a task whose code is carried; `make builder-done ALREADY_BUILT=` closes one whose commit is on `staging`, its box naming the commit (ticked with its section kept where that is filled in),
  unless the newest such commit leaves the task open (`Leaves open:`) (519 T37); a task moved from another
  feature is asked under each id it had before too, by `specs/task-map.tsv` (493 T52).
<!-- PROCESS: STATIC_RUNS_PER_TASK.count_from_landing -->
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.cost_is_no_reason_to_leave -->
- **The two ways back out of a task** (feature 451 T359; 2026-11-26: `make land` refused T322, T323, T356 and T358 for their
  unfilled plan stubs, and a task started by mistake held every landing that carried its edits until its mark was moved by hand).
  `make task-withdraw F= T="<task(s)>" WHY="<two words or more>"` closes a FILED task found to be a duplicate or no defect, with no
  landing: its box is ticked with ` Withdrawn YYYY-MM-DD: <why>` appended to its line (a ticked box, so every reader of a closed
  task takes it and the next tick archives it), its unfilled plan stub leaves plan.md, and who and why go to the feature's event
  log as a `TaskWithdrawn` line; it commits nothing and prints the paths it changed. A real defect not worked now because its fix costs a
  builder's time is neither: it is withdrawn only once it is kept whole on record, to be fixed later. It refuses, every reason together, a task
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
