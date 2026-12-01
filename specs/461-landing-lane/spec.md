# Feature 461: the landing lane - a thin coordinator, builders that hand in ready work, and a merge queue of its own

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-11-27

**Status**: Done 2026-12-01 - every task ticked on origin/main, report.md written; its follow-ups moved to 465 (the GM 2026-12-01)

**Affects**: tooling

**Approved**: the GM, 2026-11-27, "Okay, yeah, go ahead and write the spec for the feature now, but don't actually get started on it just yet."

A feature he asked to be filed: "you should treat features that I have asked to be filed as automatic approval, and therefore you
should not ask in the future" (GM 2026-10-18).

**Input**: `request.md` (the GM's words, and the session's sketch he called "very sensible", recorded there as the session's);
`specs/449-rust-codebase/port-talk-orchestrator-research.md` (2026-11-26, the sources and four options) and
`port-talk-orchestrator-update.md` (2026-11-27, the night measured and current practice); 451 T510 (the task time breakdown's two
sides) and T512 (a task's size, counts, turns, tokens and own path); the 451 parts this feature takes over (below); trial 458.

## Why

Over the night of 2026-11-27 the builders were not the bottleneck: their pool trees were busy 93%, 98% and 83% of 02:00Z to 14:29Z (one-shot, measured 2026-11-27)
(t269, t270, t271; the session's run of `tree-idle.py` with its window start edited to 02:00Z, 2026-11-27 about 14:40Z, reported in
`port-talk-orchestrator-update.md`; the script as committed reads only its own 17:00Z window). Integration was. The coordinating session carried every builder's
commit into its own clone, ran each batch's gate there, and repaired every red gate and refusal in its own turns, one at a time.
Each figure below is from `port-talk-orchestrator-update.md` (one read-only agent over the event log, the pool log, the landing
logs and the transcripts, 02:00Z to 15:00Z) unless it names `make task-time`:

- 50 landing attempts, 18 landed; 19 refused before a gate ran (plan review owed 6, audit entry 5, tripwire 4, ledger row 3,
  unclear 2); 10 gates red (coverage 6, hook suites 4, a failing unit test 3, the regex-scan check 2, some red for more than one);
  3 passed the gate and were refused at the tick. The causes are partly inferred: several attempts overwrote one log. The 63-task
  batch took 14 attempts over about 5 hours.
- A landing ran in the clone 44% of the window; 74% of those minutes were attempts that did not land.
- 15 of 93 carries (16%) conflicted and were resolved by hand, 8 of them in `plan.md`.
- `make task-time SINCE=2026-11-27T02:00:00Z UNTIL=2026-11-27T14:29:00Z` (130 tasks landed, its header; 451 T510's split): the
  landings' side 569.1 blocking minutes. The tasks' side read 137.1, of which 26.3 a task's work waited on a landing (the
  cross-blocking row), at 451 T510's builder's run (2026-11-27, about 15:00Z), and 143.2 and 32.3 at spec-fidelity's re-run (the same
  day, about 16:30Z): the row is an upper bound that counts a tree free from its release to its next handout, so handouts after the
  window move it. This spec's baseline is the later run, 32.3 minutes over 130 tasks.
- Tokens: the coordinator 0.58M output and 616M cache-read over 1,007 calls, its context 540k to 966k tokens a call and growing
  about 100k an hour; the builders 4.88M output and 1,026M cache-read over 105 transcripts; review and check agents 1.1M output.

The clone was both the session's workspace and the tree the gate checked, so everything that touched it - a filing, a carry, a
note - queued behind a gate. The GM: "I worry that they are symptomatic of something that is a big deal in other interactions."

## What current practice says (the two notes)

Systems that run parallel coding agents converge on four roles: a THIN COORDINATOR that plans, dispatches and talks to the human;
SHORT-LIVED WORKERS each in a worktree; a MERGE QUEUE that is mostly a script - batch, gate, bisect a red batch to find the failing
change, eject it, land the rest (bors, GitHub's merge queue, Chromium's commit queue, Mergify, Gas Town's Refinery) - where the failing change goes
back to its author for repair; and a WATCHER of workers' health. Cursor built an integrator agent and dropped it ("Workers were
already capable of handling conflicts themselves"). A long-lived context is the token cost to avoid; where judgment is needed at
integration, a fresh agent per batch, not a standing one.

What this project keeps (the GM: not "overhaul our project to use some other framework"): spec-kit, the guards,
`make builder-brief` and the report format, `make land`'s checks, the pool, the queue, the event log. What changes is who runs
integration and where.

## User stories

The thresholds below are GUESS knobs, goals rather than targets to defend (root CLAUDE.md, "Research").

### US1 - the coordinator never integrates (P1)

The coordinating session dispatches builders, reads their short reports, files tasks and talks to the GM. It never carries,
repairs a red gate or answers a landing's refusal in its own turns or its own tree, and nothing it writes waits on a gate.

**Acceptance**: over a like window (eight hours or more of builder work), the cross-blocking row - minutes a task's work waited
on a landing - is no higher than the night's (32.3 minutes over 130 tasks, the baseline run above); a filing or a note in the
session's tree during a gate is never held.

### US2 - builders hand in work that is ready to land (P1)

Before a builder's hand-in (`make builder-done`), its tree is rebased onto the current hand-in base (`HAND_IN_BASE`: `staging` under US7, or `origin/main`) with its conflicts resolved by the builder,
and the landing's cheap first pass (audit entries, ledger rows, plan review owed - only at `review-tier` = `builder`, FR-012 as amended 2026-11-28 (late evening) - file size, pointers) runs green there. A refusal
a builder can answer is answered by the builder that has the context. Coverage stays in the landing's gate only
(`docs/process-decisions.md`, "REVERSED the same night - coverage stays in the second tier only", the GM 2026-11-26).

**Acceptance**: a hand-in the landing's first pass would refuse is refused at hand-in, with the command that fixes it; over the
window, landings refused before a gate are well under the night's 19 of 50 (a GUESS: under a quarter of that rate).

### US3 - a landing lane of its own (P1)

Landing runs in a worktree of its own, driven by tooling rather than the coordinator's turns: it takes the handed-in commits in
order, carries them, runs the batch gate, and pushes. It wakes the coordinator only for what needs judgment.

**Acceptance**: a landing's gate never runs in the session's clone; the lane runs a batch with no coordinator turn between the
hand-ins and the push but the one wake for a red batch's fix-up (US4) and the one for a batch silent past the bound; a batch that writes nothing past the bound while its runner
lives wakes the coordinator once, and never silently holds the lane (the red case: batch 461-4's gate, 2026-11-28).

### US4 - a red batch lands its good changes (P2)

When a batch's gate is red, the lane reads the gate's own report (the failing crate, suite or check, and the batch change that
touched it). Every red it places that one pass can fix - lines no test reaches, a lint, a format - goes, ALL TOGETHER, to ONE
fresh fix-up builder working on top of the whole batch, and the batch is gated once more with that fix and lands whole: "6 tasks
landed, so let's fix all the coverage issues all at once" (the GM, 2026-11-28). Only what one such pass cannot fix leaves the
batch: a carry conflict, a red the fix-up's own gate shows again, a placed red of another kind (a failing test, a first-pass
refusal: the change it is placed on leaves), and a red the report places on no change (that one by bisection, ejecting the change
it finds). An ejected change returns to the queue as a repair entry for a FRESH builder given the gate's
output; no builder is kept past its report (451 T308, the GM).

**Acceptance**: a batch whose gate is red only with placed reds of those kinds lands whole after one fix-up builder and one more
gate run, however many of its changes the reds touch (the red case: batch 461-6, 2026-11-28, whose one coverage gap ejected its
change for 461 T82 and T94 to a repair of its own, r12, observed 2026-11-28, method: batch 461-6's `run`, `attribute` and `eject`
lines in `l7r-lane/lane.jsonl`); where the report places a red of another kind, the batch's other changes land on the next gate
run; batches take every waiting hand-in at no maximum size, cut only at a held hand-in, never at another feature's; where the report places a red on no change, the other changes land in at most ceil(log2 n) + 1
further runs for a batch of n changes with one bad change (more bad changes, one bisection each); no batch is repaired whole by the
coordinator.

### US5 - judgment at integration goes to a fresh agent (P3)

A conflict the carry's merge rules cannot resolve, or a red the lane cannot attribute or bisect, goes to a fresh agent dispatched
for that batch with the conflict or the gate's output - never a standing integrator, never the coordinator's context.

### US6 - the GM's priorities decide who gets a builder, enforced by the tools (P1)

The GM states how builders are shared, and the tools hand them out that way, so the coordinator need not remember it (the GM,
2026-11-28, in `request.md`: "our scheduler probably needs some tool-based enforcement of these kinds of prioritizations so that
you don't need to remember to do the correct thing in the future"). His three examples are the forms it must express:

- a feature that gets every builder it can use, others getting only what is left over;
- a feature that always gets one builder so it moves forward, other features getting the rest when they need them, and it filling
  the free builders only where nothing else contends;
- performance fixes and process bugfixes first, whatever feature they are attached to - a rule across every feature's queued
  tasks, not within one feature's.

**Acceptance**: with a policy stating those forms, every place that hands out or names a builder's next work names the work the
policy ranks first: `make builder-next`, `make builder-done`'s next dispatch, `make queue`'s pick, `make builder-brief`, the
pool-idle Stop guard, the set-down Stop hook's "start the next" (`set_down_hooks.rs`, `next_performance_in`) and `make task-start`
(single and bundle) - the list from `grep -rln 'builder_queue::\|queue::offer\|repairs::offer\|next_performance' --include=*.rs
rust`, tests aside (17 files, 2026-11-28), each file that hands out or names work named in the plan. A brief or a Stop that
departs from it is refused with the policy's own pick. The case this story was filed on - 462 disk tasks handed builders while
461's phase 3 tasks stood ready, 2026-11-28 - is the red-first case.

### US7 - three branches: staging, develop, main - correctness checked fast, standards checked before main (P1)

A builder merges its finished work into `staging` after its own checks. A CORRECTNESS tier, quick and on a rapid tempo, checks
what has reached `staging` - the whole test suite, not the standards - and moves it to `develop`. Builders branch from `develop`,
so a follow-up task builds on finished work as soon as it is shown correct, whatever standards it still owes. The lengthier
landing - the full set of checks, the project's standards (coverage and the rest) among them - moves `develop` to `main`. An
uncovered line is "an issue with our project standards not being fully met", not a reason another task cannot build on the work
(the GM, 2026-11-28, both evening messages in `request.md`).

It is built now, measured, and adjustable: the base builders branch from, what each tier checks and how often each runs are
recorded knobs, "so that the eventual process reviewer, once it exists, will be able to consider it and make adjustments to it
when needed" (the GM, the same message). Each of the two bases - what a builder's tree starts from, and what a hand-in is applied onto -
keeps its earlier setting, `origin/main`, as one value of its knob, so the two
can be run and their counts compared; the counts go to the GM and the process reviewer, and the setting changes only by the
knob's record.

**Acceptance**: a task whose work another's unlanded work is needed for is briefed and built once that work is on `develop`,
without waiting for `main` (the red case: 461 T124, briefable only after T122 landed, 2026-11-28); a change with only a standards
gap (lines no test reaches, a lint, a format) reaches `develop` and holds no other task; a change that fails the correctness tier
does not reach `develop`; `main` still moves only on a green run of the full set of checks over exactly what lands; each of the
knobs is one recorded setting with its reason, changed in one place; the time from a hand-in to `develop` and from `develop` to
`main`, the tasks that waited on a landing, the conflicts met at hand-in against those returned later, and what broke for building
on work a later tier refused are each counted, under the staged setting (builders from `develop`, hand-ins onto `staging`) and under the `origin/main`
setting (both bases `origin/main`).

**Amended 2026-11-28 (late evening): the task review leaves the builder.** The GM: "just as we have taken away lengthy checks
like our landing gates and linting from the builders that the task review maybe gets taken away from the builders as well. and
that also gets batched as part of having something go from the develop branch into main"; and, on the classified findings, "I
agree that develop to main is the correct place to put this because, as you say, the number of defects which ended up landing on
develop was relatively low, and the cost of preventing them would be disproportionately high" (both `request.md`). So the task
review - the plan review of a task's decisions - runs at the `develop` to `main` tier, batched over the changes that tier lands,
beside lint, coverage and the other standards checks (FR-012 as amended). Which tier it runs at is a recorded setting: "that does
actually seem like a setting that should be tunable and something that the process reviewer should be able to look at" (the
same evening). The builders "will be small and simple and do only a minimum of checks" (his restatement of the proposal): a
builder edits, runs the first-tier checks of the crates it touched, and commits. It is the normal process, not a route beside
it: "I'm not even sure that the size rule to keep things honest is actually the way to go, nor am I sure that this is a matter
of small changes versus big changes ... I suspect that what we actually want is for our normal process to be more efficient".
No size rule and no separate small-change route is built - the session's reading of that doubt, the simpler route, not his
ruling. Warm against cold builders is not decided here: "that feels like something that we can measure", "the kind of thing
that a process reviewer should be able to affect with a tunable knob", filed as 462 T588, not built by this amendment. A finding at that tier is counted by its kind, never as one number: "number of code
changes is the wrong metric unless we are classifying those code changes ... we will want our process reviewer to have metrics
available which perform those kinds of classifications".

**Acceptance (amended 2026-11-28, late evening)**: at the `develop-to-main` setting a builder hands in a commit carrying its
`Decisions:` list and no plan section, and waits on no review; the review runs once over each `develop` to `main` batch; each
finding is recorded with its class, whether a dependent had to change and whether the wrong case had occurred (FR-012); the
setting moves only by its record, and the findings by class are counted under each setting it has held.

## Requirements

- **FR-001** The coordinator's tree is never the tree a gate checks; the gate-write guard holds only writes to the tree being gated
  (451 T307 part 1, taken over).
- **FR-002** `make builder-done` rebases the builder's tree onto the current hand-in base (`HAND_IN_BASE`: `staging` under US7, or
  `origin/main`) and runs the landing's cheap first pass before it
  commits; a refusal names the fixing command. It runs no coverage. Amended 2026-11-28 (late evening): the first pass asks the
  plan review only at `review-tier` = `builder`; at any other setting it asks none, the rest of the pass kept (FR-012 as amended).
- **FR-003** The landing lane runs in its own worktree, takes hand-ins from the done refs in order, and runs the existing
  `make land` checks there; the push's lock and route are unchanged.
- **FR-004** A red batch: attribute; the placed reds one pass can fix (coverage, lint, format) to one fix-up builder on top of the
  batch, then one more gate; any other placed red ejects the change it is placed on, by bisection over those changes where it is
  placed on several; bisect a red placed on no change; eject only a conflict, a red the fix-up's gate repeats, a placed red of
  another kind, or the change bisection finds; land the rest; file each ejection's repair as a queue entry (US4; the GM
  2026-11-28, "fix all the coverage issues all at once"). A batch takes every hand-in waiting when it forms, in order whatever their feature, at no maximum size, and
  nothing that arrives while it is open (the GM, 2026-11-28: "... not [pulling] in more things mid-landing"); it is cut only at a
  hand-in held behind an open batch, never at another feature's (the lane's 16 batches averaged 2.4 changes against a cap of 6,
  measured 2026-11-28, method: the `batch` lines of `l7r-lane/lane.jsonl`); when the lane starts one is a knob, seeded from trial
  458's finding (451 T415).
