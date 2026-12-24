# The efficiency tooling, in one picture - part 4 of 4

Part 4 of [efficiency-tooling.md](../efficiency-tooling.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## The glossary is one file per word (feature 259)

Feature 258's own report said the shared glossary asset "cannot be scoped away". The GM asked why not,
and the measurement said the claim was wrong by 114,727 bytes: `record-format` judges VOCABULARY by
asking whether a word is already defined, a question that needs every term's NAME and never a
definition (`specs/259-glossary-per-term/research.md` R1).

So `interactive/assets/glossary/NNNN-<term>.json`, 720 of them at about 154 bytes each, assembled by
`make glossary` into the `glossary.json` the engine reads and the `glossary.js` the record's pages
load - both unchanged, byte for byte, at the split's landing. What a check reads instead of 144,524
bytes:

| the question | what answers it | bytes |
|---|---|---|
| does this WORD have a definition, under any term? | `research/assets/glossary-variants.txt`, derived | 22,564 |
| is this word itself a TERM? | a filename glob, `glossary/*-<word>.json` - never the whole listing, which had grown to ~30,000 bytes by 2026-10-02 | one line |
| what does one term say? | that term's own file | ~154 |

**The index is not a convenience.** A grep over the term files answers with candidates, not the
claimant: measured, `windlass` matches three of them, because a definition may mention a word another
term owns. That was found by the plan review, after the first draft had replaced the index with a grep.

**Why the filename carries a prefix** when the GM's own form was the bare word: term ORDER decides which
definition a reader is shown where two terms claim one variant - `record.js` builds `defs[variant] =
def` in file order - and seven variants were in that state. The prefix keeps the order, which is what
makes the assembled file byte-identical, which is what makes the split checkable. The seven were then
resolved (the term whose own name is the variant keeps it), so the order stopped being load-bearing
anywhere a reader can see; two tooltips changed, each of which had been showing another term's
definition.

## Verification and iteration, from the root CLAUDE.md, in full

(moved VERBATIM from the root CLAUDE.md on 2026-10-17, feature 383 amendment 6, plan D44: the root keeps one line per rule and an index)

The machinery in one picture, with the GM's rulings and the measurements: `docs/process/efficiency-tooling.md`.

<!-- PROCESS: EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence -->
<!-- PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target -->
- Everything runs through `make`; the hooks refuse or rewrite anything else. The ladder in the skill:
  `make quick` while iterating (testmon selects by change; `ALL=1` runs every quick test), `make done`
  once at the end (the whole gate: lint, the static checks, the pool roll, 100% coverage - but `docs/settings/coverage-exempt.json`, feature 448 - over the
  whole engine), `make done FULL=1` (prompts; adds the perf bookends). What each costs is asked of
  the record (`make audit`, `l7r-gate measure gatecost <target>`), never written here.
<!-- PROCESS: NO_POLLING.busy_waits -->
- `make done` reports every failure together: fix them all, re-run once. Background the final gate
  and act on its notification; never poll.
- **Speed work may ALWAYS change maps** (the GM, 2026-10-18, `specs/387-scale-the-placement-loops/request.md`, "Amendment 1, continued - the GM, 2026-10-18 (verbatim, mid-turn)"; earlier 2026-09-30, feature 297). A faster
  placer that decides differently is held to the rules and the research claims - the cohort, the landing cohort, the gate,
  impl-drift on the code it touched - rather than to identical output; an equivalence test is needed only where an answer is
  kept on purpose.
- **No port or change is held to its bytes** (the GM, 2026-11-18, feature 449 T180, `docs/process/feature-work/part-2.md` "A differing output is
  not a regression"). After a round-arbiter ruling held a port's diagnostics to PIL's exact pixels on formats nobody passes, `specs/449-rust-codebase/request.md`, "2026-11-18, exactness again", and *"we should definitely amend our project guidelines and speckit constitution and whatever else we need to
  update to clarify this and remove any references to things needing to be bitwise identical or anything like that as an
  exactness standard"*. His rule, for every port and every change, not maps alone: an output may differ from what it replaces -
  bytes, pixels, wording, order, format - so long as everything works: its tests pass, it does its job for its callers, its
  research claims hold. Two things are owed, neither an exactness standard: a drawn output must pass its checks and hold its
  research claims (nothing about its bytes, pixels or positions must match), and a ported check must still do its job - its red
  fixtures still fail and the sheets it passed still pass; a check fixed on purpose (the same file) changes as fixed. A
  differential (`make diff-run`, `docs/process/diff-run.md`) shows what moved, a signal to read, never a bar; a lockstep test may show
  two copies agree, but their agreement in bytes is not what is required. Not this standard, and kept: reproducibility (the
  same code and seed give the same map - the generators' determinism, the cache audit, `make counters-inert`), integrity (a
  hash naming a file's content), and the research rules (a quotation verbatim from its source).
<!-- PROCESS: FILE_LINE_CAP.over_bar_refused -->
- Python: ruff, ruff format, pyrefly, and 100% coverage owed by everything the day it lands (but the engine code the Rust port replaces, `docs/settings/coverage-exempt.json`, feature 448), held as a
  floor on the gate (never `fail_under` in `pyproject.toml`). An inner function that is hard to test
  is lifted to module level and tested with plain inputs; dropping the test is not an option. A
  Python file past 1,000 raw lines fails the gate.
- An overlap check against the features already on the map builds an index once
  (`settlement/_geom/indexes.py`) and asks it per candidate; a plan that adds one says how it is
  indexed.
- Edit with `Edit`, not heredoc'd Python; a mechanical sweep uses `scripts/gates/l7r-gate.sh patch <file>`.
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.edited_by_tool -->
- A potentially large file is edited through tooling, never opened and edited by hand (feature 376, GM 2026-10-10, `specs/376-research-group-fixed-costs/request.md`, "The GM's request (verbatim, 2026-10-10, session "Diagram research")"),
  as `make tick` edits `tasks.md`: the research claims sheet through `make research-claim` / `research-claims`. A new
  process that needs one gets its make target with it.
  Foreground-regenerate only the motivating map. Read derived data from the recorded manifest, not by
  re-running the generator.
<!-- PROCESS: TOOL_CALLS_BATCHED.lookups_together -->
<!-- PROCESS: TOOL_CALLS_BATCHED.run_refused -->
- Batch: send the lookups you already know you need in one message; the batching hook blocks a run
  of single-call recon turns.

### Added since 2026-10-17

(moved VERBATIM from the root CLAUDE.md on 2026-12-04 by feature 470 T101, which slimmed the root to what every session needs every time; lines this section already held in fuller form were not repeated; the Python line supersedes the Python bullet above)

- **The task time breakdown** is `make task-time [SINCE=24h]`: each landed task's minutes and blocking minutes by category and make
  target, with percentages; every place that gathers timings feeds it (451 T243). `SINCE=last` runs from where the last report so
  asked ended; it opens with the window's table and a line a task, a batch landing (the second tier) booked to no task (451 T298).
- **A task's closing step, in order** (451 T55): the code done, `make closing-checks T=<task>` (static, hooks-test and quick at once;
  T= judges that task's files and crates, another task's red in the same tree reported apart, 451 T86) with `run_in_background`; the
  plan section and `make decide` written while it runs; `make quick` again if the section moved after it started.
  `make decide` is told this order and a foreground closing check refused (`static_runs_hooks/order.rs`, `FOREGROUND_OK=`).
- **Work budgets** (feature 443): each stage's counted operations (`make work-budget`, the record `docs/generated/work-budget.md`) against a
  budget derived on paper (`.tooling/templates/derivation.md`, judged by the `work-budget` agent; `docs/process/work-budget-rubric.md`); a
  first budget needs its SOUND, a change the GM's words (`make budget-change`) - but a budget is an estimate (444 FR-022, the GM
  2026-11-03: "even twice as high"): a stage lands at up to 2x it on the audit's LEEWAY, work the derivation missed raises it on a
  SOUND re-derivation (`RAISE=1`; past 2x its first, two independent SOUNDs; past 10x, his words), and growth gets no leeway; an accepted stage is held at the push.
- Python: none is left - ruff, `pyproject.toml` and the lockfiles went with the last of it (feature 449 T158); the Python unit tests, their planner, the coverage floor over Python and the Python-only static checks were deleted (feature 449 FR-001b, the GM 2026-11-10: "Yes delete everything except that group, please."), the tests readable at the tag `python-tests-before-removal`. New Rust code owes 100% line coverage from its own tests.
