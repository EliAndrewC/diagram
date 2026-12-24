# Tasks - feature 526, 524's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t08.md`
- `tasks/02-t09-to-t22.md`
- `tasks/03-t24-to-t46.md`
- `tasks/04-t44.md`
- `tasks/05-t47-to-t76.md`
- `tasks/06-t68-to-t71.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T79 [kind: docs/tooling] [procedure: close-out] the close-out of 526 T51, the conversion of `TARGET_TIME_RATCHETED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T80 [bugfix] [kind: local/tooling] a builder the runner resumes counts against the builder count: at 20:42:39 UTC on 2026-12-24 491 T68's builder ended without a report, the runner briefed it again in b7 and in the same pass handed 491 T70 out in b3, so nine ran beside a count of eight until one ended (the watchdog, 18 minutes later). The pass takes a resume's place off the free places before it hands out a new task, by one test
      research: rendering
- [ ] T70 [detection] [bugfix] [kind: local/tooling] the unrelated-history refusal passes a tree left on the history feature 301's scrub replaced: scripts/sync-with-main.sh refuse_unrelated_history and rust/gate/crates/land_run/src/parity.rs unrelated_history ask only whether git merge-base HEAD origin/main finds a commit, and the scrub kept the ids of 3,768 of main's 6,972 commits (docs/records/history-rewrite-301/, the rows whose old and new id are equal; all 3,768 are in origin/main), so such a tree has a merge base and its next merge brings the dropped pages back (reproduced 2026-12-24 in a scratch repository, whose merge restored the dropped file) - refuse a tree holding a commit a rewrite replaced, in both copies (found by 526 T55)
      research: rendering
- [ ] T85 [kind: docs/tooling] [procedure: close-out] the close-out of 526 T55, the conversion of `UNRELATED_HISTORY_REFUSED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T77 [bugfix] [kind: local/tooling] wakeup-hooks names a CronCreate reminder as a stale wakeup when its prompt is that of a ScheduleWakeup call the guard refused: absorb_block (rust/guard/tree_rules/src/guards/wakeup_hooks.rs) keeps the prompt of every ScheduleWakeup call, refused ones included, and the refusal itself sends the session to CronCreate, so the same words sent there hold every turn end; WAKEUP_ONLY_FOR_LIVE_LOOP.reminder_never_named says a reminder is never named; keep the prompt only of a call whose tool_result is no error (found by reading the code, 526 T56)
      research: rendering
- [ ] T84 [kind: docs/tooling] [procedure: close-out] the close-out of 526 T56, the conversion of `WAKEUP_ONLY_FOR_LIVE_LOOP`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T66 [kind: local/tooling] a tree's own backup that main holds is not deleted where HEAD lacks it: scripts/sync-with-main.sh's backup_step deletes backup/<name> only where main holds HEAD too, so with a backup main holds but HEAD does not descend from (a tree remade on an older base) it takes the diverged branch, says HEAD is NOT backed up and asks the GM for a merge, where UNLANDED_WORK_BACKED_UP.deleted_once_on_main says the branch goes; delete it, then push HEAD, with a case in tests/hooks/sync-with-main-cases.land.sh
      research: rendering
- [ ] T88 [kind: docs/tooling] [procedure: close-out] the close-out of 526 T54, the conversion of `UNLANDED_WORK_BACKED_UP`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T83 [kind: local/tooling] check file-scale is red on staging (43c2a82a16, 2026-12-24) on five files past the 1,000-line bar that no open task holds, so make doc-checks stops there before make-docs, glossary and partial-citations: .claude/workflows/close-out.js (1,059 lines), rust/guard/shared/base/src/tool.rs (1,005), rust/gate/crates/task_brief/src/builder_brief/tests.rs (1,003), rust/gate/crates/lane_dispatch/src/dispatch/run.rs (1,002), rust/gate/crates/owed/src/record/owed/tests.rs (1,001): split each into its directory module of about 666-line parts, never trimmed (the sixth, review_round_hooks.rs at 1,004, is 523 T96's)
      research: rendering
- [ ] T65 [bugfix] [kind: local/tooling] an unfinished-work refusal over more than 6 paths prints a command that does not run: shown() in rust/gate/crates/land_base/src/unfinished.rs ends its list with 'and <n> more', and asked_sparing puts that text inside the printed git add and git restore --staged commands, so UNFINISHED_CARRY_LANDS_NOTHING.finishing_command is not met past SHOWN = 6 paths; print the command with every path (or a form that takes them all), the count kept to the prose; found by 526 T53's conversion
      research: rendering
- [ ] T87 [kind: docs/tooling] [procedure: close-out] the close-out of 526 T53, the conversion of `UNFINISHED_CARRY_LANDS_NOTHING`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T86 [kind: docs/tooling] [procedure: close-out] the close-out of 526 T52, the conversion of `TASK_APPROACH_ANSWERED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T90 [blocking] [bugfix] [kind: local/tooling] a task's line that names only a bare folder of crates (rust/gate, rust/guard) as where a search ran is held behind any tree that works under it: on 2026-12-24 498 T22, 499 T65 and 491 T54, the first a priority of the GM's, stood 78 minutes behind 526 T59's tree for the words 'git grep over rust/gate', and make builder-next printed that rewording the line frees it, which nobody read. A folder that holds crates and is no crate is read as evidence, not as a file to edit; one test for each of the two folders
      research: rendering
