# The efficiency tooling, in one picture - part 1 of 4

Part 1 of [efficiency-tooling.md](../efficiency-tooling.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## 0. The cost ladder everything else protects

HISTORY: the table is the Python gate of 2026-08-30. Its Python lint, type check and tests are deleted (449 T78, T158); what the
targets run now is in [part-4.md](part-4.md) and `make help`.

| target | what it runs | measured 2026-08-30 |
|---|---|---|
| `make quick` | lint, types, and every test that does not roll a map | **4.1 s** warm / 25.3 s cold |
| `make _reference` (internal) | one seed of the reference hamlet, and nothing else | **29 s**, or ~0 on a roll-cache hit |
| `make done` | lint/format/types, THEN reference, then hooks + the suite (feature 168: the static phases run first, so a break ruff cannot fix is reported before a map is rolled) | **median 156 s** over the last 20 green runs |
| `make done FULL=1` | + every pool map + the seeds 41-44 ratchet | minutes; prompts, and cancels by default |

<!-- PROCESS: GUARD_FIRINGS_LOGGED.no_typed_duration -->
Re-measure any time: `make audit` prints every recorded run with its elapsed seconds, and
`l7r-gate measure gatecost done` prints the current median. **No guard message or Makefile prompt states a
duration from memory any more** (feature 162) - they ask the run log or say nothing, because a number
typed into a string in August is wrong in September and nothing tells anybody.

## 1. The expensive thing skips itself

The cheapest run is the one that does not happen. Four short-circuits, each keyed on CONTENT rather
than on time:

| mechanism | what it skips | what re-opens it |
|---|---|---|
| `ci verified-done` | the WHOLE gate, in ~0 s | any change to engine `.py` (compared by its blob id since 449 T247 deleted `codeid.py`; its docstring-stripped AST before) or to pool gens/manifests. **Not the page's CONTENT since feature 207** - the glossary, the sibling texts, the place card, the page's phrases (`interactive/assets/*.json`), the registry's `Name:`/`Covers:`/`Label:`/`Sources:`/`Entry:` docstring tags, the placement-stages notes and the pool index's text and stylesheet are data files, outside the engine key and the roll-cache key; an edit owes `make page-check` like a stylesheet edit. Docs, tests, the Makefile, config and `scripts/` never re-open it - **nor do comments, docstrings or formatting inside engine Python**. **`l7r/diagram/ci/` DOES re-open it since feature 178**: the coverage floor measures it (`source = ["l7r"]`), and a surface that owes 100% must not be able to skip the gate that enforces it - feature 177 met exactly that, `make done` answering "already verified" on a delta that rewrote four ci modules. The exclusion list is now DERIVED from the coverage configuration rather than kept by hand, so this follows `source` automatically. It does NOT re-open the paid route |
| `gate-stamp --fresh hooks` | the `hooks-test` phase | a change to any guard script, the Makefile, or the guard's or gate's Rust sources (464 T75; another crate's Rust moves nothing). The phase itself runs its suites in PARALLEL since feature 172 - measured on identical content, every suite forced stale: **194 s serial, 63 s parallel** |
| per-suite freshness | any of the 21 guard suites | **its DERIVED dependency set** (feature 172): its own guard and test, plus every shared helper reachable from them TRANSITIVELY, read from code rather than prose. A `gatecost.py` change re-runs 5 suites where it used to re-run all 21, and a make/rewrite change 6 - measured on real incremental runs; three of those five are the whole-tree suites, which re-run for any script change and always will. The escape family still reaches 17, because every guard reaches its escape - and that is what the parallelism is for |

Measured: **48 of 314 recorded `make done` runs short-circuited entirely**, at 0 s each.

## 2. Run less of what is left

| mechanism | effect |
|---|---|
| **the roll cache** (`pipeline/rollcache.py`) | a map roll is served from `.gencache` when nothing the roll executes changed - this is what turns the reference settlement from 29 s into a HIT |
| **tier selection / tree ignores** | `quick` skips the town and city trees, `tests/gate` and `tests/full` |
| **the INCREMENTAL GATE** (feature 207, GM 2026-09-07) | a plain `make done` that does run re-runs only the tests a change can reach and still judges 100% over the whole engine (but the record of feature 448, below): the last FULL green run's coverage is kept PER TEST and PER FIXTURE (coverage contexts, `--cov-context=test` + `l7r/diagram/ci/selection.py`), the planner (`ci/incremental.py`) selects every test whose own contexts or fixture closure executed a changed file (raw bytes, so a moved line re-measures), every test in a changed module and every new one, and the merge drops those tests' old contexts plus every changed file before the floors read the union. Falls back to a FULL run - which is what records the baseline - on: no baseline, a non-Python engine file, a non-module change under `tests/`, the tooling hash, an import-time line, or more than 60% selected. `INCREMENTAL=0` forces a full run. Measured on landing (specs/207 R8): a tools edit 32 s, a polder edit 219 s, a core-placer edit 595 s (every map re-rolls), a full run 664 s, against the old 589 s. The fast coverage core stays: Python 3.14's sys.monitoring core drops a line's event after its first hit and so loses contexts, and the plugin re-arms its events at every context switch (`selection.switch`) - the per-context lines then equal the C tracer's, which was pinned first and cost a full run 2.4x; measured, and a test proves both |
| **the shared differential runner** (`make diff-run`, feature 449 T161, the GM 2026-11-16) | a port's differential keeps each side's result under its own key - the old side's never moved by a fix, the new side's by the sources a case declares - and reruns only the sides whose key moved; `VERIFY=1` reruns every new side for the figures a plan cites, which `make decide` refuses uncited; `ALL=1 REASON="..."` recorded. Format and rules: [`diff-run.md`](../diff-run.md) |
| **`EXHAUSTIVE`** | sweeps run a documented subset by default and their full form only at the gate |
| **the Rust checks' kept results** (feature 449 T93, the GM 2026-11-11: "being able to reuse things which have already been compiled, and also the results of tests which have already run so that we don't have to run them again, is exactly what we should be doing") | `make rust-test`, `make static` and `make counters-inert` run a crate's test, cover, lint or dead only when its key moved - its sources, the crates it builds from, the workspace's manifests and what its `[package.metadata.l7r] reads` declares - and a test run whose binary is unchanged runs nothing; named crates are kept too. `rust` runs its own binary `l7r-rust` (core, tree, rustc), so an edit of another crate rebuilds nothing before the tests. Every crate fresh is `FRESH=1 REASON="..."` (recorded by `guard_log`) or `make done FULL=1`; `INCREMENTAL=0` and `FULL` no longer turn reuse off |
