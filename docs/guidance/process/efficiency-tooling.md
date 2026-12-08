# The efficiency tooling, in one picture

**Load this file when:** you need the full verification and iteration rules (`make quick`, `make done`, the closing step,
`make task-time`, work budgets, coverage), or why a make target, cache or refusal costs what it does.

Everything this repository does, at the tool level, to stop a session paying five minutes for an
answer worth four seconds. Written 2026-08-30 at the GM's request, because the machinery was spread
across `CLAUDE.md`'s guard table, [`iteration-loop.md`](iteration-loop.md) and
[`docs/guidance/engine/loop.md`](../engine/loop.md) and had never been laid out as one thing.

**The project goal it serves** (GM 2026-08-25, constitution v2.3.0): *"iterations are expensive in
terms of wall clock time. And if me asking for a simple change results in half an hour of work being
done when it should have only taken five minutes, then that limits the number of changes that I can
make in a single day."* A transcript profile put **78% of wall time in model turn latency**, not tool
execution - so the number of sequential turns is the cost, not the speed of any one command.

**And several sessions at once** (GM 2026-09-07): *"I would like to get our tooling back to the point where multiple
sessions can simply be doing their work and rely on make done running in a reasonably short period of time and without
consuming so many resources that it will overload the available RAM and CPU and other shared resources."* Gate memory,
gate time and cross-session interference are first-class goals when proposing work, argued with measurements, not
impressions (`l7r-gate lock` is the host-wide gate lock).

## 0. The cost ladder everything else protects

| target | what it runs | measured 2026-08-30 |
|---|---|---|
| `make quick` | lint, types, and every test that does not roll a map | **4.1 s** warm / 25.3 s cold |
| `make _reference` (internal) | one seed of the reference hamlet, and nothing else | **29 s**, or ~0 on a roll-cache hit |
| `make done` | lint/format/types, THEN reference, then hooks + the suite (feature 168: the static phases run first, so a break ruff cannot fix is reported before a map is rolled) | **median 156 s** over the last 20 green runs |
| `make done FULL=1` | + every pool map + the seeds 41-44 ratchet | minutes; prompts, and cancels by default |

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
| **the shared differential runner** (`make diff-run`, feature 449 T161, the GM 2026-11-16) | a port's differential keeps each side's result under its own key - the old side's never moved by a fix, the new side's by the sources a case declares - and reruns only the sides whose key moved; `VERIFY=1` reruns every new side for the figures a plan cites, which `make decide` refuses uncited; `ALL=1 REASON="..."` recorded. Format and rules: [`diff-run.md`](diff-run.md) |
| **`EXHAUSTIVE`** | sweeps run a documented subset by default and their full form only at the gate |
| **the Rust checks' kept results** (feature 449 T93, the GM 2026-11-11: "being able to reuse things which have already been compiled, and also the results of tests which have already run so that we don't have to run them again, is exactly what we should be doing") | `make rust-test`, `make static` and `make counters-inert` run a crate's test, cover, lint or dead only when its key moved - its sources, the crates it builds from, the workspace's manifests and what its `[package.metadata.l7r] reads` declares - and a test run whose binary is unchanged runs nothing; named crates are kept too. `rust` runs its own binary `l7r-rust` (core, tree, rustc), so an edit of another crate rebuilds nothing before the tests. Every crate fresh is `FRESH=1 REASON="..."` (recorded by `guard_log`) or `make done FULL=1`; `INCREMENTAL=0` and `FULL` no longer turn reuse off |

## 3. The command is refused, corrected, or answered before it runs

The `PreToolUse` guards, most of them about efficiency. **The rule is
that a refusal is the LAST resort**, because a refusal costs a model round trip - the exact thing it
is trying to save. The ladder: REWRITE where the guard already knows the compliant command; TEACH FOR
FREE where a block cannot be avoided but the lesson can arrive earlier; refuse only where the action
is destructive or the refusal is itself the content.

