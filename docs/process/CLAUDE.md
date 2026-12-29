# `docs/process/` - how the work is run, and why

**Reading this from another project?** Some of what stands here is particular to this project, its maps or the one laptop it runs on: counts of
builders and compile slots, memory, power, Rust's build. Much is not: what was tried, with its figures, on saving tokens, on where a task's time
goes, and on reviews, in work done by Claude Code. Take the reasoning and measure again; the numbers are this machine's. Start with
[for-other-projects.md](for-other-projects.md): the findings that hold anywhere, each with its figure and how sure it is, and what not to copy.

**Process decisions**

- `<IDENT>/` (capitals and underscores) - one decision. Newer ones open with a `CLAUDE.md`, the rules one a line, with the reasons in
  `why.md`; the rest have both in `decision.md`. Each has `ident.json` (what the checker reads) and `history.md`. `make guards`
  prints which files enforce which.
- `process-decisions.md` - decisions with their reasoning and numbers: before changing how work is organized.
- `process-idents.md` - what an ident is, its files and how code cites it: when you write a check, setting, checklist or agent
  file, or `check process-idents` refuses something.
- `process-format.md` - the GM's standards for how an ident's `CLAUDE.md` and `why.md` are written.
- `karo-name.md` - why the factory is called `karo`: the three words it is, with their kanji, and which vowel is long.
- `audits/` - one file for each mechanism that costs time or tokens: what would show it is not worth its cost, and when it was last
  audited (`make audits`).
- `guards/` - where to look when a guard blocked you.
- `claims-index.json`, `claims-blocks.json` - each process citation's last verdict and the text it was judged against; written by
  `make claims-checked KIND=process`, never by hand.
- `reviewer-notes.md`, `coverage.jsonl`, `coverage-sources.md` - the process reviewer's notes, the list of them, and where they
  came from; where each stands is in no file here (`make note-marks`).

**Doing the work**

- `worktrees.md` - the trees, branches and tiers: starting work, a blocked sync or pool tree, a push conflict.
- `container.md` - the dev container: a missing program, a new dependency, the memory limit.
- `feature-work.md` - a feature from its claim to its tasks, and adding a rule to a review agent.
- `reviews.md` - which review a change to a map owes, and how to start it.
- `efficiency-tooling.md`, `iteration-loop.md` - the verification rules in full, and the measurements behind them.
- `measurement.md` - how to measure the project's own work.
- `approach-checklist.md` (work on the maps), `tooling-checklist.md` (work on how we build them) - a task's approach block, and the
  questions on a process change.
- `work-habits.md` - the habits of a task of any kind at work: before you run, log or report anything.
- `performance-checklist.md` - how time and counted work are weighed in speed work
  (its questions: `question-lists/speed-ups.md`).
- `quiet-times.md` - what each step of a builder takes on a quiet machine, with its day and commit: before you say what a speed-up saves.
- `placement-checklist.md` - which process ident a concern goes under, or whether it needs a new one.
- `map-work-checklist.md` - the questions of work on a map: a new kind of thing, a placement rule, a check or probe, a page, the pool.
- `when-a-fix-fails.md` - before another try at a fix that did not work.
- `switches.md` - the iteration switches (`make switches`).
- `diff-run.md` - comparing a port's output with the original's.
- `work-budget-rubric.md` - deriving a hamlet stage's work budget.
<!-- PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named -->
- `procedures/` - a task whose line says `[procedure: <name>]` follows the file of that name.
- `question-lists/` - the questions worth asking of each type of work (its own index): when you answer, attach or write one.
- `conversion-*.md` - parts of the procedure `process-decision-conversion`, which names each at its step.
