# The efficiency tooling, in one picture - part 3 of 4

Part 3 of [efficiency-tooling.md](../efficiency-tooling.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## 6. The records that make all of this auditable

Without these, "is this guard worth what it costs" is an impression. With them it is a query.

| record | answers |
|---|---|
| `.git/l7r-records/run-log/` | every gate run with its elapsed seconds, scope, result and commit - so a target that quietly gets slower shows up in history rather than in someone's memory |
| `~/.claude/guard-log/` + `make audit` | every block, rewrite, reminder, permit and escape, per guard **and per RULE**, with the **escape rate**. A guard escaped more often than obeyed is costing a round trip to prevent nothing - that is what retired the quick+done refusal (62% escaped). Since feature 168 EVERY acting branch of every guard records, and the rule slug says which of a guard's rules is carrying the cost - "no-poll fired 32 times" cannot. It is HOST-WIDE and gitignored-by-absence rather than in a clone, because a hook fires for commands that name no working tree at all; the cost, stated rather than hidden, is that a container rebuild loses it |
| `.git/l7r-records/bypass-log/` | every override with the reason someone will read |
| `make test-times CRATE=<dir>` | where a crate's test time goes (each test alone, those over a tenth of a second listed) |
| `make sampler-report [SINCE=] [UNTIL=] [LOG="<files>"]` | the machine's memory and load while builders hold pool trees, a row for each count of trees held - anonymous memory against the container's limit, memory and CPU stall, load, compilers, OOM kills - from the samples the one sampler writes every ten seconds into the common git directory (`/diagram/.git/l7r-events/samples/`) (`make builder-tree` starts it with each handout; `make sampler`, `sampler-start`, `sampler-stop`; feature 451 T274, `docs/process/audits/memory-sampler.md`) |
| `make builder-done T=<task(s)> MSG="<subject>" [F=] [GUARD="<reason>"]` | a builder's end in one command, so its pool tree goes to the next task before the carry and the landing (451 T394; the three warm trees stood idle 23% of an eight-hour window with the queue never short, `docs/records/measurements/2026-11-27/tree-idle/results.md`): since 461 T08 the HAND-IN - the tree applied onto where work lands (`make tiers`' `hand-in-base`: `staging`'s tip at `staged`, `origin/main` at `origin`) and the landing's first pass asked there before the commit - the commit made on the task's branch `task/<feature>-<tasks>` (463 D5; history: until 2026-12-05, 463 T159, it was kept under a private done ref per task), the tree released, then the next dispatch and `handed in to the lane` printed in that order; a fix or closing-half builder runs it itself at its stop point, answering its conflicts and refusals in its tree (461 T43), the session for a build half or a measurement; `make builder-trees` lists each handed-in commit not yet carried, `make builder-tree` refuses a task its next tree while its own handed-in commit waits (451 T398), and `make carry COMMIT=<sha>` alone carries one (451 T397) |
| the perf bookends | recorded with the machine's state at both ends and flagged over 5% at landing - never a gate (feature 375 amendment 5) |
| `make task-time [SINCE=24h] [UNTIL=] [F=]` - THE TASK TIME BREAKDOWN | each task landed in the window, across features, by category (the main session's and the builders' turns by the tool each ends in, the commands by make target and phase, the review agents by kind, the waits) and by make target or program: MINUTES (machine time, overlapping) and BLOCKING minutes (the main sessions' clock, each wait booked to what it waited on, a builder's own time descended into), each with its % of the task and of the window; the biggest blocking named with the share a foreground run could have backgrounded (451 T243). Every gatherer of timings feeds it: the guard's event log (`.git/l7r-events/`), the gate's run records (`.git/l7r-records/run-log/`), the review ledger's costs (`make review-cost`) and the landing log (a landing's `Phase` lines) |
| `make task-progress [BACK=<N>h] [AT=<ISO UTC>]` - THE TASKS IN FLIGHT | what is running NOW, before anything lands: a block each held pool tree's builders (task, tree, minutes since dispatch, context against the cap, the open make run with its last finished phase or a model turn, and their minutes so far by the task time breakdown's own categories), a block each landing in flight, a line each page session, free tree and task carried but not landed; machine minutes, no blocking; it reads only (451 T293, `rust/gate/crates/measure/src/measure/task_time/progress.rs`, whose doc names its gaps; `docs/process/audits/task-progress.md`). `AT=` replays a past moment |

