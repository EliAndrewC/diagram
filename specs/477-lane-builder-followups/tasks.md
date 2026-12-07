# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T141 the tier review of batch lane-291: finding f365 (edge, on 68e1d5a17f, 477 T139; carried, not fixed in place, 468 T165) - The plan guard still lets a builder read the archived plan files (`archive/plan-done/`) through a recursive search. The guard's own doc counts those files as plan files, and `served()` looks them up, so `make plan-section` serves them. But `reached()` only maps `specs/` or a feature's directory to a plan path. So `grep -rn x specs/481-x/archive` and `grep -rn x specs/481-x/archive/plan-done` (no trailing slash) both pass, and both print archived plan lines. The new test `a_glob_or_a_recursive_search_of_a_spec_directory_reads_its_plan` pins the first one as passing. Fix: make a recursive search, or a Grep-tool search, of `<feature>/archive` or `<feature>/archive/plan-done` count as a read of `<feature>/archive/plan-done/*`, judged by `served` as other plan reads are. Then move `grep -rn x specs/481-x/archive` from the test's passing list to its refused list.
      research: rendering
- [ ] T142 the tier review of batch lane-292: finding f366 (edge, on d8ac70084e, 477 T141; carried, not fixed in place, 468 T165) - A Grep-tool search of the archive is refused only when its glob matches the sample name `001-T1-T9.md` (`plan.rs`, `read()`, `glob_is(last, "001-T1-T9.md")`). Any glob that names a particular archived file therefore gets through. For example, `Grep(path=specs/481-x/archive/plan-done, glob="013-*", output_mode=content)` or `glob="*T17*"` prints archived plan lines and nothing refuses it. That is exactly how the guard's own doc says builders searched "another feature's archived plan for an earlier task's figure". T141 says any Grep-tool search of `<feature>/archive` or `archive/plan-done` counts as a read of `<feature>/archive/plan-done/*`. Fix: check the glob against the names actually in that `archive/plan-done`, or count every glob that does not rule out `.md` files. Pin `glob="013-*"` as refused beside the `*.rs` case that passes.
      research: rendering
- [ ] T143 make file-staged FILES=<paths> whose paths are already committed fails as 'git commit -q -m <MSG> failed: HEAD detached from <sha>' (Makefile:971), which hides that nothing was left to commit - say the paths are already committed and file the commit as plain make file-staged would
      research: rendering
- [ ] T144 a page-session brief a builder hands in (454 T20's c8-check.md, f7e776d086) reaches staging but never the pages tree, which scripts/sync-with-main.sh sync-in takes from main alone - starting C8 took a hand sync and cherry-pick; let make page-session take a BRIEF= named on staging or develop into the pages tree itself
      research: rendering
- [ ] T145 scripts/sync-with-main.sh sync-in of the pages tree stopped on a specs/477-lane-builder-followups/plan.md conflict merge-archive left unresolved: main had archived T139's section (its plan-archive marker), the pages tree's staging side still held T139's open section beside T141's new one - merge-archive should take the marker over a section plan-done.md holds and keep the other side's new sections
      research: rendering
- [ ] T146 lane: a record-gate refusal naming no change of the batch (lane-292, 3 attempts) stops the runner, and every later hand-in starts it again into the same refusal - a hand lane-hold, lane-end and lane-release (ask:lane-292-record-gate) took 13 min; have the runner keep such a batch waiting until record-owed answers what it named, and give make lane an eject of one change (none exists by hand)
      research: rendering
- [ ] T147 the page-session queue's end filing (l7r-gate land --file-pages) stopped on a merge with staging (C8's run-2b44f498: c8-checks.md added both sides, 477 plan.md and tasks.md hunks) and left no retry route - make file-staged there refuses and names the queue's end; the coordinator merged by hand and ran scripts/gates/l7r-gate.sh land --file-pages; give that door a make target and resolve a briefs/*-checks.md stub the session appended to by its side
      research: rendering
- [ ] T148 scripts/sync-with-main.sh's MERGE_ARCHIVE comment (line ~141) still says merge-archive finishes archive paths only; 477 T145 (7c456e0b83) made it take a plan-done.md section's archive marker and keep the other side's new sections
      research: rendering
