# Tasks - feature 462, the efficiency backlog: feature 451's deferred tasks, carried on after it closes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-005), `request.md`; feature 451's `tasks.md`, `plan.md` and `request.md`, which these tasks came from.

**Moved from 451 on 2026-11-27** (spec FR-002): every open 451 task outside its closing set (FR-001) and outside what feature 461
takes over (FR-003), 100 boxes, each keeping its 451 id as its own id here and naming it in its text, `(451 T<n>)`, its plan
section(s) moved unchanged into this feature's `plan.md` (but 451's own `plan-archive` markers, which stay in 451's). Each 451 box was
closed there at the move with a pointer here. **A bare `T<n>` in a moved line or section means 451's task of that number**: a moved
task here keeps that number, and one still in 451 (ticked, in `tasks-done.md`, or in its closing set) is read there; a D-number, an
FR or an SC a moved section names is 451's (its `plan.md`, `spec.md`). 451 T302 moved for its parts 2 and 3 only: its part 1 is closed
by 461 T03, its part 4 taken over by 461 T30.

**New filings** go here (spec FR-001: the closing set is fixed), through `make task-add F=462`, which gives the next id past this
file's highest box (T535 on, the moved boxes ending at T534): the bare-`T<n>` rule above covers the moved text, and a task filed here
from T535 on is 462's own, never 451's closing-set task of that number. A task that belongs to the
process-reviewer feature moves there once that feature is filed (FR-005).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

**Moved to 467-474 on 2026-12-01** (462 T645; the GM 2026-12-01: "split out 466 into 8 different features, one for each of those categories"): every box open here but the ten `[bugfix]` tasks in flight (T607, T630, T631, T635-T641) and T645 itself, each whole - its line, continuation lines and plan section(s) - renumbered T01.. in its feature's `tasks.md` and `plan.md`, its box here ticked with the pointer `moved to <feature> T<n>`; 451's duplicates T329 (= T326) and T330 (= T327) moved once, the other withdrawn. 467 guard and hook correctness, 468 the landing, lane and tier pipeline, 469 flaky and red tests, 470 builder throughput, 471 the measurement and reporting tools, 472 measurement trials and performance, 473 disk and scratch hygiene, 474 docs, records, wording and small bugs. New filings go to those features.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T647 git starts still unretried and read-as-empty after T640: 16 Command::new("git") starts in rust/guard/shared/src (14 files; T640 routed only speckit::marks::places and speckit::tasks::all_text_at through l7r_shared::spawn), and the task crate's lib.rs git and builder_done.rs git callers that read stdout alone (a start whose 3 tries all failed reads as empty output, though the code is None or ok false); give stdout readers the start's error (lib.rs git_out) where an empty answer steers a write, observed 2026-12-01, method: grep
      research: rendering
- [ ] T649 the task crate's other stdout-only git readers after T647: builder_done::dones (for-each-ref; an unstarted read hands out a tree that builds on no done commit), builder_tree/keep.rs conflict_kept's unmerged list after the resolve door (an unstarted read says the conflict resolved), builder_tree/standing.rs worktree list, builder_tree/large.rs config read; and l7r_shared::tool's taken/within_by (flock) and iso.rs date starts, still unretried; observed 2026-12-02, method: grep of git( callers destructuring (_, out) in rust/gate/crates/task/src
      research: rendering
- [ ] T650 [bugfix] Finish 462 T647's git-did-not-start reads (lane-103's tier review, red on scope, 2026-12-02; the fix-up went with the batch superseded): builder_done::dones reads git's output alone, so a git that never starts gives handout_waits no done commits and the handout goes ahead without that commit's work; keep.rs conflict_kept returns Ok when the resolve step exits 0 and the second unmerged read returns nothing, so an unstarted read reports an unresolved conflict resolved. Both go through crate::spawn and report a git that did not start, each with a test
      research: rendering