## 7. The caches, and what invalidates them

Two derived caches make the difference between a warm tree and a cold one. **Both are gitignored and
per-tree**, so a fresh tree starts cold. (This section was written 2026-08-30, when each session worked in a clone of its own
made fresh; since feature 463 every tree is a worktree under `/diagram/.worktrees/`, and the builder pool keeps its trees, and
their caches, warm between tasks, 451 T285. testmon left with pytest, 449 T213; its rows below are history.)

| cache | where | size | what it holds |
|---|---|---|---|
| testmon | `.testmondata` | 1.5 MB | per test, the source files it executed, keyed by CONTENT hash |
| the roll cache | `.gencache/` | 15.7 MB, 470 files | finished map rolls, keyed by the subject and the rolled code |

**What invalidates testmon** (measured, not assumed): every one of its 3,331 file rows carries a
content hash (`fsha`) and **zero carry an mtime**, so a fresh checkout's new timestamps invalidate
nothing. Every path is repo-relative - **0 of 3,331 absolute** - and no file outside the repository is
tracked. It is additionally keyed to an `environment` row: the Python version and the exact installed
package list, so an interpreter or dependency change correctly invalidates the whole database.

**The one gap, which predates any of this**: testmon tracks executed PYTHON, not data. A test whose
behavior depends on a fixture or a manifest re-runs only when its code changes. The gate covers it,
because the gate never selects.

**Could the cache be shipped so no tree is ever cold?** Technically yes - it is content-addressed and
position-independent, which is exactly the property that makes a copy valid. Two things stop it being
an obvious win, and both are recorded here so the question is not re-derived from scratch:

1. **The vehicle cannot be a commit.** A 1.5 MB binary SQLite file that changes on every test run is
   the worst possible shape for this repository's concurrency model: several trees land work per day, and
   a shared binary blob conflicts on every concurrent push. That is the same pathology the run log
   and bypass log avoid by being one file per entry.
2. **The natural producer is forbidden from producing it.** Main is never a workspace - the ONE thing
   a session runs there is render-sync - so main cannot build a testmon database or a roll cache by
   testing. A copy would have to come from a sibling tree at the same commit, or from the idle
   runner, or from CodeBuild.

**And the payoff is small**: 25.3 s - 4.1 s = **~21 s, once per tree**, against roughly one or two
new clones a day in 2026-08 (history: a session's clone was made fresh then; the pool's trees are made once and kept). The roll cache is the larger prize of the two and would be the one to price first
if this is ever taken up.

## 8. What all of this is worth, and how to tell

The honest summary: the short-circuits (layer 1) and the selection (layer 2) do the heavy lifting -
48 gate runs skipped entirely, and a `quick` that answers in four seconds. The guards (layer 3) are
cheaper than they look ONLY because they now correct and teach rather than refuse; when they were all
exit-code-2 they cost 280 round trips in six days.

The test of any future addition here is the one the GM set: **does it cost less than what it saves?**
A guard that fires on correct work fails that test twice over, because it also teaches a session to
reach for the escape as a matter of routine - which is why every escape lands its reason in a log
somebody reads.

## 9. The verification and iteration rules, as ruled

*CLAUDE.md keeps each in a line; this is the record with the GM's words and the measurements.*

