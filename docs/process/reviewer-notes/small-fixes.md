# Small fixes kept for the process reviewer (RN-245)
<!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.cost_is_no_reason_to_leave -->

Load this file when: the process reviewer takes up RN-245, or a change makes small fixes cheap enough to run these as its test.

Twelve real faults, each filed as a task and closed on 2026-12-23 so that it does not stand open. **All twelve are still to be fixed**, by the
GM's word (`part-20.md`, RN-245), and in a way that shows a small fix need not be shied away from. An audit had called each "not worth
doing": he rejects that as a reason. Each is given exactly as filed, with what the audit found in the code. Paths are as of that day: `G/` is
`rust/gate/crates/`, `H/` is `rust/guard/`. Strike a line here when its fix lands.

## 1. 502 T82

The task as filed: T82 [bugfix] [kind: local/tooling] rust/gate/crates/archive/src/ops.rs inbox reports every file placed as archived, pushed and removed, also one whose path on_github did not find and which so stays in the inbox; say which stayed, and test it: an_entry_placed_but_not_on_github_stays in ops/tests.rs names the case and does not make it (seen by 505 T03)

The audit of 2026-12-23: REAL. ops.rs:439 counts every placed file; NOT WORTH DOING: the case needs a file missing from GitHub straight after a push that succeeded; none shown in 99 archive-inbox runs.

## 2. 502 T97

The task as filed: T97 [bugfix] [kind: local/tooling] The shell walk misses a git option written abbreviated: git config --fil=F a b writes F (git 2.53.0 takes it) and is read as no write (option_value and config_file, rust/guard/shared/tree_walk/src/tree/git.rs); found by 505 T09's reader

The audit of 2026-12-23: REAL. H/shared/tree_walk/src/tree/git.rs:375 matches whole names; NOT WORTH DOING: nobody writes `git config --fil=`.

## 3. 511 T43

The task as filed: T43 [bugfix] [kind: local/tooling] The reader of Python programs counts a name's bindings wrongly in two places, found by reading: Program::binds (rust/guard/shared/tree_walk/src/tree/program/parse.rs) counts n != x, n <= x and n >= x as bindings, so a root compared so is unplaced, and misses an annotated one (root: str = 'b/'), so a root rebound so is placed at its old value; bindings (program/uses.rs) sees only a binding that opens its line, so a subprocess wrapper rebound after a ;, by a def or by a for still passes as bound once in wrapper_run and its literals as run, not written; found by 505 T13's reader

