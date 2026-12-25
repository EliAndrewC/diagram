# The scripts review, first half: hooks, git hooks, container, the top level (T23, FR-013)

Load this file when: you are building T58, T59, T60 or the change of `scripts/CLAUDE.md`, or checking a verdict on a file of
`scripts/hooks/`, `scripts/git-hooks/`, `scripts/container/` or directly in `scripts/`. The other folders are T24's, in `scripts-b.md`.

**Result, 2026-12-22, at develop 8d296f238b: 37 files - 25 needed, 11 misplaced, 1 dead.** Dead: `scripts/records-move.sh`. Misplaced: the
11 Markdown files of `scripts/container/`, which T58 moves. Of the 58 tracked files under `scripts/`, the other 21 are T24's.

- **For T59: nothing from this half.** The one dead script is named by a make target, a test and compiled code, so it is T60's.
- **For T60: `scripts/records-move.sh`**, with the seven places listed under it below.

**How each was looked at.** Callers by path and by name: `git grep -F` over the tree without `specs/`, `research/` and
`docs/records/`. By folder walk: the two rosters of `make hooks-test`, which take every `scripts/hooks/*-hooks.sh`. By a name put
together from pieces: the builder's brief writes `<kind>.md`, and `core.hooksPath` names a folder. Outside the repository:
`~/.bashrc`, `~/.claude/hooks/usage_cap.py`, and the logs under `/diagram/.git`. Why each was written: `git log --follow`.

## Top level

| file | what calls it | what it serves, and is that wanted | verdict |
|---|---|---|---|
| `scripts/CLAUDE.md` | loaded when a file under `scripts/` is read | the folder's index; wanted | needed. Its rows for `record/` (no such folder), `records-move.sh` and the moved Markdown change with the work of T58 and T60 |
| `scripts/git-askpass-token.sh` | `sync-with-main.sh`, `state-sync.sh`, `rust/gate/crates/land_base/src/backup.rs` | git's GitHub credentials, never on a command line; wanted | needed |
| `scripts/land-tooling.sh` | `make land-tooling`, `make arbiter-fix-done LAND=`, and the hand-in of a `[blocking]` task that touches only `tests/` and `scripts/` (`land_hand_in/src/hand_in/direct.rs`) | tooling landed on main without waiting for the queue; the root `CLAUDE.md` still sends a session to it | needed. Its log (`/diagram/.git/land-tooling.jsonl`) shows no run since 2026-12-07, so it is a way out for emergencies, not daily work |
| `scripts/records-move.sh` | `make records-move`, by hand only | the one-time move of the run records out of `dev/` (462 T595); finished | **dead**, see below. Carried out by T60, 2026-12-25 |
| `scripts/state-sync.sh` | `make state-push`, `make state-restore`, `make land`, `make land-tooling`, `sync-with-main.sh sync-in` | the tooling's records kept in a private repository, so a lost container loses none; wanted | needed |
| `scripts/statusline-segment` | `~/.claude/hooks/usage_cap.py`, outside the repository, which looks for this very path | the status line's builders and lane (470 T124); wanted, its kept line rewritten on the day of this review | needed. It cannot move without the user-level hook changing too |
| `scripts/sync-with-main.sh` | `make backup`, the landing (`land_run/src/ticks.rs`), the direct route (`lane_tier/src/snapshot/direct.rs`), `land-tooling.sh`, the stale-base guard, sessions by hand | taking main in, pushing, refreshing the main checkout and its renders; wanted | needed |
| `scripts/take-tip.sh` | `sync-with-main.sh sync-in`, `make procedure-take` (`plan/src/plan/procedure/take.rs`) | a tree takes a new tip with its uncommitted work kept; wanted | needed. Lines 29 to 407 are Python inside the shell: T89 |
| `scripts/tool-registry.json` | `checks/src/checks/tool_signals.rs`, `core/src/measure/tool_inventory.rs`; the ticking and landing crates record under its names | the list of tools that record their runs (feature 406); wanted | needed. Data, not a script: its place is FR-024's question. Its opening note names two deleted Python files: T90 |

