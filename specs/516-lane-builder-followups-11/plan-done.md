# 516-lane-builder-followups-11 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T26 (a plan command waited in the launcher: 49 kept builds compared one by one, and a tree at staging refused all of them)

- **Approach**: `scripts/hooks/lib/tool-source.sh` alone. (1) `tools_may`, new, reads the object ids of every kept build's sources in one
  `git cat-file` process and names the builds that may match; `tools_same` and `tools_beside` run `git diff` on those alone. (2) `tools_beside`
  takes a builder's HEAD that staging holds, as it took one that develop holds. No Rust moves, and the gate's own lint stays as it is.
- **The cause** (observed 2026-12-23, method: a shell trace of the launcher in the pool tree b7, with `make decide` timed around it). The task
  line's first suspect is half of it. (a) Each call ran one `git diff` for each kept build, up to four times over: 196 diffs, 20.3 s of one call (measured 2026-12-23 (the shell trace)). The kept
  builds had grown to 49. (b) Trees are handed out at staging's tip, while the kept-build rule of 489 T65 asks for a commit of develop, so
  a tree with no edit stood in line for a compiler token: the first `make decide` was stopped at 10 minutes, still waiting (measured 2026-12-23 (timed in b7)). The gate's own
  work, on a ready build, is 1.3 to 2.3 s (measured 2026-12-23 (timed in b7)).
