# `rust/gate/` - the gate's own tools (feature 449 phase 2)

One binary, `l7r-gate`, called from the Makefile through `scripts/gates/l7r-gate.sh`, each subcommand ported from the Python piece it replaces (`specs/449-rust-codebase/tasks.md`, T062-T069). `make static` and `make rust-test` check it beside the other crates.

**The gate is a binary over crates** (T92, the GM 2026-11-11: an edit recompiles one crate and what depends on it, not 74,199 lines). `rust/gate` itself is the binary, `l7r_gate`: `src/lib.rs` dispatches each subcommand, `src/main.rs` prints the reply. The work is in `crates/<dir>/`, package `l7r_gate_<dir>`, each keeping the module paths it had in the one crate (`crate::record::owed`, `crate::checks::py_repr`): a crate's `lib.rs` re-exports what it reads of the crates below it under those names, so a moved file's paths still resolve. Each crate owes 100% of its own lines by its own tests (`make rust-test CRATE=rust/gate/crates/<dir>`), and its test helpers come from `core`'s `testkit` feature. A gate crate names another by `path` and an outside crate only as `{ workspace = true }` (`rust/Cargo.toml`), so one crate's build never rebuilds another's dependencies. A crate's `[dev-dependencies]` name `testkit` on every crate of its build that has the feature, itself included (`path = "."`), so a library is compiled with one feature set in every test and coverage build (451 T325); `checks`' test `guard_deps/feature_sets.rs` fails with the line to add. A crate that names itself is linted a third time, `cargo clippy --lib`, which reads no dev-dependency, so its lines compiled only with the feature off are still linted (`rustc.rs`, `names_itself`).

**The checks reuse a crate's last green result** (T93, the GM 2026-11-11). `make rust-test`, `make static` and `make counters-inert` run a crate's test, cover, lint or dead again only when its key moves: its sources, the crates it builds from by path, the workspace's manifests, and what its tests read of the tree at run time, which its `Cargo.toml` declares (`[package.metadata.l7r] reads = ["scripts/", ...]`, `"."` the whole tree). A test run whose key moved builds the test binary first and runs nothing when that binary already passed (`test` and `test-counters` share it); the owed crates' binaries then run directly, several crates at once (`rustc/side.rs`, T160). A crate whose sources name the tree (`CARGO_MANIFEST_DIR`, `top()`, `toplevel()`) with nothing declared is refused: declare what its tests read. Every crate fresh is `FRESH=1 REASON="<two words or more>"`, recorded, or `make done FULL=1`. The kept results live in the git directory every tree shares, `/diagram/.git/rust-checks/`.

**Reading the crates' rows in the develop branch layout** (feature 463, cut over 2026-12-02; `docs/process/worktrees.md`): a row written before
it says "the clone" for the coordinating session's tree, now `/diagram/.worktrees/coordinator`; "the clone's `.git`" or "its git
directory" for `/diagram/.git`, the common directory every tree under `/diagram/.worktrees/` shares; and "the mirror" for
`/diagram`, the one checkout, clean on `main`. A hand-in's commit is kept on its task branch (the `task_brief` crate's `builder_done.rs`); a done
ref a row names is the knob `hand-in-ref`'s `done-ref`, history since step 9's switch. A function or file name that keeps
the old word and a message quoted as it prints are 463 step 11's to reword.

Each crate's rows - its modules, commands and guards, one entry a line (468 T03) - are its own `crates/<crate>/CLAUDE.md`
(477 T110: this file, attached whole to every read under `rust/gate/`, had grown to 115,765 bytes). Note a new entry there;
a new crate gets its row below and its own file.