| guard | the degenerate case it exists for | what it does now |
|---|---|---|
| **`measure-hooks`** | *"rerunning five minutes of tests after many small quick changes"* | counts expensive runs (`make done FULL=1`; `make test-full` left with pytest, feature 449 T213) since the last thing that made the numbers stale - an **engine edit** or a **commit**. A *test* edit deliberately does NOT reset it. Blocks the **second**; the **first** carries the batching reminder for free. Escape `MEASURE_OK` |
| **`gate-hooks`** | `quick` and `done` chained, the cheap run repeated inside the expensive one | `quick` + `done` in one command are **combined**, not refused (its `-k` subset block left with pytest, feature 449 T213). Escape `GATE_OK` |
| **`batching-hooks`** | many single-call turns - the dominant cost | a rolling window: 3 of the last 6 turns each a single quick read-only call blocks the next recon-shaped one. **Warns one turn early**, free - and since feature 249 the notice speaks on ANY single-call turn at one below the bar, a folded or backgrounded command included, because the window counts round trips whatever their shape and a notice that carried the block's shape test stayed silent on exactly the folded recon the playbook asks for. Since 2026-09-26 it speaks on every such turn AT OR ABOVE one below the bar and says a folded command still counts: at exactly one below, a session that heeded it by folding stayed loaded, heard nothing more, and was refused cold on a later bare read (29 of the 42 blocks since 249 that the transcripts hold came 3+ turns after the last notice). And since the GM's option A the same day, only a BARE single read fills the window at all: a folded, heredoc or test-run command has already batched, and a run of them is usually a dependent chain no message could merge - 71% of the turns before those blocks were folded single commands, and after a block sessions mostly sent another. The bar re-arms higher after each firing and decays back |
| **`make-only-hooks`** | reaching an expensive path around `make`, where the cheap question cannot be asked first | refuses an engine entry point, a bare cargo or binary and a foreign makefile and NAMES the target; **rewrites** an engine entry point a one-line `$(RUN).<module>` recipe wraps into that target, the table derived from the Makefile at hook time (feature 212); its pytest branch (a targeted run rewritten into `make test-file`) left with pytest (feature 449 T213) |
| **`no-poll-hooks`** | burning wall clock watching a job the harness will notify you about | refuses a busy-wait; **corrects** a self-matching `pgrep` to the bracket form; **permits** a backgrounded loop whose condition reads a FILE (the `setsid --fork` shape). Escape `POLL_OK` - which permits the WAIT and nothing else: an escaped command's self-matching `pgrep` is still bracketed (GM 2026-09-08, after an escaped waiter looped for hours on a finished gate) |
| **`pair-hooks`** | the independent review running AFTER the gate, adding its whole runtime to the wall clock - and running AT ALL when nothing about a settlement's layout moved (feature 231) | since feature 383 the gate **runs as typed** and asks no review lookup: a review comes due at the feature's hourly checkpoint (`make tick`'s hold) or at the landing, and `make verify` writes the snapshot and one prompt per owed unit (features 212 and 231 rewrote the gate into `make verify` and held the turn's end; both retired). A review dispatch still asks `scripts/reviews/review_owed.py`, now one batched read of the base. Escape a dispatch's `PAIR_OK` |

| **`shell-check-hooks`** (feature 236) | a command that cannot work being sent anyway: the failure costs the command, a model turn reading it, and a second attempt | refuses BEFORE the command runs, with the parser's own message, on four rules that each record separately - it does not PARSE (`bash -O extglob -n`, the options the tool's own shell can enable, because plain `bash -n` refuses work the tool runs); a backtick span bash would EXECUTE, which no parse can see because it is valid syntax; a `git commit -m` with a double quote, a newline or a second `-m`, naming `git commit -F - <<'EOF'`; and a co-author trailer addressed to anything but ours. Measured on 238 real commands: 2 parse refusals, both of which had also failed at run time, 0 false positives. Escape `SHELL_CHECK_OK` |