- **Every site of the cause** (method: `git grep` of `diff --quiet` and of the kept builds' listing in `scripts/`): the loops over kept builds in
  `tools_same` and `tools_beside`, both changed, which every `l7r-gate` and `l7r-rust` call of a pool tree goes through, the light trees'
  too. The loop in `tool-refresh.sh` runs in the detached refresh, where no builder waits, and is left. The ask for a develop commit stood in
  `tools_beside` alone; `process-refs`, the other paperwork commands and `l7r-rust` gain from it too.
- **Kept as it was**: a tree that edited the command's own crates (plan, checks), the dispatch or a workspace file still builds its own, since a
  verdict comes from the code it judges (451 T41); so does a HEAD neither branch holds. The bound of ruling `ask:t65-t66-kept-tool-build`, the
  own crate judged by its own code, is not moved: what changes is which branch may hold the commit.
- **The filter cannot serve a wrong build**: `tools_may` only leaves builds out. Each one it names is still held against the tree by the same `git diff` as
  before, and where its one answer comes back short it names every build.
- **Tests**: `tests/hooks/test-l7r-gate.6.sh`, its last section, run with the code. A tree at staging is served staging's build. Where staging's tip has no
  build, the older build HEAD holds answers. With the plan crate edited, the tree builds its own. An uncommitted edit, or an uncommitted removal, that
  brings a tree back to a kept build's sources is served that build. A tree that matches no kept build asks no `git diff` of any.

### T26 Approach (checklist part A)

1. **The goal, in the world.** A builder's `make decide` or `make plan-delta` answers in seconds.
2. **The constraints.** 451 T41 (a verdict from the code it judges), the ruling `ask:t65-t66-kept-tool-build`; the plan review stays with the builder.
3. **Where each comes from.** G: RN-243, the task line. O: the trace above.
4. **Do they describe the world here?** Yes: traced and timed in a pool tree on the busy host, 2026-12-23.
5. **The order.** After nothing; 516 T21 asks about `builder-checks` and is not touched.
6. **The exits.** Green: the calls answer in seconds, timed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: two causes, each removed.
8. **The budget.** One landing.
9. **Done, measured.** `make decide` through its full wrapper: 14 calls, 1.6 to 6.8 s, median 3.7, and `make plan-delta`: 5 calls, 2.0 to
   2.6 s, and three calls before those took 13 to 31 s with under 2 s of CPU, where no wait in the tool was found and the disk was under pressure,
   the likely cause and not a shown one (measured 2026-12-23 (timed in the pool tree b7)).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding: builders wait 620 min a day on commands that read text (measured 2026-12-23 (the task line's own count of the transcripts)).

**Found and left?** none

**Performance work?** yes: the builders' loop (tooling, no engine stage).

**Decided by a measurement?** Adopted, in `docs/process/audits/build-slot/part-7.md`, the figures in its text; no results file saved.

### T26 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** In the launcher, `scripts/gates/l7r-gate.sh`, before the gate starts: the compare with the kept builds, then the wait for a build.
2. **Removes work, or only moves it?** Removes it: up to 196 git processes become a few, and a build is not made at all.
3. **What do you expect it to save, and why?** Up to 20 s of a call (measured 2026-12-23 (the shell trace)) where no kept build matches, and the whole build where the tree stands at staging
   with the plan and checks crates unedited.
4. **How does the work grow with the settlement?** n/a; it grew with the number of kept builds, and now barely does.
5. **What did the before and after show, and under what conditions?** One look over the kept builds, old and new in turn, load 36 to 45, measured 2026-12-23 (timed in the pool tree b7): 4.6, 4.6 and 2.5 s
   against 0.6, 0.6 and 0.3 s with a gate file edited, and 2.8 and 4.2 s against 0.2 and 2.3 s with none.
6. **Did any map move, and does it still keep the research?** No map code is touched.
7. **What was decided, and where is it recorded?** Adopted: `docs/process/audits/build-slot/part-7.md`.
<!-- plan-archive: archived 2026-12-23 -->
### T21 (the checks of builder-checks that compile nothing stood minutes behind a build of the tools)

- **Cause.** `make builder-checks` asked its first steps (`rust base`, `rust comments`, `rust format`) of the launcher with no word that
  a stale build would do. In a tree whose tools no kept build matched, the launcher then waited for staging's shared build, or made the
  tree's own. Seen 2026-12-23: in b5, clean at staging's tip 1501752907, `rust base` alone stood in that wait until it was stopped at its
  10-minute limit, and nothing in the event log said so (method: the steps timed one by one through the launcher). The other half:
  process-idents built the tree's own checks program, 78 builds inside builder-checks,
  a median 92 s, 26,983 s in all, observed 2026-12-23, method: the event log's `tool-build` lines of 2026-12-22 and 23 whose `make` is
  builder-checks and whose name is l7r-gate-checks. The checks
  themselves, on a kept build: base 0.1 s, comments 1.0, format 0.6, fn-length 0.4, file-scale 3.0,
  spec-lint 0.4, process-idents 9.7 to 17.3, comment-form 0.2, measured 2026-12-23 (one run each in b5, process-idents two, load 46 to 57 on 22 cores).
- **Every site of the cause.** The seven quick steps of the recipe are the class, and all go through one shell function now (`q`). The
  steps after them (`test`, `check`, `cover`) compile, and keep their wait: what they run judges the code. `make crate-checks` and the
  hand-in are other recipes; the hand-in's own builds are T01's.
- **Approach**:
  1. `L7R_GATE_AS_BUILT=1` in `scripts/gates/l7r-gate.sh`: a call runs a build there is and waits for none - the tree's own where it is
     current, else the newest kept build its HEAD holds (`tools_newest`, whose search is taken out of `tools_older` so the two share it),
     else develop's good build, else the tree's own, stale. Only a tree with none of these builds.
  2. The recipe asks every quick step so. The fresh build of process-idents (497 T28, 495 T88, 516 T01) goes. Where the tree edits
     the check's own crates, the build that ran may lack the edit, so its red is shown and not counted; promotion asks a fresh build.
  3. Function length and the 1,000-line bar leave the recipe: they are lint, which the GM ruled out of the builder. Promotion's lint
     refuses the first (clippy's too_many_lines) and its `make static` the second. The verbs stay: `fn-length --held` is `make lint-fix`'s.
  4. process-idents reads its files side by side (`claims/process/each.rs`, 8 threads at most, a GUESS): the citations, the settings
     and each ident's own checks, one after another before.
  5. Phase lines: `base` and `comments` write one under builder-checks (`phase::asked`; `format` had one), and a wait for a shared build
     writes one of step `tool-wait` in the waiting tree's name (`tools_wait_said`). The `check` steps' own lines (`check:<name>`) are
     in T08's tree, uncommitted in b1 on 2026-12-23, and are left to it: the same lines written here would conflict with that work.

Decisions this makes that the task line did not dictate:
- A rule the builder's own tree adds to process-idents is not asked of that tree before the hand-in. The tests of the check's crate run all the same.
- A tree standing on a commit newer than any kept build is judged by the nearest older one.

Rule unchanged: PLAN_LINTED_BEFORE_REVIEW, SPEC_LINTED_BEFORE_REVIEW - the same checks are asked with the same words, of another build.

### T21 Approach (checklist part A)

1. **The goal, in the world.** A builder reads a red of these checks within seconds, whatever the tools' builds are doing.
2. **The constraints.** A check's red still ends the run before any compile (497 T36); a verdict on code comes from the code it judges
   (451 T41), which is why an edited check's red does not count here; no lint at the builder's level (the GM).
3. **Where each comes from.** G: the lint ruling and the task line. O: the figures above.
4. **Do they describe the world here?** Yes: timed in b5 and read from the event log on 2026-12-23.
5. **The order.** None: T01 (the hand-in) and T08 (the steps' list) are being built beside it and touch the recipe's neighborhood.
6. **The exits.** Green: the quick steps end in seconds with a shared build under way (`tests/hooks/test-l7r-gate.15.sh`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The figures of the performance checklist's item 5.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a map: a builder waits minutes for an answer that takes seconds.

**Found and left?** none

**Performance work?** yes - the builders' loop; the checklist is below.

**Decided by a measurement?** no - the GM's ruling and the task line decided it; the figures are in this section.

### T21 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** Waiting for a shared build, or making the tree's own; then process-idents, whose passes over the tree's
   files ran one after another: citations about 4 s, a `git grep` 3 s, each ident's checks 4 s, settings 3 s, measured 2026-12-23 (git's own trace of one run in b5).
2. **Removes work, or only moves it?** The waits and the builds are removed. The threads move work onto more cores: the CPU time is the same.
3. **What do you expect it to save, and why?** The wait whole, and most of process-idents' passes; the `git grep` stays.
4. **How does the work grow with the settlement?** n/a: it grows with the tooling's files, linearly, as before.
5. **What did the before and after show, and under what conditions?** process-idents, the kept build against this tree's own, their order mixed: a median
   25.6 s before (9 runs, 10.5 to 44.8) and 7.9 s after (9 runs, 4.3 to 33.8, the longest the new program's very first), its CPU time about 5.5 s
   before and 6 s after, measured 2026-12-23 (wall clock in b5, load 45 to 91 on 22 cores). All six quick steps together: 7.1 to
   8.8 s after, measured 2026-12-23 (three runs, load 50 to 55), against a wait of 10 minutes and more for the first of them alone that morning.
6. **Did any map move, and does it still keep the research?** No engine code is touched.
7. **What was decided, and where is it recorded?** Here and in the recipe's comment.

<!-- plan-archive: archived 2026-12-23 -->
### T27 (the GM, 2026-12-23, RN-243: "if it's not obvious which time is, like, blocking time and which time is, like, parallelized time, then that's a problem")

- **Approach**: the cause is that each report was written to state a sum, and nothing asked it whether anything waited on those
  minutes. Read on 2026-12-23 by grepping every module behind `l7r-gate measure` for printed minutes, hours and seconds: only
  `make task-time` and `make measure-compare` split them. So one list holds every report and what each of its figures is, and one
  place prints it.
  - `rust/gate/crates/core/src/measure/time_kind.rs` (new): the three kinds - the work waits on it; it runs beside the work; not
    measured which - and the list, a report a row, each figure with its kind. `measure::cli`, the one door of every
    `l7r-gate measure` report, prints the report's row above it (on stderr where the report is JSON, so what parses it still does).
    `make review-cost` and `make test-times`, which have other doors, print theirs the same way.
  - A test reads the subcommands `measure::cli` names in its usage: each is in the list, or in a second list of those that state no
    time, with nothing in both. A report added later cannot leave the question out.
  - Rows ordered by blocking: `make task-time`'s category and target tables and its two window tables sort by blocking PLUS
    minutes today, which adds the kinds; they sort by blocking, then minutes. `make measure-compare` and the "biggest" table already do.
  - The step-back bundle's `time.md` sums tool calls sent side by side, so its total can pass what the session waited. Each second
    goes once, to the call in flight that ended last (the one the turn waited on); a row states waited and summed minutes apart,
    ordered by waited.
  - `make task-time-turns-and-tokens`: its category minutes book each second once, its by-agent minutes overlap; the by-agent
    column's heading says so. `make where-time`'s agent minutes the same.
  - Phase lines: each gains `run`, the pid of the outermost make it ran under, in `phase_row`, the one form every writer uses.
    WHY: a run's steps go side by side, and runs with the same goal in the same session look alike. The overlap is 790 of the
    4,913 min the Phase lines sum to, measured 2026-12-23 (python over the last 6 MB of each 5xx event log, lines since 2026-12-21,
    `src` rust without slot-tell, summed against the union of spans by tree, goal and session). Whether a session waited on the run stays read from
    the Bash lines, as `make task-time` does; a pre-warm is told by its step.
  - The checklists and forms: `docs/process/performance-checklist.md` (question 1: which of the minutes block),
    `docs/process/approach-checklist.md` (the budget), `rust/guard/CLAUDE.md` (a new guard's cost), the audit register's rule in
    `docs/process/process-decisions/part-1.md` (an entry's `cost:`), the round arbiter's `fix_minutes` and the step-back bundle's
    question 3, `scripts/container/builder/measurement.md`. `docs/process/measurement/part-1.md` section 3 holds the rule and
    names the list. An entry already in the register is not rewritten: its next audit states it.
  - The lane's lines that state what a batch or a snapshot took (landed, ended, superseded, moved, a green not promoted, and
    `make lane`'s last landed batch) say those minutes ran beside the builders.
  - Left out, with why: the lane's and watchdog's other lines state how long something has stood or its bar, an age and no cost;
    `docs/process/reviewer-notes` and past measurements are records. A builder step's own row is T08's.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map | - | - | none | - |

### T27 Approach (checklist part A)

1. **The goal, in the world.** A reader of any time report sees at once which minutes hold work up.
2. **The constraints.** Never add the kinds; what parses a report still parses it; no new step for a builder (T08's rule): the test
   is a unit test of the measure crate.
3. **Where each comes from.** G: RN-243, and the definition of blocking of 2026-11-25 (`docs/process/audits/blocking-definition.md`).
4. **Do they describe the world here?** Yes: 790 of 4,913 phase minutes overlap, measured 2026-12-23 (the event logs' Phase lines, summed against their union).
5. **The order.** Before T08, whose step costs can group Phase lines by `run`.
6. **The exits.** Green: the tests below. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every subcommand is listed, by test; a table whose largest-minutes row blocks least puts it
   last, by test; tool calls that overlap state their clock once, by test; a Phase line carries its run, by test.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Today a reader ranks work that runs beside everything else as a lever for time.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