| crate (`crates/`) | look here when | builds on |
|---|---|---|
| [`core`](crates/core/CLAUDE.md) | the shared helpers under their old module names (`record::repo`, `record::args`, `cohort::git`, the logs, `spawn`, the `testkit` feature), `quoted.rs` | - |
| [`pool`](crates/pool/CLAUDE.md) | the pool walk and the pool index, `l7r-gate pool`, and its own program `l7r-pool` | - |
| [`tree`](crates/tree/CLAUDE.md) | the green-gate stamps (`stamp`), the delta (`delta`), `.git/verification-state.json` (`state`) | core |
| [`downloads`](crates/downloads/CLAUDE.md) | `record downloads`, `record access-tags`, the archive's inbox | core |
| [`checks`](crates/checks/CLAUDE.md) | `l7r-gate check <name>`: the text checks, the spec lint, the documents' and agent files' checks; the process checks asked by name | core, tree, downloads, registry, research, process_checks |
| [`process_checks`](crates/process_checks/CLAUDE.md) | the process checks (499 T91, out of `checks`): `check process-idents`, `process-coverage`, `process-self-assessment`, `decision-quiz` | core, tree, claims |
| [`plan`](crates/plan/CLAUDE.md) | `l7r-gate plan <verb>`: sections and blocks, what a plan owes, a verdict, the review bundle, the plan lint | core, tree |
| [`cohort`](crates/cohort/CLAUDE.md) | the landing cohort, `push-checks` and `push-gate`, `open-features` | core, tree, plan, reviews, research |
| [`author`](crates/author/CLAUDE.md) | the authoring tools: `l7r-gate claim`, `trial-start`, `trial-review`, `patch` | core |
| [`pages`](crates/pages/CLAUDE.md) | the page sessions' tools: `l7r-gate page-session` | core, reviews |
| [`diffrun`](crates/diffrun/CLAUDE.md) | `l7r-gate diff-run`: the shared differential runner | core |
| [`registry`](crates/registry/CLAUDE.md) | the map's vocabulary: the kinds and their modals | core, research |
| [`rustc`](crates/rustc/CLAUDE.md) | `l7r-gate rust lint|format|test|cover|...`, a tree's pre-warm | core, tree, rustc_base |
| [`rustc_base`](crates/rustc_base/CLAUDE.md) | what the lane reads of the Rust checks (501 T98): the crates' manifests and sources, the critical slot's mark | core |
| [`research`](crates/research/CLAUDE.md) | the research record's core | core |
| [`archive`](crates/archive/CLAUDE.md) | `record archive url|backfill|report|gm-copies` | core, research, downloads |
| [`owed`](crates/owed/CLAUDE.md) | `record record-owed`, `modal-owed`, `translation-owed`, `modal-triage` | core, research, registry |
| [`bundle`](crates/bundle/CLAUDE.md) | `record check-bundle`, `record modal-bundle` | core, owed, research, registry, pool |
| [`claims`](crates/claims/CLAUDE.md) | `l7r-gate claims <command>`: what is owed, a check's reply, the triage | core, tree, plan, owed, reviews |
| [`reviews`](crates/reviews/CLAUDE.md) | `reviews owed` | core, pool |
| [`wait_reply`](crates/wait_reply/CLAUDE.md) | `reviews wait-reply` and the saved close-out's dry run (501 T93, out of `reviews`) | core, reviews |
| [`trials`](crates/trials/CLAUDE.md) | `measure model-trial`, `subagent-cache`, `depiction-replay`, `popup-rounds`, `work-budget` | core, owed, pool, tree |
| [`measure`](crates/measure/CLAUDE.md) | `l7r-gate measure figures`, `gatecost`, `runstats`, `guard-log` ... | core, tree, cohort, trials, reviews, pool, measure_lane, measure_session, measure_time |
| [`measure_lane`](crates/measure_lane/CLAUDE.md) | the lane's and the pool's reports of `measure` (494 T35): `census`, `check-changes`, `cover-builds`, `fixup-*`, `holders`, `pool-count`, `tier-counts`, `tree-idle`, re-exported by `measure` | core, tree, measure_time |
| [`measure_session`](crates/measure_session/CLAUDE.md) | the sessions' and the reviews' reports of `measure` (494 T35): `event-log`, `reads`, `step-back`, the yields, `handover`, `guard-log`, re-exported by `measure` | core, tree, cohort, trials, reviews, measure_time |
| [`measure_time`](crates/measure_time/CLAUDE.md) | the time half of `measure` (477 T703): `task-time`, `where-time`, `feature-report`, `sampler` and the event lines they read, re-exported by `measure` | core, tree, trials, reviews |
| [`arbiter`](crates/arbiter/CLAUDE.md) | the round arbiter's rulings and tripwires | core, plan, cohort, owed, bundle, claims, reviews, pool |
| [`ci`](crates/ci/CLAUDE.md) | the route and a gated push's conditions, the switches, the push's credential | core, tree, arbiter |
| [`task_base`](crates/task_base/CLAUDE.md) | what every crate of the task gate reads (497 T92): git and file helpers, the repository root, the open tasks, a carried commit's rule | core |
| [`task_tree`](crates/task_tree/CLAUDE.md) | the builders' pool (497 T92): a tree taken, kept, released and listed, the done commits a handout builds on | core, reviews, task_base |
| [`task_tick`](crates/task_tick/CLAUDE.md) | the task gate (`l7r-gate tick`, the starts, the wording-only check) | core, plan, reviews, trials, claims, task_base |
| [`task_brief`](crates/task_brief/CLAUDE.md) | a builder's brief, the queue, the run list and the pool's hold, the hand-in's commit (`builder_done.rs`) | core, plan, reviews, task_base, task_tree |
| [`task_add`](crates/task_add/CLAUDE.md) | the filings: `make task-add`, `task-move`, `task-tag`, `task-withdraw` | core, plan, reviews, task_base, task_tree, task_tick, task_brief |
| [`task`](crates/task/CLAUDE.md) | the task gate's command line alone (`cli`, one arm a verb); what stood here is the five `task_*` crates (497 T92) | core, the five `task_*` |
| [`land_base`](crates/land_base/CLAUDE.md) | what every crate of the landing reads (497 T92): git in a tree and what stands unfinished there, the two branches, a filing's ids | core, ci, plan |
| [`land_carry`](crates/land_carry/CLAUDE.md) | a builder's commit carried, main taken into `staging`, a landed change taken back out | core, plan, reviews, claims, cohort, process_checks, land_base, task_base |
| [`land_filing`](crates/land_filing/CLAUDE.md) | the filings onto `staging` and `develop`, the crates' row index rolled | core, reviews, claims, cohort, checks, process_checks, arbiter, land_base, land_carry, task_base, task_tick |
| [`land_run`](crates/land_run/CLAUDE.md) | `l7r-gate land`: the landing itself, its first pass, its long runs, its push | core, reviews, claims, cohort, land_base, land_carry, land_filing, task_base, task_tree, task_tick |
| [`land_hand_in`](crates/land_hand_in/CLAUDE.md) | the hand-in, `make builder-done`'s, which asks the landing's first pass | core, plan, reviews, claims, cohort, checks, process_checks, arbiter, measure_time, land_base, land_carry, land_filing, land_run, task_base, task_tree, task_tick, task_brief, task_add |
| [`land`](crates/land/CLAUDE.md) | the landing's command line alone (`cli`, `verbs.rs`, the flow test's doors); what stood here is the five `land_*` crates (497 T92) | core, task_base, the five `land_*` |
| [`lane`](crates/lane/CLAUDE.md) | `l7r-gate lane`: the landing lane's command line, status segment, hold, a batch ended by hand, the flow test | the seven `lane_*`, core, land, land_run, reviews, task_base |
| [`lane_base`](crates/lane_base/CLAUDE.md) | what every lane crate reads (494 T35): the log, the locks, a batch's lines, a red's attribution | core, land_base, rustc_base, task_base |
| [`lane_dispatch`](crates/lane_dispatch/CLAUDE.md) | the agents the lane starts, the run list's picks, a repair's moot, the tier review's bundle | lane_base, core, process_checks, land_base, land_carry, reviews, wait_reply, task_base, task_tree, task_brief, task_add |
| [`lane_watch`](crates/lane_watch/CLAUDE.md) | the lane's wakes and its watchdog | lane_base, lane_dispatch, core, task_tree |
| [`lane_tier`](crates/lane_tier/CLAUDE.md) | the correctness tier's snapshot of `staging`, the branches' knobs | lane_base, lane_dispatch, core, land_base, land_carry, land_filing, land_hand_in, reviews, rustc_base, task_base, task_tree |
| [`lane_batch`](crates/lane_batch/CLAUDE.md) | the batch's run: gated, attributed, fixed up, landed (its step and snapshot batch `lane_snapshot`'s, 499 T99) | lane_base, lane_dispatch, lane_tier, core, land_base, land_carry, land_hand_in, land_run, reviews, task_base, task_tree, tree |
| [`lane_snapshot`](crates/lane_snapshot/CLAUDE.md) | the batch step, a resume and the develop-to-main tier's snapshot batch (499 T99, out of `lane_batch`) | lane_base, lane_batch, lane_dispatch, lane_tier, core, land_base, land_carry, land_run, reviews, rustc_base (`unit_tests_only`, the snapshot re-check's fold of a test into cover, 465 T23), task_base, task_tree |
| [`lane_runner`](crates/lane_runner/CLAUDE.md) | the two detached runners and their supervisor | lane_base, lane_batch, lane_snapshot, lane_dispatch, lane_tier, core, task_tree |
| [`uncited`](crates/uncited/CLAUDE.md) | `record uncited <command>` | core, research, archive, downloads |
| [`semantic`](crates/semantic/CLAUDE.md) | `record semantic build|find`, `record search` | core, research, archive |
| [`record`](crates/record/CLAUDE.md) | `record <verb>`'s dispatch | core, downloads, bundle, owed, trials, pages, research, registry, archive, uncited, semantic |