### `scripts/records-move.sh`: why it is dead, and what goes with it

It copied six logs from `dev/` into `/diagram/.git/l7r-records`. `dev/` is gone from the tree. Each log's last tracked commit was
compared with the store on 2026-12-22, by file name: 10,103 records, none missing (bypass-log 5,481, run-log 2,627, perf-log
1,023, cohort-log 860, rust-gate 95, idle-log 17). A new container gets them by `make state-restore`, so nothing needs the move again.

1. `Makefile`: the target `records-move`, its name in the two rosters of `hooks-test`, and the comment there that names it.
2. `tests/hooks/test-records-move.sh`: the whole file.
3. `rust/gate/crates/checks/src/checks/run_plausible/tests.rs`: a comment and an assertion's message tell the reader to run it; they
   should name `make state-restore` alone. This is compiled code, so the task needs a building tree.
4. `docs/generated/make-targets.html`: its row, by regenerating the page.
5. `docs/records/measurement-ruled-out.jsonl`: its line.
6. `docs/records/bypass-log.md`, `idle-log.md`, `perf-log.md` and `run-log.md` mention it, where those files still stand.
7. `scripts/CLAUDE.md`: the mention in the row of `state-sync.sh`.

Nothing its comments hold is lost: the GM's words on changing the paths without links are in 462's request, and git keeps the script.

## `scripts/hooks/` and `scripts/git-hooks/`

| file | what calls it | what it serves, and is that wanted | verdict |
|---|---|---|---|
| `scripts/git-hooks/pre-commit` | git itself: `core.hooksPath` is `scripts/git-hooks`, set by `setup-dev-env.sh` and `make builder-tree` | staged Rust formatted at each commit (RUST_FORMATTED_ON_COMMIT); wanted | needed |
| `scripts/hooks/agent-stall-hooks.sh` | the command printed by the stalled-agent guard and the engine-freeze guard for a session to run (`ack`); a Monitor (`watch`); the `hooks-test` rosters by folder walk | a stalled agent reported (AGENT_STALL_REPORTED); wanted | needed. Its header says it stays "until T051"; that task is done and the path is still used: T90 |
| `scripts/hooks/finished-run-hooks.sh` | `rust/gate/crates/reviews/src/reviews/prereq.rs` (`live`), which reads an unanswered call as a failure; the rosters by folder walk | whether a run is still alive (FINISHED_RUN_REPORTED, LIVE_RUN_NOT_ABANDONED); wanted | needed. Its header has the same old "until T051", and speaks of a Python caller that is now Rust |
| `scripts/hooks/l7r-guard.sh` | `l7r-hook`, the two files above, `writer-alive.sh`, the Makefile | starts and builds the Rust guards; wanted | needed |
| `scripts/hooks/l7r-hook` | every hook entry of `.claude/settings.json` | the one command each hook runs; wanted | needed |
| `scripts/hooks/lib/build-slot.sh` | `l7r-gate.sh`, `l7r-guard.sh`, `tool-source.sh`, `rust-compiles.sh`, `callgrind.sh` (T24 rules on it); `measure_lane`'s `crate_split/build.rs` | tool builds take turns for the machine; wanted | needed |
| `scripts/hooks/lib/failed-open-log.sh` | `l7r-guard.sh`, where no guard program exists | the only record that the guards did not run; wanted | needed |
| `scripts/hooks/lib/guardlog.sh` | `l7r-guard.sh`, the five `scripts/gates/*-gate.sh` gates, the Makefile's `LOGESCAPE` | each guard firing recorded; wanted | needed |
| `scripts/hooks/lib/lld-path.sh` | `l7r-gate.sh`, `l7r-guard.sh` | the linker found for the tool builds; wanted | needed |
| `scripts/hooks/lib/tool-source.sh` | `l7r-gate.sh`, `build-slot.sh`, `tool-store.sh`, and through those two `l7r-guard.sh`; `land_base/src/tools_look.rs` | which build of the tools a tree runs; wanted | needed |
| `scripts/hooks/lib/tool-store.sh` | `l7r-gate.sh`, `l7r-guard.sh`, `tool-source.sh` | one build of a tool shared by every tree; wanted | needed |
| `scripts/hooks/lib/writer-alive.sh` | the wait guard writes a call to it into a session's loop (`no_poll_hooks.rs`); the finished-run guard runs it (`finished_run_hooks/runs.rs`) | a wait ends when what it waits for has died (WAIT_BOUNDED_BY_PRODUCER); wanted | needed |

