# `rust/guard/` - the guards

These are the rows of the guard crate's file table for the guards (`src/guards.rs`, `src/guards/`), split out of
`rust/guard/CLAUDE.md` (481 T04) so that the whole table is not attached to every agent that reads a file under `rust/guard/`.
The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this part. It lists every part and holds
the crate's preamble, the one-entry-a-line rule and how the suites run.
A path a row names bare is under `rust/guard/`, not under this `guide/` folder.

| file | look here when |
|---|---|
| `src/guards.rs`, `src/guards/` | the guards, one module each in their fixed order (the five whose code the gate's crates call - `conflict_marker_hooks`, `event_log_hooks`, `feature_approval_hooks`, `house_style_hooks`, `set_down_hooks` - in `shared/src/guards/`, named here by a `pub use`, 451 T58): `pair_hooks` (T006) - the gate and its review together, its state (`state.rs`) and its review checks (`review.rs`); |
|  | `gate_hooks` (T007) - no `-k` subset as the only run before the gate, quick and done combined; |
|  | `measure_hooks` (T008) - the expensive measurement batched; |
|  | `no_poll_hooks` (T009) - no busy-wait, the file wait made safe; a detached make or cargo run refused (451 T15) and a main-session wait slower than POLL_CHECK_S (451 T16); |
|  | `context_cap_hooks` (451 T12) - a builder past `CONTEXT_CAP_TOKENS` of context refused all but its handoff file; |
|  | `split.rs` (451 T237) a code builder (a `STOP POINT` line in its brief) refused a claims-triage or impl-drift dispatch; |
|  | `split.rs`'s `spawn` (477 T341) a code builder refused any Agent call whose type is no defined check (a fork, general-purpose, builder); |
|  | `band.rs` (451 T417) the wrap-up band, cap to `WRAP_UP_CEILING_TOKENS`, its stop point's steps only; |
|  | `named.rs` (451 T352) the handoff file its brief names, the exit's too; |
|  | `research_switch_hooks` (451 T244) - while the research switch (`shared::switches`, `docs/settings/switches.json`) is `deferred`, a `research-pass` dispatch and `make page-session` refused, `RESEARCH_OK` escapes; |
|  | `static_runs_hooks` (451 T14) - a task's third `make static` since its last landing refused, naming the crate-scoped checks, a `make closing-checks` one run of it; |
|  | `order.rs` (451 T55) the closing step's order noticed at `make decide` and a foreground closing check refused (`FOREGROUND_OK` escapes); |
|  | `pool_idle_hooks` (451 T313) - the coordinating session's `Stop`, held by the lane rule (`lane.rs`), whose stall holds a standing lane hold silences (`shared::lane_hold`, 461 T152; a deliberate stop, 477 T750, `pool_idle_hooks/deliberate.rs`), and held ONCE a hold with its reminder once hand-ins have waited under it `LANE_HOLD_STALE_S` (1800, a GUESS knob) or it has stood `DELIBERATE_STOP_REMIND_S` (the `LANE_HOLD_OK` escape retired by 477 T750; the hold is also named at the prompt by `clone_sync_hooks`); a subagent and a runner-started session pass. Its pool rule - a Stop over a free pool tree and the scheduling policy's pick held with the pick's `make builder-brief`, passed by `SCHED_OK: <pick> <ground>` (kept in `shared::sched_pass`, 470 T158) or, where no pick stood, `POOL_IDLE_OK: <reason>` - is retired by 477 T633: the lane's runner briefs the run list and the watchdog's `pick` wake names any other pick to an idle session (`POOL_TREES_KEPT_BUSY.wake_elsewhere`); |
|  | `pool_idle_hooks/handover.rs` (470 T59) - every coordinator Stop notes its transcript for `make coordinator-handover`; it holds no Stop (the hold past `handover-at`, `HANDOVER_OK` and the `/clear` hand-off retired by 477 T269, the GM having chosen autocompact); |
|  | `pool_idle_hooks/full.rs` (470 T140) - retired with the pool rule by 477 T633 (the handout's refusal of every pick, which passed its Stop); |
|  | `pool_idle_hooks/again.rs` (468 T216) - a PreToolUse Bash call starting a `make lane-wait` of the clone while one runs (`/proc`, or a background call the transcript says still runs) refused, naming its pid or task; `LANE_WAIT_OK="<why>"` in the command escapes; |
|  | `pool_idle_hooks/briefing.rs` (477 T253) - retired with the pool rule by 477 T633 (a running `make builder-brief`, which passed its Stop); |
|  | `pool_idle_hooks/twice.rs` (477 T216) - a PreToolUse `tier-cycle` dispatch naming a `BATCH=` whose owed line (by its `BUNDLE=`) the runner moved and its agent still runs, or whose reply is recorded, refused naming the agent's pid and output or the record; `TIER_CYCLE_OK: <why>` in the prompt escapes; |
|  | `pool_idle_hooks/amending.rs` (477 T295) - the session's PreToolUse `spec-cycle` or `spec-amend` dispatch on a feature refused while a drafter of that feature runs (its subagent meta with no `finished`, its transcript moved within the hour), naming it; `SPEC_CYCLE_OK: <why>` escapes; |
|  | `pool_idle_hooks/amending.rs` (477 T332) - the session's `SendMessage` resuming a drafter of its own refused while another drafter of the resumed one's feature runs, naming it; the same escape in the message; |
|  | `pool_idle_hooks/lane.rs` (477 T398) - the lane rule, moved whole past the 1,000-line bar; a running `make watchdog` (its lock held) is a wake source |  |
|  | `coordinator_hooks` (461 T129) - the thin coordinator: the main session of a clone with a pool refused a write of `specs/<feature>/spec.md` or `plan.md` (naming the ONE `spec-cycle` dispatch, 464 T84), a write under `rust/` or `scripts/` (naming `make builder-brief`) and `make carry`, `git merge <rev>` or `git cherry-pick <rev>` in its clone (461 T148), an Edit, Write or (461 T260) shell write of any other file of its clone but `tasks.md`, `request.md`, the reviewer notes and the ledger - a git discard of one free (`COORDINATOR_ONLY_ORCHESTRATES.git_discards`) - and a script over the lane's logs (`logs.rs`, a one-line read free wherever it sits, T260) (461 T255), a Bash command's writes read by `shared::tree::written` (`tree/written.rs`, the event log's `writes` reader, moved there; a git `checkout <rev> -- <paths>`, `restore`, `apply`'s patch and `stash pop` read by the files they name since 461 T148), |
|  | `COORDINATOR_EDIT_OK` (in the command, or stated first for a ten-minute permit of the Edit and Write tools) and `CARRY_HERE_OK` escape; |
|  | `coordinator_hooks/doc.rs` (477 T273) - `COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits`, the coordinator's small Edit of a `.md` doc passes, told its `make file-staged FILES=` filing; a doc refusal names that route first; |
|  | `coordinator_hooks/scratch.rs` (470 T102) - the coordinator's Read of a scratchpad file refused, naming its `cat` or `sed -n` through Bash, `SCRATCH_READ_OK` a permit for the Read tool; |
|  | `main_tree_hooks` (T010) - a write landing in `/diagram`, the checkout, moved to the session's own tree; |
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
|  | `builder_pool_hooks` (451 T285) - no worktree made by hand under `/diagram/.worktrees/` (or the parked session clone's directory, while it stands: 463 T013), no pool tree or its build cache removed by hand (`shared::builder_pool`, the pool's registry, which the gate's `builder-tree` writes); |
|  | `conflict_marker_hooks` (T023) - no staging of an unresolved merge conflict; |
|  | `spec_commit_hooks` (467 T32) - a `spec-amend` or `spec-cycle` commit carries only its own feature's `specs/` paths (the cycle's ledger rows by `make ledger-owed COMMIT=`, never by git, 467 T42), `SPEC_COMMIT_OK` escapes; `gate_write_hooks` (T024) - no write the gate would see while it runs; |
|  | `spec_commit_hooks/swept.rs` (477 T33) - the main session's broad `git add` or commit refused where it takes a `spec-cycle`, `spec-amend` or `tier-cycle` edit still uncommitted (each such edit recorded in `<git common dir>/l7r-agent-edits.json` with `HEAD`'s blob, spent by any commit of the file or, 477 T38, once the file matches `HEAD` again, at the guard's next call - 477 T48: a write not yet landed, a Bash command's recorded before it runs, only past `GRACE`, ten minutes), naming the path-only add; `SWEEP_OK` escapes; |
|  | `spec_commit_hooks/swept.rs` `settle` (477 T54) - a Bash record settled at its own call's `PostToolUse` or `PostToolUseFailure` (by `tool_use_id`): dropped if its file still matches `HEAD`, landed otherwise; `GRACE` the backstop for a call in the background alone; |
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
|  | `builder_brief_hooks/coverage.rs` (477 T71) - a note after the block's `REPORT to` line that asks its builder for a coverage run refused, a batch gate's coverage repair excepted, `COVERAGE_ASK_OK` on a notes line escapes; |
|  | `builder_brief_hooks/coverage.rs` (477 T75) - the notes are every line outside the block, above its marker too, not only after its `REPORT to` line; |
|  | `builder_brief_hooks/coverage.rs` (477 T94) - `coverage` inside a hyphenated name (`check-process-coverage`) asks nothing, `cover-run` does; a sentence judged only up to a told refusal (`refuses`, `asks the builder to`); |
|  | `builder_brief_hooks/coverage.rs` (477 T97) - the third-person `asks the builder to` cuts a sentence only where it names a refusal too; alone it is an ask, judged whole; |
|  | `builder_brief_hooks/coverage.rs` (477 T107) - a clause opened after the refusal (`, so`, `, then`, ` - then`) is judged too, so an ask after a told refusal is held; |
|  | `builder_brief_hooks/coverage.rs` (477 T116) - the third-person cut only where the ask is a relative clause telling of a note (`that asks the builder to`, `asking its builder to`), so "The GM asks the builder to run coverage, or the gate refuses it" is held; |
|  | `builder_confine_hooks` (470 T06) - a pool builder (its brief's marker) writes only in the tree the registry holds for its task, scratch and its handoff and report, `BUILDER_CONFINE_OK` escapes (a brief line for the Edit and Write tools); `wakeup_hooks` (T038) - a timed wakeup cannot outlive its purpose; |
|  | `builder_confine_hooks/background.rs` (468 T263) - a builder's `run_in_background` `make crate-checks`, `lint-fix`, `builder-checks` or `rust-test` rewritten to the foreground at timeout 600000 ms (the harness kills a headless background call at 10 min); |
|  | `builder_confine_hooks/stray.rs` (477 T232) - a builder's git write judged where git runs, and every write after a `cd` that may fail also where the shell stood before it (the walk's `Target::elsewhere`); |
|  | `wake_calls_hooks` (470 T60) - the coordinating session's tool-calling turns since its last wake noticed past `WAKE_CALLS_BAR`, each wake's count a `Phase` line (`src` `coordinator-wake`) at its Stop; |
|  | `agent_prefix_hooks` (T042) - a prompt repeats no large block, a wave goes through check-wave; |
|  | `workflow_hooks` (T040) - a Workflow is held to the guards its agents would meet, an ad-hoc `agent()` call to the model rule and, its prompt a literal, to `builder_brief_hooks`' verdict (451 T360); |
|  | `source_block_hooks` (T037) - the GM's own writing is not editable; |
|  | `house_style_hooks` (T036) - hyphens and American spellings, corrected; |
|  | `escalation_hooks` (T044) - findings and questions reach the GM only through the filter; |
|  | `promise.rs` (461 T143) a Stop reads the turn for a deferred one-off, held until `make owe` has written it, and a standing change in how the session works, held until `escalation-check` (MODE PROMISE) is dispatched and `make promise-ruled` records its ruling, `OWED_OK` and `PROMISE_OK` on a line of the final message the escapes, a filing done later in its own turn released (`promises`), a check out past `WAIT_MINUTES` waited for no longer; |
|  | `promise/defer.rs` (461 T229) a final message deferring an open task of 461 or 464 (`should be fixed soon`, `until T<n> lands`, `is still open`, `left to the queue`) held until it is `[blocking]`, briefed or a `DEFER_OK` line says why not; |
|  | `promise/estimate.rs` (470 T123) a final message giving the GM an hour range for the work left (`6 to 12 hours from done`) held unless two or more remaining pieces are listed under it or under a lead-in naming what remains, `ESTIMATE_OK` the escape; |
|  | `owed.rs` the owed list and the rulings in the clone's git directory, their commands (a FILE ruling tags its named task `[bugfix]`, 461 T224), the open items' one line at every prompt (`note`) and `--escalation promise-scan`, the replay over a day's final messages; |
|  | `review_round_hooks` (T045) - a later spec-fidelity round reads the diff, routed to its twin; |
|  | `make_only_hooks` (T028) - every operation goes through make; |
|  | `guard_file_hooks` (T029) - an edit of a guard file is deliberate; |
|  | `record_edit_hooks` (T011, T86) - an edit of an assembled page moved to its fragment, a page frozen while its checks run, a held plan refused, with `record_edit_gate` (T053) its no-process prefilter; |
|  | `check_bundle_hooks` (T043, T86) - a record check reads a bundle, counted in the check state, `own.rs` the task it serves, whose verdict decide-first reads (449 T258); |
|  | `checks_hooks` (T048, T86) - a check's launch and return recorded; |
|  | `shell_check_hooks` (T035, last) - a command that cannot work is refused before it runs |
