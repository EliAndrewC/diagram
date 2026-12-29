# `rust/gate/` - the tools behind `make`

<!-- PROCESS: CRATE_SPLIT_BY_ITS_USERS.program_per_area -->
One program, `l7r-gate`, answers every verb. The Makefile calls it through `scripts/gates/l7r-gate.sh`. The work is in
`crates/<name>/`, package `l7r_gate_<name>`; `src/lib.rs` here only joins them.

**To find a make target's code**: its recipe in the Makefile names a verb (`l7r-gate.sh check md-size`), `gate_program` in that script the
area that answers it, and the `dispatch` of `programs/<area>/src/lib.rs` the crate. `programs/rest/` takes every verb no other area does,
among them `layout` and `find`, which the shell scripts ask where a tree or a feature stands. `rust`, `building-maps`, `browser`, `embed` and
`hamlet` are programs of their own; `hamlet`, which `make hamlet`, `seeds` and `cohort` run, is `rust/phases/`'s.

## The crates

Each has its own `CLAUDE.md`, which says which of its files to open. What a crate builds on is in its `Cargo.toml`.

**Shared by the rest**

| crate | open it for |
|---|---|
| [`core`](crates/core/CLAUDE.md) | the helpers every crate reads, and the tests' helpers (the `testkit` feature) |
| [`comments`](crates/comments/CLAUDE.md) | a file's comments read, a change that is comments alone, the files citing a process decision, a file's tests |
| [`memory`](crates/memory/CLAUDE.md) | the container's memory limit, the slots and tokens it leaves, and the memory in use |
| [`tree`](crates/tree/CLAUDE.md) | what a check reads of the tree: the green stamps, the delta, the verification state, the host-wide lock |
| [`pool`](crates/pool/CLAUDE.md) | the walk over the pool of maps and its index; its own program, `l7r-pool` |

**Checks**

| crate | open it for |
|---|---|
| [`checks`](crates/checks/CLAUDE.md) | `l7r-gate check <name>`: text, documents, agent files, the spec lint |
| [`process_checks`](crates/process_checks/CLAUDE.md) | the process decisions' checks: idents, coverage, self-assessment, the quiz |
| [`rustc`](crates/rustc/CLAUDE.md) | `make rust-test`, `lint-fix`, `format`, coverage, build slots; its own program, `l7r-rust` |
| [`rustc_base`](crates/rustc_base/CLAUDE.md) | what both the Rust checks and the lane read: a crate's manifest and sources, the critical build's mark |
| [`claims`](crates/claims/CLAUDE.md) | the research claims in the code: what is owed a check, the bundles, the replies |
| [`process_claims`](crates/process_claims/CLAUDE.md) | the claims of process decisions, `PROCESS:` comments, and what both kinds of claim share |

**Plans, tasks and reviews**

