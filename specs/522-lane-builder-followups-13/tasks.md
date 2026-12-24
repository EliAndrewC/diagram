# Tasks - feature 522, 519's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t22.md`
- `tasks/02-t25-to-t28.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T30 [bugfix] [kind: local/tooling] a conversion whose feature is at its task cap cannot file what it finds: make task-add sends it to the successor, and the hand-in's scope (rust/gate/crates/plan_procedure/src/procedure/close/scope.rs) refuses the successor's plan.md and queue.txt, taking its tasks.md alone; met by 519 T85, T87 and T88 (2026-12-24), whose findings the session filed by hand
      research: rendering
- [ ] T31 [bugfix] [kind: docs/tooling] two documents disagree on a changed rule: docs/process/process-idents/part-1.md (479 FR-007, CONCERN_NEEDS_OWN_IDENT.changed_rule_new_ident) makes it a new ident and retires the old one, docs/process/process-format.md (history_on_change) records it as an entry in the same ident's history; settle it on the GM's words and what the 161 idents did (519 T88's report, 2026-12-24)
      research: rendering
- [ ] T32 [bugfix] [kind: local/tooling] check process-idents --delta counts another change's problem as the builder's own where the delta holds a file under docs/process/process-idents/: named (rust/gate/crates/process_checks/src/checks/process_idents.rs) takes the directory's name as an ident and finds it in the problem's own fix command (519 T88's report, 2026-12-24)
      research: rendering
- [ ] T37 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T92, the conversion of `DOWNLOAD_COPY_MARKED_BY_GM`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T29 [bugfix] [kind: local/tooling] the user-level missing-program hook (~/.claude/hooks/missing-program-hook.sh, outside this repository, its self-test test-missing-program-hook.sh beside it) breaks CONTAINER_MISSING_PROGRAM_SUDO.found_silent and .sudo_reminder three ways, seen by hand on 2026-12-24: a found program checked with its answer redirected (`command -v git >/dev/null && echo yes`) is reported missing, the redirect word named as a program too; a missing FILE with no slash (`wc -c <t.txt`) is reported as a program; a missing program whose check discards its answer (`dpkg -s x 2>/dev/null`, `type`, `hash`, `ls`) gets no note. 46 of 244 notes from 2026-12-17 to 2026-12-23 named a redirect, a text file or another word that is no program
      research: rendering
- [ ] T35 [bugfix] [kind: local/tooling] a conversion whose feature is at its task cap cannot hand in a fault it filed in the successor: `make task-add` writes the task line and a blank section in the plan.md of the successor, and the scope check (rust/gate/crates/plan_procedure/src/procedure/close/scope.rs, `successors`) takes the tasks.md alone and refuses the plan.md (519 T90, 2026-12-24: specs/522-lane-builder-followups-13/plan.md refused; the blank sections were taken out by hand)
      research: rendering
- [ ] T40 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T90, the conversion of `CONTAINER_MISSING_PROGRAM_SUDO`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T41 [detection] [bugfix] [kind: local/tooling] download-copy-hooks misses shell writes that DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes refuses: truncate, dd of=, sed -E -i, perl -pi, cp of two files, rsync, >|, rm, and a redirect named in 519 T92's report (/diagram/.git/l7r-reports/519-T92.md, CANDIDATES)
      research: rendering
- [ ] T42 [kind: docs/tooling] both links on every download-list entry (drafts() in rust/gate/crates/downloads/src/record/downloads/add.rs; 242 D6) has no rule on any process card: find the card that owns it, or give it its own (519 T92's report, 2026-12-24)
      research: rendering
- [ ] T33 [detection] [bugfix] [kind: local/tooling] the make-only guard lets the gate's area programs run outside make: BINARIES in rust/guard/command_rules/src/guards/make_only_hooks.rs names l7r-gate alone, so l7r-gate-checks, -land, -lane, -measure, -rest, -reviews, -task (499 T38) and l7r-pool pass where l7r-gate is refused (probed 2026-12-24: /x/tool/l7r-gate-land and /x/tool/l7r-pool let through; found by 519 T93, EVERYTHING_RUNS_THROUGH_MAKE.binary_refused)
      research: rendering
- [ ] T34 [bugfix] [kind: local/tooling] only ci-status and the switches ask whether they run under this project's make: rust/gate/crates/ci/src/ci/via_make.rs is called by gated.rs and switches.rs alone, where EVERYTHING_RUNS_THROUGH_MAKE.run_under_make holds every operation (127 FR-002); the gate's other verbs run bare through scripts/gates/l7r-gate.sh, and docs/process/efficiency-tooling/part-3.md still says the engine refuses in-process calls (found by 519 T93)
      research: rendering
- [ ] T44 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T93, the conversion of `EVERYTHING_RUNS_THROUGH_MAKE`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T38 [kind: local/tooling] check file-scale's refusal points a reader at what is gone (FILE_LINE_CAP.split_into_directory, found by 522 T01): GUIDANCE in rust/gate/crates/checks/src/checks/file_scale.rs names as its exemplar the deleted Python engine's structures/ package ('git history') and 'seventeen more packages in this tree', of which none stands, names the root CLAUDE.md's 'Verification and iteration', which no longer states the bar, and gives the Python shape (__init__.py) first; name a standing Rust directory-module with its CLAUDE.md index in their place, and say 'a source file' for 'a Python file' in docs/process/efficiency-tooling/part-4.md line 68-69
      research: rendering
- [ ] T39 [kind: local/tooling] the 5,000-file directory ceiling has no process decision that owns it (found by 522 T01): MAX_DIR_FILES in rust/gate/crates/checks/src/checks/file_scale.rs refuses a directory past 5,000 files (added by commit bdd0135b1f; no rule of FILE_LINE_CAP, old card or new, states it) and stands uncited in docs/settings/process-citation-baseline.jsonl: rule it FILE_LINE_CAP's, as a named rule, or an ident of its own, cite it there and at its two tests, and drop the baseline row; the largest directory held 3,776 files on 2026-12-24 (l7r/diagram/interactive/assets/glossary/)
      research: rendering
- [ ] T47 [kind: docs/tooling] [procedure: close-out] the close-out of 522 T01, the conversion of `FILE_LINE_CAP`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T49 [bugfix] [kind: local/tooling] the make-only guard refuses a Python heredoc that writes only a decision's ident.json when a guard file's path stands in one of its strings (rust/guard/command_rules/src/guards/make_only_hooks.rs; one refusal, 519 T93's report, 2026-12-24)
      research: rendering
- [ ] T48 [perf] [kind: speed/tooling] [benefit: unknown, GUESS] L7R_BUILDER_NICE's default from 10 to 15 and the autogroup half of 501 T37 taken out (rust/gate/crates/rustc/src/rustc/nice.rs: group, group_nice, shell_led, TRIES, AGAIN, SHELLS): measured 2026-12-24 by 501 T40, an autogroup's niceness changes nothing in the container's cgroup (two spinning processes on one core shared it 1.0 to 1 with groups at 0 and 10), so 10 gives promotion 3 times a builder's share and not the 9 intended; 15 against the host's 5 gives 9.3. Then promotion's and the builders' build seconds compared again at like load by docs/records/measurements/2026-12-24/501-t40-builder-nice/, back to 10 where the builders' rise by more than promotion's fall
      research: rendering
- [ ] T36 [detection] [bugfix] [kind: local/tooling] four closed features have no report.md, against FEATURE_CLOSES_WITH_REPORT.every_route_asks: 456, 457 and 458 (status Withdrawn, closed by 502 T20's hand-in 2cf1bd312f, on develop and not on main) and 466 (Superseded by 467-474, commit 1a0df69413, on main); l7r-gate close-check --push over 2cf1bd312f names all of its three on 2026-12-24, so the next push to main that carries it may be refused. Find why the closing row of rust/gate/crates/cohort/src/push.rs, asked by the first pass (rust/gate/crates/land_run/src/cheap.rs push_rows), let that hand-in through, mend it with a test, and write the four reports (make feature-report F= WRITE=1); the cause is not traced; found by 519 T95's measurement run 2026-12-24T06-14-10Z
      research: rendering
- [ ] T43 [kind: local/tooling] name the owner of a behavior no process decision records: the tools write a closing feature's report themselves - the hand-in whose tick closes the feature and make builder-done ALREADY_BUILT= (rust/gate/crates/land_hand_in/src/closing_report.rs, hand_in/own_tick.rs, hand_in/already_built.rs; 468 T148, 486 T15) - as a rule of FEATURE_CLOSES_WITH_REPORT with its history entry and its citations, or as TASK_TICK_BRANCH's (found by 519 T95's conversion, which captures recorded rules alone)
      research: rendering
- [ ] T51 [kind: docs/tooling] [procedure: close-out] the close-out of 519 T95, the conversion of `FEATURE_CLOSES_WITH_REPORT`: its checks, fix rounds and record, by docs/process/procedures/close-out.md
      research: rendering
- [ ] T50 [kind: docs/tooling] the first procedure of CONCERN_FITS_EXISTING_IDENT and CONCERN_NEEDS_OWN_IDENT is owed: each decision's first_case_writes_procedure says the first case writes it, and cases came with none written (481 T02, 490 T25, 490 T49; 492 T26 stood open on the same question at 519 T87's report); write in docs/process/CONCERN_FITS_EXISTING_IDENT/ how a concern is judged to fall under an existing ident, from those cases, and say whether CONCERN_NEEDS_OWN_IDENT takes the same one (519 T87's and T88's reports, 2026-12-24)
      research: rendering
- [ ] T58 [kind: local/tooling] [procedure: process-decision-conversion] conversion 51 of the rollout: `GUARD_ESCAPE_STATES_REASON` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
- [ ] T60 [kind: local/tooling] [procedure: process-decision-conversion] conversion 52 of the rollout: `GUARD_FIRINGS_LOGGED` (the GM, 2026-12-22, approving the full rollout, and 2026-12-23 at night, asking that it go on to the end: held only where a conversion comes out wrong or two meet one new fault): its old-layout decision converted by the conversion procedure, its rule sites cited in the bare rule form; measured as trial 13 (500 T04) was
      research: rendering