| **`review-round-hooks`** (feature 249, GM 2026-09-14) | a `spec-fidelity` round after the first re-reading the whole spec - two rounds of one small amendment read every file end to end and were over half of an eleven-minute change, with the contract already saying "only rereviewing the new stuff" | **rewrites** a spec-review dispatch (MODE 2/3; a plan review or an exception check passes untouched) for a feature it has seen before: the previous round's verdict verbatim from the session's own subagent transcript and the diff of the feature directory since that dispatch are PREPENDED to the session's prompt with the MODE 3 instruction, so the reviewer reads those and grep hits only, whatever the session wrote. The first dispatch snapshots silently. Escape `REVIEW_ROUND_OK="<reason>"` for a deliberate full re-read |
| **`make agent-census`** (feature 251, GM 2026-09-19) | nobody knew which subagent check the tokens went to - the tiering question was being argued from intuition | reads every subagent transcript: runs, turns, input, output, thinking and the model each run ACTUALLY used, per agent type; usage folded per message id at its maximum (a transcript repeats a message per content block). First finding: input is 75-90% of a check's cost, and the largest consumer is the ad-hoc `general-purpose` agent - 72 runs dispatched with no model, 62 of them on Fable |
| **`make quote-verbatim` / `record-prepass` / `size-table`** (feature 251) | the mechanical first step of three checks done by a model turn by turn - and done WORSE: a model reads tokens, not characters | three scripts run BEFORE `quote-check`, `record-format` and `size-audit`, their output named in the agent's prompt. On its first slice the verbatim script found two character differences a recorded Opus run had missed and showed one of that run's DIFFERS to be false (the live page carries the quoted characters) |
| **the batching line in seven agent contracts; `make source-pages`** (feature 255, GM 2026-09-19) | a check's cost is its turns times its context (251 R9), and six tooling candidates claimed to cut one or the other | each candidate re-run on RECORDED cases and kept only if it hit every recorded finding for less. ONE stood: "send the reads, greps and fetches you already know you need in ONE message" - a later review round in a third fewer turns and a quarter less weight, nothing missed. Every candidate that cut what a check READS (registry entries handed to `source-applicability`, scoped text for `record-format` and `quote-check`, `review-facts` and a shorter contract for `settlement-review`) LOST recorded findings and was reverted: what a judging agent reads on its way to a finding is part of how it finds it. `make source-pages` saves a page's full text where a fetch gives an extract - with it `source-reader` missed nothing and corrected a recorded false CONTRADICTED, at a quarter more weight, so it was put to the GM, who adopted it (2026-09-19): the session runs it BEFORE `source-reader` and the agent greps the saved pages. The fixed context measured: the project `CLAUDE.md` is 5.0 k tokens of every subagent's first turn and the memory index 6.7 k; the appended system prompt does not reach a subagent (`specs/255-cheaper-checks-by-tooling/research.md`). **The FINDING in this row stands; its CRITERION is no longer the bar.** "Hit every recorded finding" assumes two runs of one check agree, and feature 260 measured that they do not - three runs of `record-format` on one entry agree on eight terms and differ in the tail, in every condition. A scoping change is judged now by whether every candidate `make record-prepass` raised was ruled on in both conditions (`docs/guidance/research/research-record-rules.md`, "What proves a cheaper check is still a good check") |
| **`omitClaudeMd: true` in every defined agent** (feature 256, GM 2026-09-19) | every subagent was handed the root `CLAUDE.md`, the nested ones its reading pulled in and the session's memory index on its first turn and re-read them on every turn after - 47-67 k tokens of fixed context, most of it written for a session and not for a check | one frontmatter line per agent file, after each rule a check leaned on was MOVED into its contract (a rule-by-agent table over all three files). Proven on recorded findings with the agent dispatched as a real subagent: nothing missed on three cases, the first turn down from 55-63 k tokens to 8-12 k, the weight down a quarter. An ad-hoc agent keeps the files. Eight more agents were then paired (ten of twelve in all), each reply scored finding by finding by an independent reader: BOTH legs of most pairs caught what the other missed - a single run of a judging agent is not a stable oracle - and two losses were one-sided: `entry-drift`, repaired by moving the research doctrine's point into its contract (re-run DRIFTED), and `spec-fidelity`, not settled, which keeps the files - the session measured that and recommended it, the GM approved - until a three-samples-a-leg run can tell the field from variance. The tier test enforces the field on every other agent file (`specs/256-defined-subagents-without-claude-md/research.md`) |

**Two static checks joined the CHEAP phases in the same feature**, on the same reasoning one rung
down: `l7r-gate check house-style-delta` is a `make quick` phase (a British spelling in the delta or
in an untracked file, which is where they were arriving once the corrector only saw `Edit`), and
`l7r-gate check spec-lint` runs in `static` and at push (a measured figure with no research pointer, a
withdrawn figure still standing, an orphaned `FR-`/`SC-`, a stale task list). Both are cents against
the thing they save: twenty `spec-fidelity` rounds over two features cost 91 minutes, and at least
eight of those findings were mechanical.