| crate | open it for |
|---|---|
| [`plan`](crates/plan/CLAUDE.md) | a plan's sections, what review it owes, a verdict, the plan lint |
| [`plan_procedure`](crates/plan_procedure/CLAUDE.md) | `make procedure-close`, `procedure-take`, `procedure-sort`, `procedure-apply`; the `l7r-gate plan` command line, above `plan`'s |
| [`reviews`](crates/reviews/CLAUDE.md) | the tier review, the GM-review queue, why a feature may not close; what the two crates below read |
| [`checkpoint`](crates/checkpoint/CLAUDE.md) | the hourly checkpoint, and the clock of a feature's own time |
| [`review_ledger`](crates/review_ledger/CLAUDE.md) | the review ledger, a pass's row, the census and the reviewers' calibration |
| [`review_worlds`](crates/review_worlds/CLAUDE.md) | the scratch worlds the tests of those three stand in |
| [`wait_reply`](crates/wait_reply/CLAUDE.md) | `make wait-reply`, and the saved close-out's dry run |
| [`arbiter`](crates/arbiter/CLAUDE.md) | the round arbiter's rulings and tripwires |
| [`spec_files`](crates/spec_files/CLAUDE.md) | a feature's findings, the old values left in its spec, `make lines` and `append` |
| [`round_marks`](crates/round_marks/CLAUDE.md) | what each round of any review found, and whether an earlier round had it |
| [`task`](crates/task/CLAUDE.md) | the task gate's command line alone; the work is the five below |
| [`task_base`](crates/task_base/CLAUDE.md) | what those five read: git and file helpers, the open tasks |
| [`task_tree`](crates/task_tree/CLAUDE.md) | the builders' trees: `make builder-tree`, `builder-trees`, `builder-tree-release` |
| [`task_brief`](crates/task_brief/CLAUDE.md) | `make builder-brief`, `builder-next`, `pool-run`: a brief, the queue, the run list; the hand-in's commit |
| [`task_tick`](crates/task_tick/CLAUDE.md) | `make task-start`, `set-down`, `tick`; the wording-only check |
| [`task_add`](crates/task_add/CLAUDE.md) | `make task-add`, `task-move`, `task-tag`, `task-withdraw` |
| [`author`](crates/author/CLAUDE.md) | `make claim` (a feature's number), the anchored-edit patch |

**Landing**

| crate | open it for |
|---|---|
| [`land`](crates/land/CLAUDE.md) | the landing's command line alone; the work is the five below |
| [`land_base`](crates/land_base/CLAUDE.md) | what those five read: git in a tree, the two branches, duplicate task ids |
| [`land_hand_in`](crates/land_hand_in/CLAUDE.md) | `make builder-done` |
| [`land_carry`](crates/land_carry/CLAUDE.md) | a commit carried onto another branch, its conflicts resolved; a landed change taken back out |
| [`land_filing`](crates/land_filing/CLAUDE.md) | `make file-staged`, `tick`, `file-pages` and the other filings onto `staging` and `develop` |
| [`land_run`](crates/land_run/CLAUDE.md) | `make land`: its first pass, its long runs, its push |
| [`cohort`](crates/cohort/CLAUDE.md) | the push's checks and gates, the landing cohort, `open-features` |
| [`ci`](crates/ci/CLAUDE.md) | the push's route and conditions, the push's credential (the three switches are the project's: `rust/maps/checks/src/switches.rs`; the tiers' knobs `rust/guard/shared/lane/src/tiers.rs`, their reading `rust/guard/shared/lane_facts/src/knobs.rs`) |

**The landing lane**

| crate | open it for |
|---|---|
| [`lane`](crates/lane/CLAUDE.md) | `l7r-gate lane`'s command line, the status segment, a hold |
| [`lane_flow`](crates/lane_flow/CLAUDE.md) | the flow test: the lane's real steps on a scratch repository |
| [`lane_base`](crates/lane_base/CLAUDE.md) | what the six below read: the log, the locks, a red's attribution |
| [`lane_dispatch`](crates/lane_dispatch/CLAUDE.md) | the agents the lane starts, the run list's picks, the tier review's bundle |
| [`lane_watch`](crates/lane_watch/CLAUDE.md) | `make lane-wait` and the coordinator's watchdog |
| [`lane_tier`](crates/lane_tier/CLAUDE.md) | the correctness tier: a snapshot of `staging` checked, `develop` moved to it |
| [`lane_batch`](crates/lane_batch/CLAUDE.md) | a batch run, attributed, fixed up and landed |
| [`lane_snapshot`](crates/lane_snapshot/CLAUDE.md) | the batch step, a resumed batch, the develop-to-main snapshot batch |
| [`lane_runner`](crates/lane_runner/CLAUDE.md) | the detached runners and their supervisor |

**Measurements**

| crate | open it for |
|---|---|
| [`measure`](crates/measure/CLAUDE.md) | `l7r-gate measure <verb>`'s command line, and the reports the six below do not hold |
| [`pace`](crates/pace/CLAUDE.md) | the four-hourly look at finished tasks, by which a slowdown of the builders is caught |
| [`measure_where`](crates/measure_where/CLAUDE.md) | where a feature's time went; the event lines; what the reports of time share |
| [`measure_time`](crates/measure_time/CLAUDE.md) | where a task's time went |
| [`measure_usage`](crates/measure_usage/CLAUDE.md) | the log of each finished task's tokens, and its report |
| [`measure_sampler`](crates/measure_sampler/CLAUDE.md) | the memory and load sampler, and its steps of the builder count |
| [`measure_lane`](crates/measure_lane/CLAUDE.md) | the lane's, the builder trees' and the build slots' reports |
| [`measure_session`](crates/measure_session/CLAUDE.md) | the sessions', the hooks' and the reviews' reports |
| [`split`](crates/split/CLAUDE.md) | `make split-count`: which files are the factory's, the map project's and the project settings, and what ties the two (F532) |
| [`places`](crates/places/CLAUDE.md) | the turns that heavy commands take on the machine |
| [`trials`](crates/trials/CLAUDE.md) | model trials, trials of settings, what subagents cost |
| [`diffrun`](crates/diffrun/CLAUDE.md) | `make diff-run`, two programs compared case by case |

**The research record and the map pop-ups**

| crate | open it for |
|---|---|
| [`record`](crates/record/CLAUDE.md) | `l7r-gate record <verb>`'s dispatch, and its small verbs; `rust/maps/commands` starts it |
| [`research`](crates/research/CLAUDE.md) | the record's core: its pages and sources read |
| [`registry`](crates/registry/CLAUDE.md) | the kinds of thing a map draws, and each one's pop-up |
| [`owed`](crates/owed/CLAUDE.md) | what record checks a change owes |
| [`bundle`](crates/bundle/CLAUDE.md) | the bundles the record's and pop-ups' check agents read |
| [`pages`](crates/pages/CLAUDE.md) | the page sessions' tools |
| [`archive`](crates/archive/CLAUDE.md) | the archive of cited sources |
| [`downloads`](crates/downloads/CLAUDE.md) | the download list and the access tags |
| [`uncited`](crates/uncited/CLAUDE.md) | the archived pages no entry cites |
| [`semantic`](crates/semantic/CLAUDE.md) | the research search |

## Before you change something here

- **A new verb** goes in its area's program: its `VERBS`, its `dispatch` arm, and the same word in `gate_program` of
  `scripts/gates/l7r-gate.sh` (`src/tests.rs` holds the two equal).
- **The task and land programs hold no lane crate**, so an edit of the lane does not rebuild them: a step they need of the lane is asked
  of the lane program (`programs/common/src/lane_ask.rs`).
- **A crate names another by `path`**, an outside one only as `{ workspace = true }`, and in `[dev-dependencies]` names `testkit` on every
  crate of its build that has it, itself included (`path = "."`). `checks`' `guard_deps/feature_sets.rs` fails with the line to add.
- **Each crate owes 100% of its own lines by its own tests.** `make rust-test CRATE=rust/gate/crates/<name>` runs them; the landing measures
  the coverage.
- **A test that reads the tree declares what it reads** in its crate's `Cargo.toml` (`[package.metadata.l7r] reads`), or `make rust-test`
  refuses it.
- **A check whose inputs have not moved is not run again**: its last green result stands, kept in `/diagram/.git/rust-checks/`.
  `FRESH=1 REASON="<why>"` on `make rust-test` or `make static` runs it all.
<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.what_and_when_to_open, FOLDER_GUIDE_IS_AN_INDEX.module_explains_itself -->
- **How a module works, and why, is the comment at the top of its own file.** A crate's `CLAUDE.md` gets one line for a new module, not the
  account of it.

**Old words in comments** (before 2026-12-02): "the clone" is the coordinating session's tree, now `/diagram/.worktrees/coordinator`; "the
clone's `.git`" is `/diagram/.git`, shared by every tree; "the mirror" is `/diagram`.