## `scripts/container/`

"Misplaced" here is the GM's ruling that Markdown other than a `CLAUDE.md` goes under `docs/` (FR-012). T58 moves each to
`docs/instructions/`; all eleven are in use.

| file | what calls it | what it serves, and is that wanted | verdict |
|---|---|---|---|
| `scripts/container/append-system-prompt.md` | the `claude()` wrapper `setup-dev-env.sh` writes into `~/.bashrc`; the page sessions' runner (`pages/src/runner.rs`); a check (`checks/documents/agent_waves.rs`) | the review agents authorized in every session; wanted | misplaced. After the move `setup-dev-env.sh` must run again, or the old wrapper finds no file and starts Claude without it, saying nothing |
| `scripts/container/builder-brief.md` | the coordinating session, sent by `docs/process/feature-work/part-4.md`; `land_carry/src/carry/overlap.rs` lists its path | how a builder is briefed; wanted | misplaced |
| `scripts/container/builder-report-format.md` | every brief's REPORT line (`task_brief/src/builder_brief.rs`) | the builder's report; wanted | misplaced |
| `scripts/container/builder/common.md` | every brief's `Read first` line | the rules of every builder; wanted | misplaced |
| `scripts/container/builder/common-end.md` | `common.md`, which sends every builder to it | the rules of a builder's end; wanted | misplaced |
| `scripts/container/builder/fix.md` | the `Read first` line, its name made from the kind | the `fix` kind; wanted | misplaced |
| `scripts/container/builder/fixup.md` | the same | the `fixup` kind, a failed batch's repair; wanted | misplaced |
| `scripts/container/builder/measurement.md` | the same | the `measurement` kind; wanted | misplaced |
| `scripts/container/builder/build-half.md` | the same; few files name it, for that reason | the `build-half` kind, still offered by `make builder-brief`; wanted | misplaced |
| `scripts/container/builder/closing-half.md` | the same | the `closing-half` kind; wanted | misplaced |
| `scripts/container/page-session-rules.md` | the page sessions' runner (`pages/src/runner.rs`) | the rules of a research page session; wanted | misplaced |
| `scripts/container/chromium.pin` | compiled into the browser crate (`rust/browser/src/chromium.rs`); `install-chromium.sh`, `setup-dev-env.sh`, `l7r-gate.sh`, `tool-store.sh`, `tree/src/stamp.rs` | which Chromium renders and checks pages; wanted | needed, beside the script that installs it |
| `scripts/container/install-chromium.sh` | `setup-dev-env.sh`; the browser crate's error names it | the same; wanted | needed |
| `scripts/container/onnxruntime.pin` | compiled into the embedder crate (`rust/embed/src/paths.rs`); `install-onnxruntime.sh`, `setup-dev-env.sh`, `l7r-gate.sh`, `tool-store.sh` | the research search's runtime; wanted | needed, beside the script that installs it |
| `scripts/container/install-onnxruntime.sh` | `setup-dev-env.sh`; the embedder crate's error names it | the same; wanted | needed. One line of Python unpacks the fallback download |
| `scripts/container/setup-dev-env.sh` | `l7r-hook setup` at each session's start (`--ensure`), `make git-settings` and `make builder-tree` (`--git-config`), by hand in a new container | the container made ready; wanted | needed |

