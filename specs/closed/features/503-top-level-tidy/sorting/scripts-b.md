# The scripts review, second half: gates, measure, pages, reviews (T24, FR-013)

Load this file when: you are building T60, T61, T92 or the change of `scripts/CLAUDE.md`, or checking a verdict on a file of
`scripts/gates/`, `scripts/measure/`, `scripts/pages/` or `scripts/reviews/`. The other folders are T23's, in `scripts-a.md`.

**Result, 2026-12-22, at develop 8d296f238b: 21 files - 14 needed, 1 misplaced, 6 dead.** The dead: `closing-checks.sh`,
`one-gate.sh`, `closed-before-375.txt`, `inline-census.sh`, `pull-queue.sh`, `layout_carry.sh`. The misplaced one is `callgrind.sh`.

- **For T59: nothing.** Each dead file is named by a test, a target or code.
- **For T60**: `one-gate.sh`, `inline-census.sh`, `pull-queue.sh`, `layout_carry.sh`, and the move of `callgrind.sh`. `scripts/measure/`
  and `scripts/reviews/` are then empty and go.
- **For T61**: `closed-before-375.txt`, as already ruled.
- **For T92**: `closing-checks.sh`. A guard, a gate command and several documents are built around it, so it is a task of its own.

**How each was looked at.** Callers by path and by name: `git grep -F` over the tree without `specs/` and `docs/records/`. By a name put
together from pieces: the push runs `scripts/gates/$g.sh` over a list (`sync-with-main.sh`, "SIDE BY SIDE"), and the landing's first pass
joins its four names to a folder (`land_run/src/cheap.rs`, `GATES`). By folder walk: `core/src/measure/tool_inventory.rs` lists every `.sh`
of `scripts/gates/`, to ask that each records its runs; that is no use of any of them. When each last ran: `/diagram/.git/tool-usage.jsonl`
(from 2026-10-20), the event logs in `/diagram/.git/l7r-events/`, and this machine's transcripts (from 2026-12-12). The first also counts
runs the test suites make, so its dates alone prove no use. Why each was written: `git log --follow` and the file's header.

Rust paths below are under `rust/gate/crates/` unless they say otherwise.

## `scripts/gates/`

| file | what calls it | what it serves, and is that wanted | verdict |
|---|---|---|---|
| `claims-gate.sh` | the push (`sync-with-main.sh`), the first pass (`land_run/src/cheap.rs`), its suite | no research claim lands unchecked (RESEARCH_CLAIMS_CHECKED); wanted, though the `claims` switch stands at `report` | needed |
| `closed-before-375.txt` | read by `reviews/src/reviews/closing.rs`, written by `cohort/src/close_check.rs` | lets off the features closed before the closing report existed (FEATURE_CLOSES_WITH_REPORT); a one-time list | **dead** once 498 T13 lands: T61. That task was open on 2026-12-22 |
| `closing-checks.sh` | `make closing-checks`, by hand only; its suite; a test of the landing (`land_run/src/tests/bundle.rs`) | a builder's own full checks before its task closed (451 T55); replaced by the two tiers of checking | **dead**, see below: T92 |
| `cohort-gate.sh` | the push, on the gated route only; its suite | engine work lands with 48 test maps rolled (feature 386). Asleep: at the port switch's `rust-only` it says so and passes. 444 FR-023 brings it back at `integrated` | needed. It cannot pass at `integrated` until something rolls those maps again: `make cohort-landing` refuses today |
| `entry-gate.sh` | the push, the first pass, its suite | no research check lands unanswered (RECORD_CHECKS_OWED_BY_WORDS, MODAL_ENTRY_DRIFT_CHECKED); wanted | needed |
| `l7r-gate.sh` | most make targets, the hooks, the workflows, the other scripts | builds and starts the gate's Rust programs; wanted | needed |
| `last-run.sh` | the last-run guard, through the file below; the hand-in's recipe (`Makefile`, `HELD_HAND_IN`); `rustc/src/rustc/own_writes.rs`; `lane_dispatch`'s `resume/last_check.rs` | a builder's slow check outlives its call and is not run twice (489 T86); wanted, changed on the day of this review | needed |
| `last-run/make` | found by its folder, which the last-run guard puts first on a builder's `PATH`; no caller names the file | the same. Its name must be `make` | needed |
| `one-gate.sh` | its suite alone | a second `make done` refused in one tree; now done elsewhere | **dead**, see below: T60. Carried out, 2026-12-25 |
| `plan-gate.sh` | the push, the first pass, its suite | no feature lands with ticked tasks and an unreviewed plan (PLAN_REVIEWED_BEFORE_TICK); wanted | needed |
| `review-gate.sh` | the push, the first pass, its suite | the spec's review and the map reviews held at the push (SPEC_REVIEWED_BEFORE_BUILD, REVIEW_OWED_ON_OCCASION); wanted | needed |
| `review-tree.sh` | `make verify`, its suite | a map's gate and reviews judged on one commit (REVIEW_OWED_ON_OCCASION). Last run 2026-11-25; map work is on hold, not ended | needed |
| `room_table.json` | `cohort/src/cohort/room.rs`, printed into the arbiter's bundle (`arbiter/src/arbiter/bundle.rs`) and by the cohort check | says which spacing knobs make room and which only pack tighter (405 T113, a fix the GM asked for); wanted while maps are drawn | needed, but out of date: all five rows cite two deleted Python files. T93 |
| `rust-compiles.sh` | `make rust-compiles`; `land_hand_in/src/hand_in/crossed.rs` by path; `lane_batch/src/fixup_carry/scratch.rs`, which copies it | the lane's compile check of a carried fix-up and a hand-in; wanted, last run 2026-12-21 | needed |
| `static-run.sh` | `make static`, its suite | the gate's checks that run no test, side by side (468 T17); wanted, last run 2026-12-22 | needed |
| `verify_wait.sh` | `make verify-wait`; `review-tree.sh` sends a session to it; its suite | waits for the gate `make verify` started; wanted with `review-tree.sh` | needed |

