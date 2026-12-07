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
- [ ] T44 [bugfix] a held-back filing from a held tree (land --file-onto-staging, file_staged.rs's file_from) leaves the clone at its own commit, so a file it filed beside the held directory and the clone changes again still conflicts at the next make file-staged: 477 T41's merge commit (held::kept) is made for the clone's own filings only, file_from leaving the clone untouched
      research: rendering
- [ ] T45 the guards and hooks run develop's copy, not main's (the GM 2026-12-07: 'Most of the project uses develop, so my intuition is we should use develop as well for guards and hooks ... does it make sense to switch it over for now until it gets reviewed later?'; the process reviewer later judges it as HOOK_AND_GUARD_BRANCH): scripts/hooks/l7r-hook runs the /diagram mirror's (main's) copy first (449 R6), so a guard fix waits for validation (2026-12-07: T33, T37, T38 waited behind a 2h40m stall); give the hooks a develop copy refreshed at each promotion, and fall back to main's copy when develop's guard build fails or a guard crashes, so one bad promotion cannot lock every session out; record the decision, its numbers and what reopens it in docs/process-decisions.md; pin the fallback with a broken develop build
      research: rendering
- [ ] T46 [bugfix] the guard-file guard reads RUNNING a script under ~/.claude/hooks as WRITING a guard file: python3 ~/.claude/hooks/issue_watch.py <cmd> (the user's GitHub issue tool, which only reads and posts issues) was BLOCKED as 'a GUARD FILE written from a shell command' (2026-12-07, four times, each passed only with GUARD_EDIT_OK), and so was a Read-like cat of .claude/issue-watch.json beside it; a command that runs or reads a guard-path file is no write - refuse only a redirect, tee, cp, mv, sed -i or similar whose target is the guard file
      research: rendering