**One program per area beside it** (499 T38, the split 499 T31 measured): `programs/<area>/` (package `l7r_gate_program_<area>`, binary `l7r-gate-<area>`) holds an area's verbs - `checks`, `measure`, `reviews`, `task`, `land`, `lane` (`lane`, `lane-step`) and `rest` (every verb no other area takes) - built from that area's crates alone; `programs/common` (`l7r_gate_program`) is what they share: the command line, the task map's moved arguments, the close check, and `lane_ask`, a lane step asked of the lane program (`lane-step <step> <reply file>` through the launcher). `scripts/gates/l7r-gate.sh`'s `gate_program` hands a verb to its program (its arms are each program's `VERBS`, held equal by `src/tests.rs`), and the tool store keys each apart. The task and land programs hold no lane crate: their lane steps (499 T37's `LaneSteps`) are asked of the lane program (`programs/lane/src/lane_steps.rs`), and a landing, which runs under the lane's hold, is handed to it whole (`land-held`). `l7r-gate` stays the program over every crate: it answers every verb through the programs' dispatch with the lane in process, and is the runner's - a runner's start asks develop's shared build, so the guards that watch it and the shared builds know it by that name.

`src/lib.rs` (the binary's `cli`) is the one place that names every program. `programs/rest/src/layout.rs` is `l7r-gate layout <name>` (feature 463 T076): the guard's layout resolver (`l7r_base::layout`) asked by the shell scripts, one path for the tree the working directory stands in - its names and exit codes in that file's header.

`programs/rest/src/find.rs` is `l7r-gate find <reference>` (498 T02): the one lookup of a feature or a task by its number (`l7r_records::features::lookup`) asked by the shell scripts and the Makefile, `--paths` reading changed paths on stdin - its forms and exit codes in that file's header.

**Three crates beside it are not gate crates**; what each holds is a topic file in `guide/` (500 T53), and a further topic is a new
file there with its row here:

| part | look here when |
|---|---|
| [`guide/01-mode-a.md`](guide/01-mode-a.md) | the Mode A engine, `rust/mode_a/` (`l7r-mode-a`): its make targets, its port, the lockstep rule |
| [`guide/02-browser-embedder.md`](guide/02-browser-embedder.md) | `rust/browser/` (`l7r-browser`, headless Chromium) and `rust/embed/` (`l7r-embed`, the search's vectors) |
