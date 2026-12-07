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
- [ ] T139 builders grep plan.md though the brief says to read plan sections by make plan-section only: 481 T14 and T17 each ran one recursive grep over specs/481-guard-process-idents/plan.md on 2026-12-07 (both self-reported, nothing edited from it) - a PreToolUse refusal in a builder tree for Grep/Read/grep/sed/cat over specs/*/plan.md and plan-done.md, naming make plan-section T=, would close it
      research: rendering
- [ ] T140 lane: a tier-review finding whose text ends in a colon before a list is stored and carried cut at the colon - lane-286's f363 (findings.jsonl text ends 'did not cite in:') became 481 T24's task line cut there, with a stray line 'research: rendering' below the box in specs/481-guard-process-idents/tasks.md; keep the finding's following list lines in its text, write the carried box as one line, and repair 481 T24's line
      research: rendering
- [ ] T141 the tier review of batch lane-291: finding f365 (edge, on 68e1d5a17f, 477 T139; carried, not fixed in place, 468 T165) - The plan guard still lets a builder read the archived plan files (`archive/plan-done/`) through a recursive search. The guard's own doc counts those files as plan files, and `served()` looks them up, so `make plan-section` serves them. But `reached()` only maps `specs/` or a feature's directory to a plan path. So `grep -rn x specs/481-x/archive` and `grep -rn x specs/481-x/archive/plan-done` (no trailing slash) both pass, and both print archived plan lines. The new test `a_glob_or_a_recursive_search_of_a_spec_directory_reads_its_plan` pins the first one as passing. Fix: make a recursive search, or a Grep-tool search, of `<feature>/archive` or `<feature>/archive/plan-done` count as a read of `<feature>/archive/plan-done/*`, judged by `served` as other plan reads are. Then move `grep -rn x specs/481-x/archive` from the test's passing list to its refused list.
      research: rendering
