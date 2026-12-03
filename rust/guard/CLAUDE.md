# `rust/guard/` - the guards on Claude Code's tool calls (feature 449 phase 1)

One binary, `l7r-guard`, replaces the repository's 44 shell guards one task at a time (`specs/449-rust-codebase/tasks.md`,
T006-T049): Claude Code calls it once a hook event through `scripts/hooks/l7r-guard.sh` (T004), it reads the input once and runs
every guard's check in a fixed order, and merges their answers by `specs/449-rust-codebase/contracts/guard-protocol.md`.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| file | look here when |
|---|---|
| `src/lib.rs` | the crate's surface: `guards()` in their fixed order, `cli` - the command line (`<event>`, `--only`, `--idle-tests`, `--agent-stall`, `--stall-watchdog`, `--scratch-sweep`, `--finished-run`, `--builder-status` (451 T193), `deps`, `trace`, `bench`, `--self-check`, `--version`) |
| `shared/src/protocol.rs` | the hook protocol: the event, the answers, the merge (`run`; a Stop's block wins over a printed line and carries it, 461 T152); its tests in `shared/src/protocol/tests.rs` |
| `shared/` | the `l7r_shared` crate (451 T58), which the gate's crates, `mode_a`, `browser` and `embed` build on instead of the guard, so a hook edit rebuilds the guard alone; the guard re-exports it as `crate::shared` and its `protocol` as `crate::protocol`, its tests' environment map the `test-env` feature the guard's dev-dependency turns on. What every guard reads (T003), in `shared/src/`: `checks` (T86) - the record checks' state and the round arbiter's triggers, the one implementation writing `checks-open.json` and `arbiter-owed.json`, |
|  | `pyjson` (Python's `json.dumps`, and `str()` of a value, T119), |
|  | `ledger` (the review ledger's lint and a review's cost, which the gate's `reviews ledger-*` and `review-cost` build on, T83), |
|  | `iso` (`datetime.fromisoformat`, T83), |
|  | `speckit` (a spec-kit feature's state, tags and holding box; `speckit::marks`, a started-task mark per task in its own tree, and `speckit::touch`, the started tasks whose edits a delta carries, 451 T254; `speckit::tasks`, a feature's tasks open in `tasks.md` and archived in `tasks-done.md`, the one reader and the tick's move, T142 - `make speckit-todo`'s rule, which `set_down_hooks`, `feature_approval_hooks` and the gate's CI merge, glyph hour and `l7r-gate speckit-todo` read, T118), |
|  | `py_text` (Python's whitespace, `repr` and `float()`, the last the gate's `measure`, `trials` and `reviews` share since T136), `plan_text`, `html_text`, |
|  | `shape` (heredoc and quote stripping), |
|  | `escape` (the tokens' two-word reasons), `guard_files` (the guard-file list by name, which `guard_file_hooks` and the gate's `make builder-done` read, 467 T23), |
|  | `session` (the facts read once a process - the mirror, the clone, the transcript, the GM's messages - each read counted), |
|  | `transcript` (`gm_messages`), |
|  | `log` (the guard log's one writer, `guardlog.sh`'s format, which the shell's `guard_log` reaches through `l7r-gate log guard`, T143), |
|  | `tool` (asking a tool the guards consult, T006 decision (a)), |
|  | `spawn` (462 T638, moved here by T640: a child's start made again where it failed for a passing reason, the gate's `l7r_gate_core::spawn` its re-export; `speckit::marks::places` and `speckit::tasks::all_text_at` start git through it, and since 462 T647 `tool`'s `ask`, `within` and `ask_within` and every other git this crate and its tests start), `sha256`, |
|  | `cited_url` (a cited URL as the source archive ids it, `archive.clean` and `url_id`) and `blocked` (the blocked-domain list, a URL's host and the refusal) - the archive-first and blocked-fetch guards' and the gate's research crate's one reader (T144), its host read as CPython's `urlsplit` reads it in `url_host` (T148: tabs, CR and LF dropped, the NFKC check, the bracket checks, pinned against CPython on 3,844 URLs), |
|  | `make` (the make targets a command invokes, `hm_make.py`'s parts T007 reads), |
|  | `state` (a session's state file, an input field), |
|  | `wait` (the shapes of a wait, `hm_shape.py`'s wait half), |
|  | `tree` (where a command's writes land, `hm_tree.py`; `tree::program`, the files a Python program's literals name, make-only's reader moved there for the event log, 451 T96, its parse on the mask in `tree/program/parse.rs` and a literal only read, run or tested in `tree/program/uses.rs`, split out for file-scale by 451 T118; `tree::quoted`, a quoted string as the one word its quotes make, and `tree::split`, a command split at its separators, an arithmetic read as one word, both moved out of `tree.rs` by 451 T83), `sha1`, |
|  | `switches` (the research switch's one reader, which the guard, the tick and `l7r-gate switches` share, 451 T244), |
|  | `tiers` (461 T130: the knobs of the three branches, axes of the clone's `dev/switches.json` read from the clone's file by every tree - `hand_in_base`, `start_base`, `seconds`, `targets`, the one `set` behind `make tiers`, `env_refusal` for a `HAND_IN_BASE=` given), |
|  | `regex` (every `fancy_regex` pattern of the Rust tools built with no step limit, `build` and `builder`, its scans ending with `.map_while(Result::ok)`, T185), `consulted` and `attempts` (the sources-consulted ledger and the attempts log, `sources.py`'s ledger half and `attempts.py`, which `blocked_fetch_hooks` asks in process and the gate's `record sources`, `attempts` and `source-pages` share, T145), |
|  | `usage` (the tool-usage log's one writer, `usage_log.py`'s port, which the guards and the gate's subcommands call in process and the shell and Python through `l7r-gate log usage`, T129), |
|  | `env` (the guard's one reader of the environment, a test build's read from the test thread's own map so no test reads a session's exports, 451 T32), |
|  | `context` (a transcript's last model call's usage, read from its tail: the context-cap guard's and the event log's reader, 451 T58), |
|  | `once` (a Stop block said in full once, then one line while its text is unchanged, said in full again after a Stop that passed without it or a SessionStart after a compaction, a clear or a resume (`forget`, which both guards call): `set_down_hooks`' and `finished_run_hooks`' repeats, 451 T171; `once::repeat`, clone-sync's unchanged mid-task notice and lane hold said once, the coordinator's wake notice once a wake, 451 T170, 468 T107; `once::kept`/`keep`, pool-idle's standing escape, 468 T107), `shape::shlex` and `tree::realpath` (moved from `discard_hooks` and `finished_run_hooks::runs`, 451 T58), |
|  | `lane_log` (461 T63: the landing lane's computed states - a hand-in's and a batch's, `state`, `batches`, `state_of`, `waiting_unasked` - the one reading the lane crate's `log.rs` re-exports and the Stop rule's `lane_wake::holds` asks), |
|  | `lane_hold` (461 T152: the landing lane's recorded hold, `l7r-lane/hold.json` - its reader, its writer and `standing`, the hold with its age and the hand-ins waiting under it, and `Standing::line`, the one line that names it, which the pool-idle Stop guard, clone-sync's prompt and the lane crate's `hold.rs` read), |
|  | `builder_queue` (451 T313, T395, T297: the builders' queue `specs/<feature>/queue.txt` - its one format `parse`, each entry's state computed from the clone's ticks, the pool's registry, its log's `done` lines (each naming the entry it ends, `"entry": k`, a line naming none counted) and the done refs (`states`, `facts`, `through`), the overlap of two entries' crates and files by whole path components (`overlap`), each queue's next entry, an open performance task's first (`next`, `board`, `perf_of`, FR-013) and the one rule the pool-idle Stop guard asks (`idle`, `idle_past`: the policy's pick, past what a `SCHED_OK` ground names, 461 T82); the gate's `queue`, `queue-add`, `builder-next` and `builder-done` read it too; |
|  | `builder_queue::policy` (461 T81, FR-011): the builders' scheduling policy `dev/builder-policy.txt` - class lines `perf` and `bugfix` (a `[bugfix]` box, `make task-add BUGFIX=1`) under a `[blocking]` box above every class, no record line (`make task-add BLOCKING=1`, 461 T228), feature forms `all`, `floor <n>`, `share`, each line the GM's words, within class perf a task's `[benefit: <n> min/day|turns/day, <source>]` field (`policy::benefit`, 461 T220; `make task-add BENEFIT=`) - and `ranked`, the one reader that ranks every READY entry, lane repair and unlisted task by it; |
|  | `handout`, the split of a ranking into the unlisted work owed its queue line and the listed work to hand out, and `departs`, the departure test, which the pool-idle Stop guard, `make builder-next`, `make queue`, `make builder-done`'s next dispatch and `make builder-brief`'s refusal share (461 T82; the set-down hook's start-the-next and `make task-start` still read `next_performance` until 461 T104)) |
| `shared/src/spelled.rs` | how a command names its program - by a path, a `\`, quotes, past `VAR=` words and wrappers (451 T295); a guard that asks "is this git" asks it here |
| `src/guards.rs`, `src/guards/` | the guards, one module each in their fixed order (the five whose code the gate's crates call - `conflict_marker_hooks`, `event_log_hooks`, `feature_approval_hooks`, `house_style_hooks`, `set_down_hooks` - in `shared/src/guards/`, named here by a `pub use`, 451 T58): `pair_hooks` (T006) - the gate and its review together, its state (`state.rs`) and its review checks (`review.rs`); |
|  | `gate_hooks` (T007) - no `-k` subset as the only run before the gate, quick and done combined; |
|  | `measure_hooks` (T008) - the expensive measurement batched; |
|  | `no_poll_hooks` (T009) - no busy-wait, the file wait made safe; a detached make or cargo run refused (451 T15) and a main-session wait slower than POLL_CHECK_S (451 T16); |
|  | `context_cap_hooks` (451 T12) - a builder past `CONTEXT_CAP_TOKENS` of context refused all but its handoff file; |
|  | `split.rs` (451 T237) a code builder (a `STOP POINT` line in its brief) refused a claims-triage or impl-drift dispatch; |
|  | `band.rs` (451 T417) the wrap-up band, cap to `WRAP_UP_CEILING_TOKENS`, its stop point's steps only; |
|  | `named.rs` (451 T352) the handoff file its brief names, the exit's too; |
|  | `research_switch_hooks` (451 T244) - while the research switch (`shared::switches`, `dev/switches.json`) is `deferred`, a `research-pass` dispatch and `make page-session` refused, `RESEARCH_OK` escapes; |
|  | `static_runs_hooks` (451 T14) - a task's third `make static` since its last landing refused, naming the crate-scoped checks, a `make closing-checks` one run of it; |
|  | `order.rs` (451 T55) the closing step's order noticed at `make decide` and a foreground closing check refused (`FOREGROUND_OK` escapes); |
|  | `pool_idle_hooks` (451 T313) - the coordinating session's `Stop` over a free pool tree, fewer than `L7R_BUILDERS` (3, a GUESS knob) trees held and a READY queue entry overlapping no task in flight is blocked with the one `make builder-brief` command, the scheduling policy's pick (`shared::builder_queue::policy`, 461 T82): the work no queue line names that it ranks first, each with its `make queue-add`, then the READY entry or repair it ranks first; all it judges is `shared::builder_queue::idle_past`; a line of the final message that starts `POOL_IDLE_OK: <reason>` escapes, one that starts `SCHED_OK: <the pick's name> <ground>` passes that pick over (recorded) and names the next, a subagent, a clone with no pool and an unreadable queue pass; the Stop held once hand-ins have waited under a standing lane hold (`shared::lane_hold`, 461 T152) `LANE_HOLD_STALE_S` (1800, a GUESS knob), `LANE_HOLD_OK: <reason>` its escape, the hold's one line ending any block of the guard under it (the standing hold is named once at the prompt by `clone_sync_hooks`, never at a passing Stop); an escape STANDS (`standing.rs`, 468 T107): no later stop of the session is held over no tree freed since and the same pick; |
|  | `coordinator_hooks` (461 T129) - the thin coordinator: the main session of a clone with a pool refused a write of `specs/<feature>/spec.md` or `plan.md` (naming the ONE `spec-cycle` dispatch, 464 T84), a write under `rust/` or `scripts/` (naming `make builder-brief`) and `make carry`, `git merge <rev>` or `git cherry-pick <rev>` in its clone (461 T148), an Edit, Write or (461 T260) shell write of any other file of its clone but `tasks.md`, `request.md`, the reviewer notes and the ledger - a git discard of one free - and a script over the lane's logs (`logs.rs`, a one-line read free wherever it sits, T260) (461 T255), a Bash command's writes read by `shared::tree::written` (`tree/written.rs`, the event log's `writes` reader, moved there; a git `checkout <rev> -- <paths>`, `restore`, `apply`'s patch and `stash pop` read by the files they name since 461 T148), |
|  | `COORDINATOR_EDIT_OK` (in the command, or stated first for a ten-minute permit of the Edit and Write tools) and `CARRY_HERE_OK` escape; |
|  | `main_tree_hooks` (T010) - a write landing in the mirror moved to the clone; |
|  | `event_log_hooks` (T012) - a line of the feature's event log on every event, filed by `filed.rs` under the feature of the task it carries (451 T26), its tool's fields from `fields.rs` (a Bash call's write targets, `writes` on its end's line, the closing checks' split, 451 T93, T96), a subagent's first start, before its meta file exists, by the Agent call it came from through `dispatches.rs` and its side file `<events dir>-dispatches/<sid>.jsonl` (451 T53), and `read.rs`, the one reader of a log or a transcript the gate's `measure feature-report`, `where-time` and the arbiter's bundle share (T119), and `reversal.rs`, the reversal tripwire's read of the feature's log, each line screened as text before it is parsed (451 T383), and `reversal/index.rs` its derived index of the log's Edit lines, `<events dir>/reversal/<feature>.idx`, the reader's alone and rebuilt on any mismatch with the log (451 T443); |
|  | `clone_sync_hooks` (T013) - the session's clone synced on a prompt (an unchanged mid-task notice said once, 468 T107, a SessionStart forgetting it, 451 T170), an edit routed to its own clone on a current base, another live session's claim waived only for its dispatcher (`L7R_DISPATCHER`, a `--fork-session` job's parent, or the session whose record's `parkedJobId` is a `claude bg-spare` job's `jobId`, 451 T62) (`resolve` is `shared::session`'s since T143, the shell's guard log naming its session through `l7r-gate log guard`; `clone-resolve.sh` deleted); |
|  | `idle_tests_hooks` (T014) - a Stop arms the idle run, disabled by the GM's switch, a prompt disarms it; |
|  | `agent_stall_hooks` (T015) - a stalled subagent reported at the next prompt; |
|  | `stall_watchdog_hooks` (T016) - any prompt keeps the loop outside every session running; |
|  | `scratch_sweep_hooks` (T103) - a prompt starts the day's detached sweep of finished sessions' scratch under `/tmp/claude-<uid>`, `sweep.rs` what it removes, `sweep/cargo.rs` the cargo target cache's share (T102), `sweep/tmp.rs` `/tmp`'s scratch and the task outputs' (451 T158; a session's first prompt sweeps too), `sweep/trees.rs` a clean idle scratch worktree whose HEAD a ref holds, removed, `disk.rs` the free-space floor of `make done`, `make land` and `make closing-checks`, `make cache-clean` and the cache's size budget, the landed tasks' `/tmp/t<N>` and the scratch worktrees named at a landing (451 T158), `sweep/evict.rs` the budget held by live trees' idle profiles (a free pool tree's past the first `L7R_BUILDERS` of its registry too, never a held tree's or the lane's, 451 T526), `sweep/prune.rs` a crate's stale builds inside every live profile, pool trees' too, a build elsewhere or not (`L7R_CACHE_STALE_HOURS`, 451 T515), `disk/low.rs` the low-disk trigger's eviction, `disk/audit.rs` `make disk-audit` (451 T245), `sweep/leftovers.rs` the clones' own leftovers - a landed task's `.git/t<N>` and handoff scratch, review snapshots, dead `.gencache` stores (451 T246); |
|  | `finished_run_hooks` (T017) - a finished run surfaced, a turn not closed over a run nothing will wake, `runs.rs` the `/proc` walks; |
|  | `engine_freeze_hooks` (T018) - no engine edit in the tree a running review reads (its prompt's `Review tree:`, 451 T175), or under a roll in the clone; |
|  | `gm_tree_hooks` (T019) - no write into gm-assistant's main tree; |
|  | `batching_hooks` (T020) - a run of single bare reads refused; |
|  | `no_branch_hooks` (T021) - no git branch created; |
|  | `discard_hooks` (T022) - no checkout or restore that throws away uncommitted work; |
|  | `builder_pool_hooks` (451 T285) - no worktree made by hand under the clones directory, no pool tree or its build cache removed by hand (`shared::builder_pool`, the pool's registry, which the gate's `builder-tree` writes); |
|  | `conflict_marker_hooks` (T023) - no staging of an unresolved merge conflict; |
|  | `spec_commit_hooks` (467 T32) - a `spec-amend` or `spec-cycle` commit carries only its own feature's `specs/` paths (the cycle's ledger rows by `make ledger-owed COMMIT=`, never by git, 467 T42), `SPEC_COMMIT_OK` escapes; `gate_write_hooks` (T024) - no write the gate would see while it runs; |
|  | `feature_approval_hooks` (T025) - no new feature without the GM's quoted approval; |
|  | `budget_change_hooks` (T026) - a work budget changes only with the GM's own words; |
|  | `ledger_hooks` (T027) - no commit of a ledger row short of a cell; |
|  | `archive_first_hooks` (T030) - the archive before the web; |
|  | `claims_file_hooks` (T031) - the claims sheet only through its tool; |
|  | `readme_hooks` (T032) - no README; |
|  | `download_copy_hooks` (T033) - not the GM's download copy; |
|  | `phase_source_hooks` (T046) - a stage rebuilt from its derivation, not its old code, `search.rs` a search judged by the held files it reaches and the exclusions it names, `search/filter.rs` what each tool's flags leave out as measured, `search/tools.rs` each tool's words read (T204); |
|  | `new_file_hooks` (T047) - a new prefixed file takes a reserved prefix; |
|  | `blocked_fetch_hooks` (T039) - no fetch of a blocked domain, every other fetch an attempt on the log; |
|  | `set_down_hooks` (T049) - a turn ends with a started feature's tasks open only once it is set down, `builders.rs` which agents are builders of which tasks (a bundle's every member) and which tasks an open GM question holds (449 T268); |
|  | `repo_safety_hooks` (T034) - no force push, no history rewrite, no git write at the mount; |
|  | `agent_model_hooks` (T041) - an ad-hoc agent states its model: `sonnet` or `haiku` named to read, none and a `SESSION_MODEL:` prompt line (the session's model) to judge or build (451 T216), the line only on a type measured to inherit, |
|  | `INHERITS` (451 T217); |
|  | `builder_brief_hooks` (451 T334) - a builder's dispatch (an ad-hoc agent whose prompt names a pool tree, or holds a `STOP POINT` line, 451 T353) carries the `BUILDER-BRIEF` line `make builder-brief` prints, its tree the pool's for its task (`shared::builder_brief`, the marker's one format, which the gate's `builder-brief` writes), `BUILDER_BRIEF_OK` on a prompt line escapes; a `SendMessage` carrying the line refused while `builder-reuse` is `fresh`, held to it as a dispatch at `warm` (470 T15); |
|  | `builder_confine_hooks` (470 T06) - a pool builder (its brief's marker) writes only in the tree the registry holds for its task, scratch and its handoff and report, `BUILDER_CONFINE_OK` escapes (a brief line for the Edit and Write tools); `wakeup_hooks` (T038) - a timed wakeup cannot outlive its purpose; |
|  | `wake_calls_hooks` (470 T60) - the coordinating session's tool-calling turns since its last wake noticed past `WAKE_CALLS_BAR`, each wake's count a `Phase` line (`src` `coordinator-wake`) at its Stop; |
|  | `agent_prefix_hooks` (T042) - a prompt repeats no large block, a wave goes through check-wave; |
|  | `workflow_hooks` (T040) - a Workflow is held to the guards its agents would meet, an ad-hoc `agent()` call to the model rule and, its prompt a literal, to `builder_brief_hooks`' verdict (451 T360); |
|  | `source_block_hooks` (T037) - the GM's own writing is not editable; |
|  | `house_style_hooks` (T036) - hyphens and American spellings, corrected; |
|  | `escalation_hooks` (T044) - findings and questions reach the GM only through the filter; |
|  | `promise.rs` (461 T143) a Stop reads the turn for a deferred one-off, held until `make owe` has written it, and a standing change in how the session works, held until `escalation-check` (MODE PROMISE) is dispatched and `make promise-ruled` records its ruling, `OWED_OK` and `PROMISE_OK` on a line of the final message the escapes, a filing done later in its own turn released (`promises`), a check out past `WAIT_MINUTES` waited for no longer; |
|  | `promise/defer.rs` (461 T229) a final message deferring an open task of 461 or 464 (`should be fixed soon`, `until T<n> lands`, `is still open`, `left to the queue`) held until it is `[blocking]`, briefed or a `DEFER_OK` line says why not; |
|  | `owed.rs` the owed list and the rulings in the clone's git directory, their commands (a FILE ruling tags its named task `[bugfix]`, 461 T224), the open items' one line at every prompt (`note`) and `--escalation promise-scan`, the replay over a day's final messages; |
|  | `review_round_hooks` (T045) - a later spec-fidelity round reads the diff, routed to its twin; |
|  | `make_only_hooks` (T028) - every operation goes through make; |
|  | `guard_file_hooks` (T029) - an edit of a guard file is deliberate; |
|  | `record_edit_hooks` (T011, T86) - an edit of an assembled page moved to its fragment, a page frozen while its checks run, a held plan refused, with `record_edit_gate` (T053) its no-process prefilter; |
|  | `check_bundle_hooks` (T043, T86) - a record check reads a bundle, counted in the check state, `own.rs` the task it serves, whose verdict decide-first reads (449 T258); |
|  | `checks_hooks` (T048, T86) - a check's launch and return recorded; |
|  | `shell_check_hooks` (T035, last) - a command that cannot work is refused before it runs |
| `src/suite_tools/` | the suites' own tooling (T050): `l7r-guard deps` (which suites a change makes stale; `--own`, `deps/own.rs`, the suites whose hook's own sources a delta changed - the correctness tier's `make hooks-changed`, 461 T182), |
|  | `trace` (what a suite read), |
|  | `bench` (the frozen window replayed through a guard), |
|  | `pylex` (what a Python file imports and quotes, in `shared/src/suite_tools/`, 451 T58), |
|  | `messages` (`suite_tools/messages.rs`, 451 T170: every message a suite renders through `protocol::keep` held to its kind's budget and to a verdict in `dev/guard-messages.tsv`, `make guard-messages`); |
|  | `src/guards/case_tables.rs` the four guards' shared case tables, run by `tests/hooks/guard-cases.sh` |
| `src/main.rs` | the binary: prints `cli`'s reply and exits with its code |

`make rust-test`, `make static` check it beside `rust/phases` (the workspace, `rust/Cargo.toml`).

A guard's suite replays through its link `tests/hooks/<guard>.sh` -> `tests/hooks/guard-shim.sh`, which runs
`l7r-guard --only <guard> <event>`; `make hooks-test` finds a ported guard by that link.