**Every guard's ESCAPE is an invocation too, since feature 169.** Every token matched in a COMMAND goes through
the escape rule (`hm_escape.py escape <TOKEN>` then; the guard's `shared::escape` since feature 449); before that they were bare substring tests, so a grep for a token or a
commit message quoting it escaped the guard - and, in `measure` and `gate`, also reset the state that
decides whether the NEXT expensive command is refused. `main-tree-hooks` joined the roster in the same
feature: a bare `cd` into the mirror root (`/diagram`, the one checkout) followed by a write or a commit, which none of the three
existing main-write guards could see because none of them sees a `git commit`. **Feature 204
(2026-09-07) turned it from a refusal into a REWRITE**: it judges where a write LANDS (`hm_tree.py` then, the guard's `shared::tree` since feature 449,
the command's own cds, variables and subshells walked from the payload's cwd) and moves one that would
land in main to the session's clone (since feature 463, the coordinator's tree `/diagram/.worktrees/coordinator`) with `additionalContext`, because its own firing log showed 173
refusals in a week of which 2 were the shape it was built for. The same feature made EVERY guard's
firing record carry the session name (resolved at firing time), the cwd, the tool and the full command,
and added `make guard-log` to list them.

The others (`discard`, `guard-file`, `repo-safety`, `source-block`, `readme`, `clone-sync`,
`no-branch`) are protective rather than economic and stay refusals by design; the reason for each is
in `specs/164-guards-that-correct/research.md` R3.

## 4. The Makefile's own refusals

Different in kind: each asks for a DECISION, which no substitution can supply.

| refusal | what it wants |
|---|---|
| **the reference settlement gates everything expensive** | `test`, `done` and `maps` roll Inashiro FIRST and stop there if it is red. Escape `REF_OK`, which demands a written reason |
| **`make maps` picks its own scope** (the Python one retired with its engine, feature 444 T39; rebuilt over the Rust sweeps by 449 T252, `rust/gate/crates/pool/src/maps.rs`) | after a failed run (or none), each tier's reference map alone - Inashiro, county-magistracy-example - stopping at the first problem, widening once clean; after a clean one, every tier whole (the Mode A crate's tests and pool sweep, the pool hamlets and the cohort), every failure reported. `SCOPE=reference|all`, `TIER=` |
| **`FULL=1` prompts and defaults to CANCEL** | a written justification, logged with the date, target and commit |
| **the switches** (`claims-*` / `port-*`) | a `REASON=`, committed |
| **the CodeBuild dispatcher** | five conditions before any paid run: an engine delta, a complete feature, a green local check, no existing verified record, and the spend breaker up |

`research.md` R6 of feature 164 enumerates all ten and finds exactly one convertible - the number
claim, fixed in feature 165.

## 5. Take the cost off the critical path

- **Background the final gate and never poll it**; act on the completion notification. Detach a long
  run with `setsid --fork` (plain `setsid` does not fork when it is not a process-group leader, so
  the run stays a child of the tool call and dies with it).
- **`make verify`** names the review checks the delta owes (feature 294: their OCCASIONS, never a moved
  manifest), writes one prompt per owed unit with its snapshot, and starts the gate in the background; the
  units are dispatched once it is green (`docs/guidance/process/reviews.md`).
- **Idle tests**: after 60-120 minutes of idle time (staggered per session, restarted on a laptop
  resume), the session's tree runs the whole gate detached and the verdict opens the next prompt. Once per
  idle, never on unchanged content, aborted the moment a prompt arrives.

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
- **Foreground-regenerate ONLY the motivating map - never a pre-gate pool sweep.** The gate verifies the pool itself, and render-sync regenerates main's renders from main's own tip, so a worktree's own `pipeline/regen.py pool/*/*/*.gen.py` before `make done` is pure waste (evidence in [`iteration-loop.md`](iteration-loop.md)).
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

The machinery in one picture, with the GM's rulings and the measurements: `docs/guidance/process/efficiency-tooling.md`.

- Everything runs through `make`; the hooks refuse or rewrite anything else. The ladder in the skill:
  `make quick` while iterating (testmon selects by change; `ALL=1` runs every quick test), `make done`
  once at the end (the whole gate: lint, the static checks, the pool roll, 100% coverage - but `docs/settings/coverage-exempt.json`, feature 448 - over the
  whole engine), `make done FULL=1` (prompts; adds the perf bookends). What each costs is asked of
  the record (`make audit`, `l7r-gate measure gatecost <target>`), never written here.