The audit of 2026-12-23: REAL. H/shared/tree_walk/src/tree/program/parse.rs:237, uses.rs:83; NOT WORTH DOING: the first half errs to the safe side (the code's comment says so); no program shown to meet either.

## 4. 511 T44

The task as filed: T44 [bugfix] [kind: local/tooling] writes_computed misses a bare copy( or copy2( after from shutil import copy2: UNREAD_WRITERS (rust/guard/shared/tree_walk/src/tree/program.rs) names shutil.copy, copytree( and copyfile( alone, so a program that copies onto a computed path so is read as writing none, while copy_source (program/uses.rs) reads its first argument as only read; found by 505 T13's reader, by reading

The audit of 2026-12-23: REAL. program.rs:609; NOT WORTH DOING, not met. On the fix: **WRONG AS IT WOULD BE BUILT**: the list is matched as plain text, so `copy(` would also match `deepcopy(` and `x.copy()` and refuse good programs.

## 5. 511 T46

The task as filed: T46 [bugfix] [kind: local/tooling] a snapshot whose red did not come back when run again is promoted with an empty `reported` list: `again` in rust/gate/crates/lane_tier/src/snapshot/red/stray.rs passes `&[]` to `snapshot::green`, so the `moved` line does not name a lint-changed red of the snapshot's own run, which REPORTED in snapshot.rs says it names (read, not run)

The audit of 2026-12-23: REAL. G/lane_tier/src/snapshot/red/stray.rs:160; NOT WORTH DOING: that path has never run (no `rerun` line in lane.jsonl), and the loss is a word in a log line.

## 6. 511 T51

The task as filed: T51 [kind: local/tooling] make audit's plan-gate escape class 'a plan or its review record missing, no block listed' (Class::NoBlock, rust/gate/crates/measure/src/measure/audit/held.rs) also counts a tier review's holds and an owed procedure close-out, which list no blocks - reword the label or split the class (found by reading, 505 T21)

The audit of 2026-12-23: REAL. audit/held.rs:47; NOT WORTH DOING: a label; `make audit` last ran 11-28.

## 7. 511 T52

The task as filed: T52 [kind: local/tooling] measure push-check-times' total counts the push's checks about twice: rust/gate/crates/measure/src/measure/push_check_times.rs (report) adds the one-process run of all the checks to each check's own run, the rows push::timing_rows gives (rust/gate/crates/cohort/src/push.rs) (found by reading, 505 T21)

The audit of 2026-12-23: REAL. G/cohort/src/push.rs:353 with push_check_times.rs `report`; NOT WORTH DOING: 0 runs on record. On the fix: if anything, delete the tool.

## 8. 511 T53

The task as filed: T53 [bugfix] [kind: local/tooling] `make figures` ignores a failed write when it puts a feature's measurements.json back (`let _ = std::fs::write` in `rerun` and `one`, rust/gate/crates/measure_time/src/measure/figures.rs), so the re-run's values can stay in the file with nothing said, though the command promises to record nothing; found by reading at 505 T25, not seen happen

The audit of 2026-12-23: REAL. figures.rs:217, :283; NOT WORTH DOING: needs a failed write; 6 runs, last 12-19; git shows the change.

## 9. 511 T54

The task as filed: T54 [kind: local/tooling] The re-file's bare-id rule keeps its own copy of the transcript prompt reader: prompt() in rust/gate/crates/measure_session/src/measure/event_log/refile/by_bare.rs does what the public karo_event_log::agents::prompt_text (rust/guard/shared/event_log/src/agents.rs) does, and the crate already depends on karo_event_log; call the shared one and delete the copy (found by 505 T24)

The audit of 2026-12-23: REAL. by_bare.rs:116; NOT WORTH DOING: 12 lines copied in a tool last run 12-03.

## 10. 511 T57

The task as filed: T57 [kind: local/tooling] karo-gate plan's usage line leaves out request-split, a verb it takes: rust/gate/crates/plan/src/plan.rs, USAGE (line 653) against answer's arm (line 730); found by 505 T28's reader; the comment over USAGE then may say again that it lists the verbs answer takes

The audit of 2026-12-23: REAL. plan.rs:652 against :730; NOT WORTH DOING as a task: one word.

## 11. 511 T59

The task as filed: T59 [bugfix] [kind: local/tooling] three wrong figures in the reports of rust/gate/crates/measure_lane, read in the code by 505 T23's reader and not seen happen: (1) measure/fixup_reruns.rs prices the kept suites of a red attempt whose hooks-test itself failed at 0 shards with nothing said, since the Makefile's hooks-test target exits at 'hooks-test FAILED' before it prints 'hooks-test: ran'; (2) measure/census/report.rs (lanes) takes any karo-* process whose arguments contain 'lane' for a lane one, where census.rs's look asks for the first argument to be 'lane'; (3) measure/crate_split/replay.rs (manifest) keeps a dependency written 'x.workspace = true' under the key 'x.workspace', so the crates built on x are not counted - no manifest is written so today

The audit of 2026-12-23: REAL for (2) report.rs:194 and (3) replay.rs:48; (1) not traced; NOT WORTH DOING: fixup-reruns last ran 12-06, crate-split-replay once; (3) says no manifest is written so.

## 12. 511 T65

The task as filed: T65 [kind: local/tooling] rust/mode_a/src/diagnostics/image.rs reads two rare images otherwise than its comments say PIL does (found by 505 T35's reader, PIL 12.1.1): ico_png takes the deepest of equal areas where PIL takes the shallowest (two 16 x 16 PNGs, 8 and 32 bpp: PIL gave the 8 bpp one in both directory orders), and other() rounds a 16-bit RGB sample by to_rgb8 where PIL cuts a TIFF's to its high byte (0x00FF: 1 against 0); settle each and its comment, a 16-bit RGB case added to pil.json

The audit of 2026-12-23: REAL. rust/mode_a/src/diagnostics/image.rs:244, :116; NOT WORTH DOING: two image kinds nobody has; likeness to PIL is no longer a goal.

With it goes 511 T66, folded into T65 before: the unused constant `VACANT_N` in rust/mode_a/src/grids.rs is to be removed.