- **FR-005** The lane wakes the coordinator once per landed batch with a short status, and otherwise only for US5's cases and once
  for a red batch's fix-up (US4) - and
  once for a batch that has written nothing past a bound while its runner lives, so a gate that hangs is never silent (the GM,
  2026-11-28, after a hung test held batch 461-4's gate 4 h 51 min (290.5 minutes, measured 2026-11-28, method: batch 461-4's `run` line in `l7r-lane/lane.jsonl`, 06:42:52Z to 11:33:17Z) with nothing woken: "things look like they've been idle since
  3am", "sounds like our tooling needs a fix for that!"; 461 T107).
- **FR-006** TOKENS, weighed with the same standing as throughput (the GM's fifth process-reviewer message): the total tokens per
  landed task - builders, repair builders, fresh integration agents, review agents and the coordinator together, by kind (output,
  fresh input, cache read; 451 T512) - is measured over a like window before and after, and must not rise. A cost moved from the
  coordinator to builders counts where it lands.
- **FR-007** Every per-task figure is read beside the task's size (451 T512's lines, test and non-test), never alone: a figure
  that improves because tasks were cut smaller is not an improvement (the GM's fourth process-reviewer message: no single metric is
  the target).
- **FR-008** Nothing of the existing checks is dropped: a change lands only through the same gate and push checks as today.
- **FR-009** Before building any part of the lane, the plan records whether it can be taken from something that exists - a
  published merge-queue script or bors-style bisect, Gas Town's Refinery, Claude Code's own background agents, worktrees and
  Workflow tool (research C2) - and takes it where it fits (the GM: "I don't want to completely reinvent the wheel ... I would even
  download somebody's skill or whatever if that helped").
- **FR-010** CONCURRENCY, in this feature, is one figure: trees held, time-weighted from the pool's log (the night of
  2026-11-27: four pool trees, 3.19 held time-weighted over 04:30Z to 14:29Z and 3.34 over 02:00Z to 14:29Z - observed
  2026-11-27, method: 461 T02's replay of the pool's log; the Why's 93%, 98% and 83% are three trees' busy shares, a different
  figure). The machine's LOAD is a second figure, not part of concurrency. A LIKE WINDOW is one of eight hours or more of builder
  work (US1) whose concurrency is close to that of the window it is compared with; load is not part of that test and no band is
  set on it. Each window's trees held and load are stated beside the window, and every before-and-after figure is stated with
  both windows' trees held and both windows' load beside it, so a window of one builder is never compared bare with one of
  four (the GM's seventh process-reviewer message, 2026-11-27, in `specs/449-rust-codebase/port-talk-gm-goal.md`: not to
  compare "without noting how much was happening at the time").
  AN EXCEPTION for `spec-fidelity` to rule on: whether concurrency tested for likeness, with load only stated beside each window
  and each figure, is the noting "how much was happening at the time" his words ask for, or whether they need load close as well.
  *Amended 2026-11-30 (461 T243, plan D12):* until then concurrency was trees held and the machine's load, both tested for
  likeness, and both windows' concurrency was stated beside a figure only where it differed. Under the three tiers no window can
  pass a load band set before them: the host runs at its build-slot ceiling (slot waits 672 minutes in the 14.8 h after the
  switch against 16.5 in the night's 10 h; load at 3 trees with no gate running 28.2 against the night's 10.2; measured
  2026-11-30, 461 T242), so load measures the slots, not the work offered. Taking load out of the test, narrowing concurrency
  to trees held so the term has one sense, and stating both windows' figures beside every figure whether or not they differ,
  are the session's choices, the easier route where the record is silent, not the GM's.
