# Tasks - feature 526, 524's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T59, the conversion of `SPEC_VERDICT_READ_ONCE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T02 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T53, the conversion of `SESSION_SET_DOWN_CHECKED`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T03 [detection] [kind: local/tooling] PUSH_NEEDS_GREEN_GATE: a full make hooks-test stamps the guards' area beside suites kept across a fix-up, green in the lane's red attempt and not run on the fixed code (Makefile hooks-test, lines 505-506, repair r259), told as a fault in docs/process/PUSH_NEEDS_GREEN_GATE/why.md under stamped_on_green; bring it under the rule (each gate stamps what it ran over on success) without the landing refusing the push it just gated, then take that sentence out of why.md (old_rules_kept finding of 523 T83's closing format run)
      research: rendering
- [ ] T04 [detection] [bugfix] [kind: local/tooling] an Edit or Write call that names a file of the mirror (/diagram outside its trees' directories) meets no guard, against SESSION_WRITES_IN_OWN_TREE's named_refused: rust/guard/tree_rules/src/guards/main_tree_hooks.rs matches Bash alone, and routed in rust/guard/upkeep/src/guards/clone_sync_hooks.rs takes only the coordinator's tree and .clones/; found by reading the code 2026-12-24 (524 T56), no such edit observed
      research: rendering
- [ ] T06 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T56, the conversion of `SESSION_WRITES_IN_OWN_TREE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T05 [bugfix] [kind: local/tooling] Three faults of the shell-check guard read in the code by 524 T58 and not run (516 T45 holds its plain-words, --file= and --config-env ones): in rust/guard/command_rules/src/guards/shell_check_hooks.rs and sed_address.rs beside it, commit_dash_m, coauthor_address and sed_address miss a command behind then, do, else, { or (, and conflict.rs's cut_conflict one behind the script words; sed_address misses a sed behind any wrapper but env, xargs and sudo; coauthor_address looks for a relative -F message file in the call's directory, not where git -C or an earlier cd puts it. Show each on a test, then fix; docs/process/SHELL_COMMAND_CHECKED_FIRST/why.md lists them at its end and loses each line fixed
      research: rendering
- [ ] T07 [kind: docs/tooling] [procedure: close-out] the close-out of 524 T58, the conversion of `SHELL_COMMAND_CHECKED_FIRST`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T11 [blocking] [bugfix] [kind: local/tooling] a change whose repair stands on develop holds promotion for ever: lane_tier/src/snapshot/waits.rs later() passes over a repair that was itself ejected, though no revert of it was made and develop holds it (97a933c358 / r711's 8ee807abfa, 2026-12-24 12:00-12:22 PM ET, lifted by make repair-moot C=) - a repair never reverted that develop holds answers
      research: rendering
- [ ] T12 [perf] [kind: speed/tooling] [benefit: 82 min/day, tool-rebuilds measurement 2026-12-24] the kept tools are not rebuilt for a move that changes only comments and tests: the comment-only shortcut (scripts/hooks/lib/tool-source.sh, tool-refresh.sh) compares test files and the test-only crate held_git too, so 31 of 96 develop compiles in 36 hours, 123 minutes, gave the same program; compare what the binary compiles
      research: rendering
- [ ] T13 [kind: structural/tooling] the drawing programs (l7r-mode-a, hamlet) are built once, for develop, and every tree runs that copy: scripts/gates/l7r-gate.sh builds them in whichever tree runs them, with no reason written, against the rule that tools are compiled in one place (RN-259); taken up when map work resumes
      research: rendering
- [ ] T14 [kind: mechanism/tooling] task-tag takes [perf] and [benefit: <n> min/day, <source>] on a standing task's line, so a task that turns out to save time can be ranked by it (RN-256); 524 T10 and T33 are tagged by it
      research: rendering
- [ ] T15 [kind: local/tooling] git's own cleanup runs once a night and not after a commit: at its default of 6,700 loose objects it ran for 60 to 90 s after nearly every commit on 2026-12-24; gc.auto 30000 was set by hand at 12:09 PM ET and nothing in the repository carries it
      research: rendering
- [ ] T20 [bugfix] [kind: mechanism/tooling] the coordinating session writes to the GM only where something changed for them (RN-253; the GM again, 2026-12-24 1:15 PM ET: "still seems super-chatty"): (1) the Stop's line 'a make run this session started is still running' passes over a make builder-brief that the documentation launcher or the runner started, four needless turns in half an hour; (2) a background job's end that needs no act wakes no turn: its result goes to a file the half-hourly check reads
      research: rendering
- [ ] T23 [perf] [kind: speed/tooling] [benefit: 22 min/day, lane.jsonl rebuild waits of 24 h to 2026-12-24T18:23Z] promotion's runner starts its next batch on the kept tools that stand while develop's new ones are built, and takes the new build between two batches: today it stands still for the whole build (4.2 minutes and more after check-3880, 2026-12-24), longer since staging's tools are no longer built ahead; places: lane_runner check/moved.rs 55-76 (a build not ready yet is to be asked for again), lane_batch built.rs 27-36 and 152-170, scripts/gates/l7r-gate.sh 274, tool-source.sh 188-193, tool-refresh.sh 24-46; validation's runner keeps its wait
      research: rendering
- [ ] T25 [blocking] [bugfix] [kind: local/tooling] two tests of rust/guard/shared/base fail by chance on a busy machine, and either turns a whole promotion batch red: tool.rs's a_program_is_started_for_a_wait_alone (a lock wait of 0.05 s whose end the clock can pass first; red in check-3876, 2026-12-24, green on its rerun) and arena/tests.rs's a_wait_on_a_child_gives_freed_memory_back_first (the whole process's memory is compared while other tests allocate; red once at 17:44Z in 491 T60's tree, green in 3 runs): the first takes its time from the test, the second runs in a child process of its own
      research: rendering
- [ ] T31 [bugfix] [kind: local/tooling] the watchdog's progress check reads when a branch last moved as its tip's commit time and not its move, so develop just moved onto a commit made hours ago reads unmoved for those hours and can wake the session for nothing: lane_watch/src/watchdog/progress/live.rs `moved` reads the later of the reflog's own time and the commit's, as guard/shared/lane/src/lane_wake/heartbeat.rs does; a test moves a branch onto an old commit (491 T64's finding, by reading)
      research: rendering
- [ ] T32 [kind: local/tooling] branch coverage of the modules whose tests 491 T64 moved off real git and the real clock (lane_dispatch's moot, moves, offer and review; lane_watch's wake and watchdog), by 491 T21's method: each decider arm no unit test reaches is tested on values, or its reason written
      research: rendering