- **Python changes**: `ruff check` + `ruff format --check` + `pyrefly check` (the mypy-strict rule set), and the coverage floor - `coverage report --fail-under=100` over the whole engine, run by a plain `make done`. It is NOT a pytest flag: `pytest-cov` is never given one and `[tool.coverage.report]` deliberately omits `fail_under`, so the floor runs LAST and a run's own failures are reported before the coverage table.
- **THE ENGINE CODE THE RUST PORT REPLACES IS EXEMPT** (feature 448, the GM 2026-11-02: "We can relax that for the engine code at this pooint since that's going away, so long as we maintain it for our other Python code not currently slated to be removed (tools, automated checks for hand-drawn maps, etc)."): `docs/settings/coverage-exempt.json` lists it, each file with its reason; the gate's report omits those files (`coverage_exempt omit`), the hamlet floor and the changed-module coverage went with pytest, and `coverage_exempt report` prints their unrun lines as information and refuses a stale entry (`make coverage-exempt PRUNE=1`). A file the record does not name owes 100%.
- **100% COVERAGE IS OWED BY EVERYTHING, THE DAY IT LANDS.** *"A new tool absolutely should silently owe one hundred percent coverage the day it lands."* Enforced in the standard manner - a floor on the gate (`coverage report --fail-under=100` in the skill Makefile) with the measured surface DERIVED (`source = ["l7r"]`) - never by a ratchet and never by a roster somebody maintains. **Do NOT put `fail_under` in `[tool.coverage.report]`**: `pytest-cov` reads it there, so it would fire on every partial run (a partial run) and would break the deliberate ordering the floor depends on.
- **AN INNER FUNCTION THAT IS HARD TO TEST GETS LIFTED OUT (GM 2026-08-28).** *"If something is only available as an inner function in a closure, then you can move it out into its own function to make it more unit testable. That is a common unit testing paradigm ... you can generally have your unit tests be much simpler if you're just calling functions that take simple inputs and outputs without needing to create a lot of very complicated setup."* **Dropping the test is not one of the options** - a session that meets a closure it cannot reach and writes "dropped (nested closure)" leaves the branch untested. Lift the closure to module level with its captured values as parameters, have the inner one delegate so there is ONE body, and test the lifted function with plain dicts and tuples - `web_pieces`, `web_rejoinable` and `fan_rival` are the worked examples, each of which previously needed a whole settlement, a fabric list and a water list to ask a yes/no question. The exception is narrow and must be stated where it is taken: an inner function that genuinely simplifies the implementation AND whose extraction would cost measured performance. *"There usually is not"* such a benefit.
- **AN OVERLAP CHECK WITHIN A MAP IS PERFORMED IN ITS EFFICIENT FORM (GM 2026-09-08, constitution Principle X clause 15).** *"We will need to take care to make sure we do not have every item on the map checking for overlap with every other item, or anything silly like that."* Any test of a candidate against the features already on the map - a tree against the crops, a scatter mark against the treads and the water, a parcel against the houses - builds the geometry that does not change during the scan into an index ONCE (`settlement/_geom/indexes.py`: a bounding-box prefilter, a `PointGrid`, a `RingIndex`, a `KeepoutGrid` holding every keep-out of one scatter) and asks the index per candidate. In a CHECK that verifies a rule the index prunes and the exact test decides, so no check is coarsened; a PLACER, fill or scatter may instead decide by a faster form - a conservative raster of the blocked ground, candidates proposed from a region, a coarser lattice - and the maps may move, held to the rules, never to identical output (constitution v2.27.0; GM 2026-09-30, feature 297: *"it is perfectly acceptable for maps to change as a result of these optimizations. They do NOT need to remain identical in output"*). The measurement behind it: the windbreak tested each of 37,490 candidate clumps against every edge of every crop polygon (7.2 million segment distances, 77% of a 7.3 s stage) beside an `Indexed` registry the farmhouse placer already queried, and the marsh scatter rebuilt its whole watercourse list per point; both stages went to under 2 s with byte-identical maps. It governs new code and code a profile shows costing time (`make map PROFILE=1`); a plan that adds an overlap check says how it is indexed. Not mechanically enforced and no subagent reviews it today, by the GM's ruling; the future review of overlap-checking code is recorded in `specs/218-efficient-overlap-checks/spec.md` D4.
- **Edit files with `Edit`, not with heredoc'd Python that rewrites them.** This costs no extra round trips - several `Edit` calls batch into ONE turn exactly like one folded bash command does - and it removes a hazard the patch script carries by construction: Python-inside-a-heredoc that itself contains quoted Python has to be hand-escaped, and when it breaks it breaks as a `SyntaxError` in the PATCHER, so the anchor never even gets tested and a full model turn goes on rewriting the quoting (measured on one fix: three failed patch scripts, about 10% of the task, every one a quoting slip rather than a wrong anchor). Keep heredocs for analysis, asserts, and glue that contains no quoted code - and when an edit genuinely must be scripted (a mechanical sweep over many files), **use `scripts/gates/l7r-gate.sh patch <file>` (the edits as JSON on stdin) rather than hand-rolling the loop**: each (anchor, replacement) is its own write, so a stale anchor is REPORTED and skipped while every other edit in the batch still lands, and anchors match whitespace-insensitively because most anchor misses span a line wrap. The ad-hoc form - accumulate every edit, write once at the end - discards the substantive edits beside one cosmetic miss and reports success.
- **Foreground-regenerate ONLY the motivating map - never a pre-gate pool sweep.** The gate verifies the pool itself, and render-sync regenerates main's renders from main's own tip, so a worktree's own `pipeline/regen.py pool/*/*/*.gen.py` before `make done` is pure waste (evidence in [`iteration-loop.md`](../iteration-loop.md)).
- **EVERYTHING RUNS THROUGH `make`, and it is enforced rather than requested.** A bare interpreter reaching an engine entry point, a bare cargo, a make driven by a foreign makefile, or an inline override supplied to skip a prompt is refused BEFORE it runs by `rust/guard/src/guards/make_only_hooks.rs`; the engine refuses in-process calls too. In the diagram skill the ladder, cheapest first, is `make quick`, `make done` (NOT the quick one), `make done FULL=1` (prompts, cancels by default, logs a reason). **What each costs is asked of the recorded runs, never written down** (GM 2026-08-30, on a guard message quoting a gate cost that had been wrong for three days): `make audit` prints the history; `l7r-gate measure gatecost <target>` prints the median a guard message would quote. Every refusal names the target that does the job, because a guard that blocks a legitimate question without giving the route is a guard that gets worked around.
- **`make quick` selected by CHANGE** (pytest-testmon, GM 2026-08-26) while Python tests ran in it; with the tests (feature 449 FR-001b) and pytest (T213) gone it runs ruff's outright errors and the fast tree checks, and the Rust crates' checks reuse a crate's last green result instead (`make rust-test`, T93).
- **`make quick` is the UNIT form; `make done` is the INTEGRATION form (GM 2026-08-26, constitution "quick runs the unit form; the gate runs the integration form").** The Python tests that carried a quick and a full form (`tests/_scope.py`) left with pytest (feature 449 T213); the rule stands for what replaces them.
- **`make quick` while iterating, `make done` ONCE at the end.**
- **`make done` reports ALL failures together.** Fix everything it lists, then re-run once. On a coverage failure it also prints the lines you changed that no test reaches.
- **Background the final gate - and NEVER poll it.** Act on the completion notification. ENFORCED by the no-poll guard (`rust/guard/src/guards/no_poll_hooks.rs`), which blocks `pgrep -f`, sleep-loops, and the `command sleep` bypass. (A wait on genuinely EXTERNAL state passes by putting `POLL_OK` in the command with a note saying what it waits for.)
- **Read derived data from the recorded artifact, not by re-running the generator.** Regenerate when you need to change what a generator DRAWS; read its manifest/output when you need to know what it drew.

## `make record` - the record's pages are derived (feature 258)

`make record` builds the research record's site from its questions under `research/questions/` and the registry's
fragments under `research/sources/` (features 258, 301, 303); `CHECK=1` reports any committed page that differs, in
**0.11 s** over the whole record (20 pages, 1,251 fragments). It runs in two places, and the second is
not redundant: the gate (`tests/interactive/test_record_assembly.py`) and the push
(`scripts/sync-with-main.sh`), because a record-only change takes the DIRECT route and never reaches the
gate at all - the same reason `entry-gate.sh` is in both.

What it saves is not the session's own editing (0.56% of all tool output, and 90% of those reads were
already windowed) but the CHECKING AGENTS: `record-format`, `quote-check`, `entry-drift` and
`source-applicability` were spending 23-98% of their whole context on one page to check one entry
(median 68% over 17 recorded runs). `make record-prepass Q=<NNNN>` and `make quote-verbatim
Q=<NNNN>` name the files a check should read; the agents' own contracts tell them to
read those and not the page.

`scripts/hooks/record-edit-hooks.sh` keeps the fragments the source: an Edit aimed at an assembled page is
re-aimed at the one fragment holding its text, and refused where none or several hold it.