- [ ] T89 [kind: local/tooling] weigh STAGE_BACKUP_COMMITS (20) and STAGE_BACKUP_S (3600) of rust/gate/crates/land_base/src/backup.rs again, changes `UNLANDED_WORK_BACKED_UP.staged_pushed_when_stuck`: the count was to fire only in a burst and fired 199 of 212 repeat pushes of staging and 109 of 137 of develop since main last moved 2026-12-21, 1535 pushes in 25 days against the GM's rough one an hour; and docs/process/audits/backup-push.md still says unmeasured (found by 526 T67)
      research: rendering
- [ ] T91 [bugfix] [kind: local/tooling] a [blocking] cure that waits on an ejected change it was built on is left out of the next snapshot, so the red it mends, develop's own, is charged to that snapshot's first change: rust/gate/crates/lane_tier/src/snapshot/waits.rs cuts the snapshot before the waiting hand-in, and red/bisect.rs bisects the shorter chain with no cure (red/cures.rs reads the chain alone); seen 2026-12-24 in a scenario test of 526 T59, a red change x ejected by check-1, the cure built on x waiting, and check-2 ejecting a sound change before x
      research: rendering
- [ ] T64 [detection] [kind: structural/tooling] the reader of the session's messages also holds a fault of a tool or a process named with no fix, task or reason (rust/guard/questions/src/guards/escalation_hooks/lapse.rs, whose holds are the session's own lapses alone since 526 T43): over the last week's 488 messages to the GM the two confirming reads agreed on 3 such holds, all 3 wrong, and a Sonnet reader's on 4, 2 of them right at most (docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-24T20-55-00Z/results.md); it goes live only where most holds are right, measured the same way
      research: rendering
- [ ] T81 [detection] [kind: structural/tooling] the reader of the session's messages also reads the messages of turns the GM did not start, long and one-line (rust/guard/questions/src/guards/escalation_hooks/lapse.rs, asked_by_gm, which reads only a turn he wrote in since 526 T43): 1,298 of a week's 1,856 such messages run past one line, and over 300 of them drawn at random the same prompts held 5, 2 right at most, and over 300 of the 553 one-line ones 2, neither right (docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-24T20-55-00Z/results.md); it goes live only where most holds are right, measured the same way
      research: rendering
- [ ] T92 [kind: docs/tooling] docs/guidance/engine/decisions.md says its passage ('A side effect is not a rule - check what was actually DECIDED before you build on it') joins docs/process/TASK_APPROACH_ANSWERED/ once that decision is converted; 526 T52 converted it on 2026-12-24 and the passage still stands apart, under no rule: place it by docs/process/placement-checklist.md, take the file out and mend what names it
      research: rendering
- [ ] T95 [perf] [kind: speed/tooling] [benefit: 1 min/day, 24.5 M of the 164 M instructions of a plain ls's 91 ms check (callgrind, 491 T86), at an assumed 5,000 commands a day] every guarded tool call reads and parses every task start of the clone to name its event line's task: starts_where in rust/guard/shared/event_log/src/guards/event_log_hooks/filed.rs; read the starts from their end, or pass over a line that names another tree before parsing it (found by 491 T86, 2026-12-24)
      research: rendering
- [ ] T96 [bugfix] [kind: local/tooling] a test of the compile places can fail by chance: rustc::tests::pool::the_broker_feeds_a_reader_token_by_token_and_frees_each_it_returns read no byte where one was due (pool.rs line 173) once in 40 runs beside the target_lock and ticket tests at load 37, and not in 800 later runs; an untested guess is that a child another test forks keeps a copy of a token's lock, so a token counted is never offered; show the cause, 519 T13's change among the suspects (found by 519 T13, 2026-12-24)
      research: rendering
- [ ] T97 [bugfix] [kind: local/tooling] xargs -n 1 rustfmt passes the make-only guard where xargs -r rustfmt is refused: RUSTFMT in rust/guard/command_rules/src/guards/make_only_hooks.rs reads past the options of xargs but not past an option's separate value; read past the value too, by a pattern without lookaround (found by 491 T86, 2026-12-24)
      research: rendering
- [ ] T98 [perf] [kind: speed/tooling] [benefit: 1 min/day, 24.5 M of the 164 M instructions of a plain ls's 91 ms check (callgrind, 491 T86), at an assumed 5,000 commands a day] every guarded tool call reads and parses every task start of the clone to name its event line's task: starts_where in rust/guard/shared/event_log/src/guards/event_log_hooks/filed.rs; read the starts from their end, or pass over a line that names another tree before parsing it (found by 491 T86, 2026-12-24)
      research: rendering