## `scripts/measure/`, `scripts/pages/`, `scripts/reviews/`

| file | what calls it | what it serves, and is that wanted | verdict |
|---|---|---|---|
| `scripts/measure/callgrind.sh` | `make callgrind`, by hand: 15 runs from 2026-12-02 to 2026-12-06, none since | counts a gate tool's instructions at a commit (472 T21). The only way to do so: running the gate's program directly is refused. Four recorded measurements rest on it, and the decision on `make task-time`'s lane booking reopens on "a later profile" | **misplaced**: to `scripts/gates/`, see below: T60. Carried out, 2026-12-25 |
| `scripts/measure/inline-census.sh` | `make inline-census`, by hand: 4 runs, the last 2026-11-12 | counted the Python left in the hook scripts, for feature 449's port; finished | **dead**, see below: T60. Carried out, 2026-12-25 |
| `scripts/pages/page-session.sh` | `make page-session`, its suite | research pages worked in fresh sessions; wanted, a run log written on 2026-12-22 | needed |
| `scripts/pages/pull-queue.sh` | its suite alone; nothing tells a session to run it | brought a finished research queue's commits back; now done by the queue's own end | **dead**, see below: T60. Carried out, 2026-12-25 |
| `scripts/reviews/layout_carry.sh` | `sync-with-main.sh` twice, `make static`'s self-test step | moved old untracked files after feature 329's move of the project; finished | **dead**, see below: T60. Carried out 2026-12-25: its calls by T60, the file, its folder and its row by T109 |

## Why each is dead or moves, and what goes with it

Each list is `git grep` on 2026-12-22. Ask it again before deleting. Records of what was once measured or audited keep their words.

### `one-gate.sh` (T60)

`make verify` called it until 451 T164 (2bab1def0e, 2026-11-22), which moved the gate into a review tree. `review-tree.sh` itself now
refuses while that tree's last gate runs (its step 1), and `make done` takes the gate lock. Its own record ends on 2026-11-23.
`l7r-gate own-make`, which it used, stays: the no-polling guard writes that command.

1. `scripts/tool-registry.json`: the entry `one-gate`.
2. `tests/hooks/test-queue-and-wait-layout.sh`: its section 3. Section 2 tests `verify_wait.sh` and stays.
3. Its reason, a duplicate gate killed by hand that failed the first one's every roll (feature 328, 2026-10-09), is nowhere else: add a line to
   `review-tree.sh`'s step 1.

### `inline-census.sh` (T60)

It answers for a port that is closed, and it has gone wrong unnoticed: run on 2026-12-22 it fails, counting 31 of 69 sites outside its groups.

1. `Makefile`: the target `inline-census`. `docs/generated/make-targets.html`: its row, by regenerating the page.
2. `tests/hooks/census-guard-inputs.txt`: the whole file, read by nothing else.
3. `docs/process/measurement/part-4.md`: its row.
4. `rust/guard/shared/event_log/src/guards/event_log_hooks/buckets.rs`: its name in the list of targets.
5. `scripts/CLAUDE.md`: the row `measure/`.

### `callgrind.sh` (T60, a move to `scripts/gates/`)