- **FR-011** The builders' scheduling policy (US6) is one record the GM's words set, read in one place by every handout path US6
  lists; it expresses at least the three forms of US6 - a feature given every builder it can use, a feature held to a floor of
  builders and filling only uncontended ones, and classes of task ranked first across every feature's queued tasks.
  - **The classes.** PERFORMANCE keeps the membership 451 FR-013 settled (`PERF=1` at filing, a `[perf]` line, a measurement
    counted as performance work). A PROCESS BUGFIX is a fix of a wrong outcome in the process tooling - a defect, as constitution
    XIV defines one - never new process work: a task building a mechanism is not in the class, so a feature of process work (461
    itself) gets no class rank by its subject. Its line carries `[bugfix]` beside `[perf]`, given at filing (`make task-add
    BUGFIX=1`) or added to its line; a task is in the class only by that tag.
  - **The rules it replaces**, each made a form of the one policy and none left as a second rule beside it: performance first
    (451 FR-013, `shared::builder_queue` `next` and `perf_of`, and `set_down_hooks`' `next_performance`); the performance tasks no
    queue line names, named first (451 T313); the caller's own queue preferred (`make builder-next` and `make builder-done`'s
    `dispatch_with`, `queue::offer` with the caller's feature key); the queues read in name order where no caller names one (the
    pool-idle Stop guard's `offer` over the sorted `queues()`); a queue's own order (462 T549's `#! order=queue`, as built), which
    ranks BELOW the classes inside its own feature too - T549's putting 462's queue order ahead of 462's own performance work was a
    session's reading of the GM's 2026-11-27 words ("a higher priority than most of the rest of that new feature"), which name no
    performance work, against his standing performance-first rule (2026-11-20, 451 FR-013), "time continues to be more important
    than disk space" (2026-11-27) and "priority over everything else regardless of what feature" (2026-11-28); and
    repairs first (`LANE_REPAIR_FIRST`, 461 T16), which no words of the GM's set - a repair ranks by its own task's class and
    feature, below the classes.
  - **A departure** is refused with the policy's pick. Its escape names its ground: the pick cannot be worked yet for a reason the
    tool cannot see (it waits on another task's landing, a tree its files hold, the GM's word), stated with the reason. A change
    the GM directs changes the record, never an escape.

- **FR-012** Three branches and three tiers (US7): `staging` takes a hand-in after the builder's own checks; the correctness
  tier - the whole test suite and nothing of the standards (its starting setting, the session's choice under the GM's
  "correctness check tier"; a knob) - moves a frozen snapshot of `staging` to `develop` whenever `staging` has moved and the tier
  is free; builders branch from `develop`; the full set of checks moves `develop` to `main`, a red at either tier handled by
  FR-004's rules - attribution; the placed coverage, lint and format reds to one fix-up builder; any other placed red's change
  ejected, never rewriting a branch, and returned as a repair; bisection of a red placed on no change. At `staging` to `develop`
  the failing change never reaches `develop`; at `develop` to `main` the tier pulls nothing more in until it is green (the GM,
  2026-11-28: "more about not [pulling] in more things mid-landing"). Under the staged setting, FR-003's lane is the `develop` to
  `main` tier; the correctness tier runs in a worktree of its own, never the coordinator's (FR-001); the route to `main` and its
  push lock are unchanged. The correctness tier wakes the coordinator only as FR-005 wakes it for a red or a stall; a green move
  to `develop` is no wake. FR-005's once-per-landed-batch wake is the `develop` to `main` tier's. Two bases, each a recorded knob with
  `origin/main` kept as a value: what a builder's tree starts from (`develop` under US7) and what a hand-in is applied onto
  (`HAND_IN_BASE`: `staging` under US7); each tier's checks and each tier's tempo are recorded knobs too. Times expected, to be corrected by
  the first day's runs: `staging` to `develop` about 2 to 4 minutes (observed 2026-11-28, method: the `make=land` Phase lines of
  the lane's tree since 15:00Z, nine gates, each step's wall time inside its gate's span - tests 0 to 4.7 minutes, hook suites 0
  to 3; a GUESS from that sample) as a rule and up to about 8 minutes (observed 2026-11-28, method: the same nine gates, the tests'
  and hook suites' largest together), `develop` to `main` about 3 to 15 minutes (observed 2026-11-28, method: the same nine gates
  - coverage 1 to 6 minutes, lint and format 1 to 9; a GUESS from that sample).
  Amended 2026-11-28 (late evening), the task review (US7 as amended):
  - The builder's tier: a builder edits, runs the first-tier checks of the crates it touched (`make builder-checks`), and commits,
    the commit's message carrying a short `Decisions:` list - each choice the task line and the plan did not dictate, with its
    why. At any `review-tier` but `builder` it writes no plan section, runs no `make decide` and waits on no plan review. The
    `Decisions:` list in the commit, in place of a plan section, is the session's choice of how a builder's decisions reach the
    later review, not his words.
  - The task review runs at the tier `review-tier` names; at `develop-to-main`, his decision ("I agree that develop to main is
    the correct place to put this"), one review over the `Decisions:` lists and the code of the changes the tier lands, batched
    with lint, coverage and the other standards checks. `review-tier` is a recorded setting of the tiers record (T130's
    `make tiers`), values `builder` (the review in the builder, as before), `staged-to-develop` and `develop-to-main`, starting at
    `develop-to-main`, for the process reviewer to move and measure ("a setting that should be tunable"). Keeping `builder` as a
    value, as the two bases keep `origin/main`, is the session's choice.
  - A finding at that tier is recorded with its class - edge case inside the task, the mechanism redone, an interface others use
    changed, scope only, prose only - with whether any dependent had to change and whether the wrong case had occurred before the
    fix; never as a bare count ("number of code changes is the wrong metric unless we are classifying those code changes"). His
    words give the edge case against the redone mechanism and the dependent question ("it depends on whether the change that was
    demanded was addressing an edge case versus fundamentally redoing something about the implementation"); the five class names
    and the occurred test are the measurement's rubric below, the session's. A finding is a RED of the `develop` to `main` tier:
    the review is "batched as part of having something go from the develop branch into main", beside the "landing gates and
    linting", to "defer the review until the actual landing" (his words); `main` moves only on a green batch, the review
    included; a finding is fixed by FR-004's one fix-up builder on top of the batch, as coverage and lint reds are (builders
    branch from `develop`, so it costs no builder's time). Handling a finding by its class is the process reviewer's to propose
    from the counts.
  - Under `hand-in-base` = `origin` there is no `staging` and no `develop` to `main` tier: the lane's one landing (FR-003) is the
    only tier, and either value but `builder` runs the review at that landing (the session's choice).
  - No size rule and no separate small-change route (his doubt, quoted in US7; the simpler route, not his ruling). Warm against
    cold builders: not decided here; "the kind of thing that a process reviewer should be able to affect with a tunable knob"
    (his words), filed as 462 T588.
  - The measured basis, both in `dev/measurements/2026-11-28/review-blocks-classified/`: (a) the small-route trial, four fixes
    built back to back by one builder, 3.6, 2.5, 1.1 and 0.7 minutes start to commit (measured 2026-11-28, method: the builder's
    own timestamps, `small-route-trial.log`); start to commit only - no hand-in, tier or review timed - and one of the four (T106)
    prose with no checks run. (b) The blocked plan reviews of 461 and 462 over 2026-11-27 and 28, 26 task episodes (two
    plan-level reviews counted apart): 12 edge, 3 interface, 2 internal redo, 5 scope only, 4 prose only; a dependent would have
    changed in 3, a few lines each; of the 17 that changed code, the wrong case occurred in 3, was plausible in a day in 8,
    dormant in 6 (observed 2026-11-28, method: classified by an agent reading each reviewer's text and the builder's edits, checked against
    the landed commits, the dependent test a counterfactual; `results.md`). Two tooling features over two days: the sample holds
    no engine or map work.
  - Built by T171 (the knob and the hand-in), T172 (the batched review and the finding record), T173 (`make decide` and the
    plan gate reading the setting).
  Feature 463 keeps the names for an outside reader, the documents and the GM's choice between his two layouts.

## Taken over from feature 451

Chosen by reading every open 451 task held for the GM (T302, T307, T308, T321, T354, T401, T405, T415) against FR-001 to FR-005;
moved when this feature's tasks are written, each closed in 451 with a pointer here:

- **T302 parts 1 and 4** (only a session's own clone uses land-alone; a landing refuses an unclean clone and land-alone retires)
  - US3, FR-003. Its parts 2 (pool trees for page sessions) and 3 (a guard confining each builder to its tree) stay in 451.
- **T307 parts 1, 2 and 3** (the gate-write guard's reach; the push refusing after the gate, every push check also in the first
  pass; one gate run for several ready tasks) - FR-001, FR-003, FR-008, US3.
- **T308** (two tiers of checking: the fast one in the builder's tree, the full gate once where work reaches main) - its two-tier
  split and its measurements, US2 and US3. Two of its clauses are replaced, not taken: a gate failure repaired "by whoever is
  cheapest", the coordinating session among them (replaced by US1, US4 and FR-004: a fresh builder, never the coordinator), and the
  changed crate's coverage in the builder's tree (replaced by US2 and FR-002: coverage in the landing's gate only).
- **T405** (the gate's tree check voids a gate for a write it never read) - FR-001.
- **T415** (the second tier's gate proposed at the threshold) - FR-004, with trial 458's finding.

T321 (a reproduction helper), T354 (brief sizing) and T401 (the tree-idle re-measure) are not the lane's and stay in 451.

## Decisions the plan makes (the record is silent; each a knob or the easier route, said which)

- The lane's tree: b1 (idle since 10:20Z on 2026-11-27 at `L7R_BUILDERS` = 3) or a tree of its own.
- The rebase and the first pass at hand-in are the session's additions to current practice's shape, approved with the sketch
  (`request.md`, "very sensible"); the plan measures each against FR-006 and FR-007 and does not reopen them.

## Out of scope

- Several sessions sharing builders (feature 459).
- The process reviewer (its own feature, after this one; T512's figures are its first data).
- Adopting Gas Town or another framework whole (FR-009 takes parts where they fit).

## Success criteria

The acceptance of each user story, gathered by requirement (the measures themselves unchanged from the stories above):

- **SC-001** (FR-001, FR-003, FR-005): a landing's gate never runs in the session's clone; the `develop` to `main` tier runs a batch with no coordinator
  turn between the hand-ins and the push but the one wake for a red batch's fix-up (US4) and the one for a batch silent past the
  bound, and wakes the coordinator once per
  landed batch; a batch that writes nothing past the bound while its runner lives wakes the coordinator once, and never silently
  holds the lane (the red case: batch 461-4's gate, 2026-11-28); a filing or a note in the session's tree during a gate is never
  held (US1, US3).
- **SC-002** (FR-002): a hand-in the landing's first pass would refuse is refused at hand-in with its fixing command (that pass as FR-002, amended 2026-11-28, sets it), and runs no
  coverage; landings refused before a gate are well under the night's 19 of 50 (US2).
- **SC-003** (FR-004): a batch red only with placed coverage, lint or format reds lands whole after one fix-up builder and one more
  gate run; any other red batch lands its other changes as US4 bounds it, the failing change returned as a repair for a fresh
  builder; batches take every waiting hand-in at no maximum size, cut only at a held hand-in, never at another feature's; no batch is repaired whole by the
  coordinator (US4).
- **SC-004** (FR-005, FR-008): every integration wake's work goes to a fresh agent, never the coordinator's context, and a change
  lands only through the same gate and push checks as today (US5).
- **SC-005** (FR-006, FR-007, FR-010): over a like window after the feature lands, against the night of 2026-11-27: landed tasks
  per hour of builder work at least the night's, read beside task size; the cross-blocking row no higher; total tokens per landed
  task no higher; every figure stated with both windows' trees held and load beside it (FR-010).
- **SC-006** (FR-009): the plan's reuse decision is recorded for each part of the lane (research.md R1) before that part is built.
- **SC-007** (FR-011): replaying the pool's log of 2026-11-28 under a policy giving 461 every builder it can use, every handout
  path names a ready 461 task wherever one stood ready, and a performance or process-bugfix task of any feature ahead of both;
  over the first like window after US6 lands, no free tree goes to a task the policy ranks below a ready one but by a recorded
  escape, and the escapes are counted with their grounds beside the figure.

- **SC-008** (FR-012): a follow-up task is built on work that is on `develop` and not yet on `main`; a standards gap holds only
  `main`; a correctness failure never reaches `develop`; `main` moves only on the full checks' green; each knob is one recorded
  setting; and the counts US7 names exist for both settings, staged and `origin/main` (US7). Amended 2026-11-28 (late evening):
  at `review-tier` = `develop-to-main` a builder's hand-in carries a `Decisions:` list and no plan section and waits on no
  review; the review runs once over each `develop` to `main` batch; every finding is recorded with its class, its dependent test
  and its occurred test, and the findings by class exist under each `review-tier` setting held. Expected, an ESTIMATE: a small
  fix's builder minutes, start to commit, a few (the trial's 0.7 to 3.6 over four fixes, measured 2026-11-28, method: the builder's own timestamps, FR-012's basis (a)); the GM's bar is
  the whole landing's, "land a small task in minutes instead of tens of minutes" (462's `request.md`, 2026-11-28 late evening),
  which this criterion does not yet time.

## Review history

- 2026-11-27, round 1 (spec-fidelity, MODE 2 against request.md): CHANGES REQUIRED, 8 items - coverage struck from the hand-in
  (it reinstated the closing-step coverage reversed on 2026-11-26); total tokens per landed task weighed with throughput (FR-006)
  and every per-task figure read beside task size (FR-007); US1 measured by the cross-blocking row; the reuse decision (FR-009);
  the figures sourced; one repair order, a fresh builder; the takeover list by part; the approved sketch recorded in request.md.
- 2026-11-27, round 2 (spec-fidelity-verify, MODE 3): CHANGES REQUIRED, 6 items - the cross-blocking baseline dated to its run
  (32.3 minutes over 130 tasks, round 2's own run of `make task-time`, 2026-11-27 about 16:30Z), the tree-busy figures' real source, T302 parts 1 and 4 and T307 part 2 taken, T308's two
  contradicting clauses replaced, bisection restored to current practice, US4's bound for one bad change.
- 2026-11-27, round 3 (spec-fidelity-verify, MODE 3): CHANGES REQUIRED, 1 item - T307 part 2's parenthetical said only its own
  text. The same commit added FR-010 from the GM's seventh process-reviewer message.
- 2026-11-27, round 4 (spec-fidelity-verify, MODE 3): CHANGES REQUIRED, 1 item - FR-010's like window reworded so the night's
  baseline can meet it (concurrency close, time-weighted, never compared bare).
- 2026-11-27, round 5 (spec-fidelity-verify, MODE 3): FAITHFUL.
- 2026-11-27, after round 5: the "Success measure" section restated as SC-001 to SC-006, each naming its requirements, for spec-lint; no requirement or measure changed.
- 2026-11-27, after T02: FR-010's baseline restated - four pool trees, 3.19 held time-weighted (461 T02), where it had said three; the requirement unchanged.
- 2026-11-28, US6 / FR-011 / SC-007 added (the GM's scheduling priorities): spec-fidelity CHANGES REQUIRED, 5 items (every handout
  path, the rules replaced, the process-bugfix class, repairs below the classes, the escape's ground), then FAITHFUL on the revision.
- 2026-11-28, FR-005's stall wake added (the GM on the 4 h 51 min stall): one NOT-REVIEWABLE round (a figure's label, no round used),
  then CHANGES REQUIRED, 2 items (a success criterion in US3 and SC-001; T107's line separating the gate's span from the test
  binary's), both applied; the round arbiter ruled `accept` on round:spec-fidelity|461-landing-lane#1@6 as the review's verdict.
- 2026-11-28 (evening), US7 / FR-012 / SC-008 added (the GM's three branches): spec-fidelity CHANGES REQUIRED, 6 items (no batch
  cap; reds at either tier by FR-004's rules; the hand-in base; the tiers' wakes; who has the counts; FR-012's place, the fast
  tier's label and the build task), then CHANGES REQUIRED, 1 item (T120's and T101's lines still cutting at `LANE_MAX`), applied.
- 2026-11-28 (evening), round 3: FAITHFUL; then the two bases told apart (a builder's start, a hand-in's base), after feature 463's reviewer's aside.
- 2026-11-28 (evening), round 4: CHANGES REQUIRED, 2 items - "both bases" in US7's acceptance, SC-008 and T126 restated as both
  SETTINGS (staged, and `origin/main`), and T126 owing the builder's start base as a second knob; applied.
- 2026-11-28 (evening), round 5: FAITHFUL.
- 2026-11-28 (late evening), round 1: CHANGES REQUIRED, 5 items (a finding a tier red; correctness-defect exception struck; one landing under origin; warm builders filed 462 T588; T172 line follows), applied.
- 2026-11-30, FR-010's likeness amendment (T243, on 470e131bda), round 1: FAITHFUL.