- `make done` reports every failure together: fix them all, re-run once. Background the final gate
  and act on its notification; never poll.
- **Speed work may ALWAYS change maps** (the GM, 2026-10-18: *"anytime we are trying to make things faster, it's always okay
  for maps to change, so long as the changes don't violate our research findings"*; earlier 2026-09-30, feature 297). A faster
  placer that decides differently is held to the rules and the research claims - the cohort, the landing cohort, the gate,
  impl-drift on the code it touched - rather than to identical output; an equivalence test is needed only where an answer is
  kept on purpose.
- **No port or change is held to its bytes** (the GM, 2026-11-18, feature 449 T180, constitution XIII "A differing output is
  not a regression"). After a round-arbiter ruling held a port's diagnostics to PIL's exact pixels on formats nobody passes:
  *"And whyyyyy did the arbitur rule that things must match exactly when I keep saying they don't have to so long as everything
  works?!?!"*, and *"we should definitely amend our project guidelines and speckit constitution and whatever else we need to
  update to clarify this and remove any references to things needing to be bitwise identical or anything like that as an
  exactness standard"*. His rule, for every port and every change, not maps alone: an output may differ from what it replaces -
  bytes, pixels, wording, order, format - so long as everything works: its tests pass, it does its job for its callers, its
  research claims hold. Two things are owed, neither an exactness standard: a drawn output must pass its checks and hold its
  research claims (nothing about its bytes, pixels or positions must match), and a ported check must still do its job - its red
  fixtures still fail and the sheets it passed still pass; a check fixed on purpose (Principle XIV) changes as fixed. A
  differential (`make diff-run`, `docs/guidance/process/diff-run.md`) shows what moved, a signal to read, never a bar; a lockstep test may show
  two copies agree, but their agreement in bytes is not what is required. Not this standard, and kept: reproducibility (the
  same code and seed give the same map - the generators' determinism, the cache audit, `make counters-inert`), integrity (a
  hash naming a file's content), and the research rules (a quotation verbatim from its source).
- Python: ruff, ruff format, pyrefly, and 100% coverage owed by everything the day it lands (but the engine code the Rust port replaces, `docs/settings/coverage-exempt.json`, feature 448), held as a
  floor on the gate (never `fail_under` in `pyproject.toml`). An inner function that is hard to test
  is lifted to module level and tested with plain inputs; dropping the test is not an option. A
  Python file past 1,000 raw lines fails the gate.
- An overlap check against the features already on the map builds an index once
  (`settlement/_geom/indexes.py`) and asks it per candidate; a plan that adds one says how it is
  indexed.
- Edit with `Edit`, not heredoc'd Python; a mechanical sweep uses `scripts/gates/l7r-gate.sh patch <file>`.
- A potentially large file is edited through tooling, never opened and edited by hand (feature 376, GM 2026-10-10: *"any
  time we have a process that requires editing a potentially large file, then we should use tooling to edit the file"*),
  as `make tick` edits `tasks.md`: the research claims sheet through `make research-claim` / `research-claims`. A new
  process that needs one gets its make target with it.
  Foreground-regenerate only the motivating map. Read derived data from the recorded manifest, not by
  re-running the generator.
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
  budget derived on paper (`.specify/templates/derivation.md`, judged by the `work-budget` agent; `docs/guidance/process/work-budget-rubric.md`); a
  first budget needs its SOUND, a change the GM's words (`make budget-change`) - but a budget is an estimate (444 FR-022, the GM
  2026-11-03: "even twice as high"): a stage lands at up to 2x it on the audit's LEEWAY, work the derivation missed raises it on a
  SOUND re-derivation (`RAISE=1`; past 2x its first, two independent SOUNDs; past 10x, his words), and growth gets no leeway; an accepted stage is held at the push.
- Python: none is left - ruff, `pyproject.toml` and the lockfiles went with the last of it (feature 449 T158); the Python unit tests, their planner, the coverage floor over Python and the Python-only static checks were deleted (feature 449 FR-001b, the GM 2026-11-10: "Yes delete everything except that group, please."), the tests readable at the tag `python-tests-before-removal`. New Rust code owes 100% line coverage from its own tests.