1. `Makefile`: the path in the target `callgrind`.
2. `checks/src/checks/measurement_doc.rs`: a target counts as a measurement because its recipe names `scripts/measure/`. That pattern
   (`RULE_ONE`) then matches nothing and goes, and `callgrind` is entered in `NAMED` as a `Script`; otherwise its row in the measurement
   guide is no longer checked. Its tests use the old folder.
3. `docs/process/measurement/part-4.md` and `docs/settings/process-citation-baseline.jsonl`: the path.
4. `scripts/CLAUDE.md`: the row `measure/`, its words on this script moved to `gates/`.
5. In `scripts/gates/` the folder walk above also asks that it records its runs; its `TOOL_RECORD` line already answers.

### `pull-queue.sh` (T60)

It pulled from a tree `.worktrees/queue-<n>`. No such tree stands, and the last commit it wrote is of 2026-10-05. Research now runs in the
trees `pages` to `pages10`, and a queue's end files its commits onto `staging` itself (`l7r-gate land --file-pages`, 477 T88, 2026-12-07).

1. `tests/hooks/test-queue-and-wait-layout.sh`: its section 1 and the queue trees of its fixture. What is left tests `verify_wait.sh`
   alone; if the file is renamed for that, both rosters of `hooks-test` in the `Makefile` name it.
2. `record/CLAUDE.md` and `record/src/record/merge_answers.rs`: the comments that name it.
3. `scripts/CLAUDE.md`: the row `pages/`.

### `layout_carry.sh` (T60)

It empties `.claude/skills/diagram/`, where the project stood until 2026-10-08. On 2026-12-22 neither `/diagram` nor any tree under
`/diagram/.worktrees/` holds that folder, and a new worktree cannot: nothing tracked is there.

1. `scripts/sync-with-main.sh`: both calls, in `mirror_refresh` and in the step `layout-carry`, with their comments.
2. `scripts/gates/static-run.sh`: the step `layout_carry --selftest`, `LAYOUT` and the `STATIC_LAYOUT` seam in its header.
3. `tests/hooks/test-static-run.sh`: the stub it writes.
4. `rust/guard/upkeep/src/guards/clone_sync_hooks/tests.rs`: the stub in its fixture.
5. `.gitignore`: the block "THE OLD PROJECT DIRECTORY, DURING THE MOVE" and its pattern.
6. `docs/process/audits/landing-phases-and-steps.md`: its `covers:` line.
7. `scripts/CLAUDE.md`: the row `reviews/`.

### `closing-checks.sh` (T92)

It ran `make static`, `make hooks-test` and `make quick` together at the end of a builder's task. Since the two tiers of checking
(`docs/process/process-decisions/part-2.md`, from 2026-11-26) a builder runs `make builder-checks` and the full gate runs once over a
batch. The event logs' last run of it is of 2026-11-30, and no transcript since 2026-12-12 holds one. No program calls it.

1. `Makefile`: the target, its `.PHONY` name, its disk check, its name in both rosters. The generated targets page after it.
2. `tests/hooks/test-closing-checks.sh`: the whole file. Other suites that use the target as an example: `test-static-runs-hooks.sh`,
   `test-parts.3.sh`, `test-scratch-sweep-hooks.sh`, `test-l7r-guard.sh`.
3. `scripts/tool-registry.json`, `docs/settings/process-citation-baseline.jsonl`, `docs/records/measurement-ruled-out.jsonl`: its entries.
4. `l7r-gate closing-split`: the command, in `task/src/lib.rs`, `rust/gate/programs/task/src/lib.rs`, `l7r-gate.sh` and
   `tool-source.sh`. **Not all of `task_tick/src/closing_split.rs`**: `own_split.rs`, which `review-tree.sh` runs, uses its `claims`,
   `dirty_of`, `now`, `read_clone` and `World`.
5. `land_run/src/tests/bundle.rs` and the `reads` line of `land_run/Cargo.toml`.
6. The static-runs guard (`rust/guard/command_rules/src/guards/static_runs_hooks.rs` and `order.rs`): its refusal of the bare command and its
   order notice. Its limit on `make static` is a decision of its own, STATIC_RUNS_PER_TASK, whose words change with it.
7. The target's name in the event log's lists, `rust/guard/session/src/guards/builder_confine_hooks/light.rs` and
   `checks/src/checks/audit_register/detect.rs`.
8. Documents that still tell someone to run it: `docs/process/efficiency-tooling/part-4.md`, `docs/process/feature-work/part-4.md`,
   `scripts/container/builder/common.md` (its exception at review-tier `builder`) and `scripts/CLAUDE.md`.
