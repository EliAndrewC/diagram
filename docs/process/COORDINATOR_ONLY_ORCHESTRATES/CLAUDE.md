The coordinating session talks to the GM and orchestrates; agents and builders do the work

- `main_session_alone`: every rule of the hook but `unbriefed_edits` holds the main session alone, not a subagent, a
  session the lane's runner started or a builder dispatched as a session of its own;
- `pool_required`: a tree with no builder pool resolved passes every rule.

**Refused** by `rust/guard/session/src/guards/coordinator_hooks.rs`; each write rule holds the coordinator's tree's working files
alone:

- `spec_and_plan_writes`: write of a `spec.md`, a `plan.md` or a part under `plan/`;
- `code_writes`: write under `rust/` or `scripts/`;
- `carries`: `make carry`, or `git merge` or `git cherry-pick` of a revision, in the coordinator's tree; `--abort`,
  `--continue`, `--quit` and `--skip` pass; `git pull` and `git am` are no carry;
- `other_writes`: write of any file but the kept ones;
- `git_writes`: git write of a held file, judged by the paths it names;
- `log_scripts`: a read of the event, pool or lane logs past one pipeline of `ONE_LINE_COMMANDS` (2, a GUESS) commands, a loop or an
  interpreter;
- `unbriefed_edits`: an ad-hoc subagent's Edit or Write of a held file with no `BUILDER-BRIEF` line; a defined agent type passes;
- `scratchpad_reads`: Read of a file in any Claude scratchpad;
- `archive_merge`: write under a feature's `archive/` while a merge is in progress (`MERGE_HEAD`); the route is `git merge
  --abort`, then `make archive-split F=<feature>`.

**Let through:**

- `small_doc_edits`: an Edit of a held `.md`, never a spec or plan, of at most `SMALL_LINES` (6, a GUESS) lines and `SMALL_BYTES`
  (1,200, a GUESS) bytes a side, no quotation touched; what else it leaves out is in why.md;
- `git_discards`: a git discard, the committed text put back, of a file `other_writes` holds;
- `tip_takes`: a `git merge` whose every revision names `staging` or `develop` (bare, `heads/` or `refs/heads/`), a
  fast-forward included: the tree taking a tip, recorded `passed`;
- `conflict_repairs`: a write whose every held file git lists as unmerged in the tree, recorded `passed`.

**Filed:**

- `filings_own_files`: `make file-staged` commits the kept files, the writes of the session's make targets and `FILES`' paths, for
  any filing in the coordinator's tree or a paperwork dispatch's, whoever runs it; a builder's tree is refused, sent to
  `make builder-done`;
- `task_filed_at_once`: with `hand-in-base` at `staged`, `make task-add` in either of those trees files the task's one file, which holds
  its plan stub, alone onto `staging` in the same run.

**Its turn kept free** by `rust/guard/session/src/guards/foreground_hooks.rs`, which refuses nothing:

- `long_calls_leave_turn`: the session's foreground Bash call goes on in the background past the setting
  `coordinator-foreground-s` (5 s, a GUESS; 0 lifts the cap); one running a make target of `SLOW` starts there. A filing runs
  as a quiet job instead (`COORDINATOR_KEPT_AWAKE.quiet_job`).

**Its hunts and mends handed over**, by `rust/guard/questions/src/guards/wake_calls_hooks/by_hand.rs`:

- `hunt_handed_over`: past the setting `coordinator-by-hand` (8, measured 2026-12-25; 0 lifts it) commands of its own in a row, the next is
  refused with the one command that hands the work to a builder. A message's parallel calls are one command; a make target or an agent is
  none. The row goes on over the end of its own background command, and ends at a hand-over, a message or any other wake. `BY_HAND_OK`
  opens as many again;
- `busy_day_filed`: an ended day past `coordinator-wakes-hour` (4, a GUESS) turns by neither the GM nor news for them, or `coordinator-commands-hour` (80,
  measured 2026-12-25) commands an hour at work, files a task beside the next batch, one open at a time; it asks first whether the number is
  wrong. `make session-turns` prints both rates by day.

**Its own agents**, by its judgment, no tool holding it:

- `ends_own_sessions`: it ends an agent or session it started without asking the GM, once it has read the process's tree and command
  line and kept its committed work as a bundle. The GM's own sessions, the host's and another project's are not its to end.

**Escapes**: `CARRY_HERE_OK` for `carries`, `SCRATCH_READ_OK` for `scratchpad_reads`, `BY_HAND_OK` for
`hunt_handed_over`, `BUILDER_BRIEF_OK` in the dispatch or
the open edit permit for `unbriefed_edits`, `COORDINATOR_EDIT_OK` for the rest; `archive_merge` has none.

- `edit_permit`: `COORDINATOR_EDIT_OK` in a Bash command opens Edit and Write, `SCRATCH_READ_OK` Read, for `PERMIT_SECONDS`
  (600, a GUESS);
- `escapes_separate`: each token opens its own rules alone; a reason short of `GUARD_ESCAPE_STATES_REASON.reason_floor` is refused; a
  token on a call no rule held is recorded `passed`, not `escaped`.
