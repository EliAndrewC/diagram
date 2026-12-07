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
- [ ] T54 the tier review of batch lane-257: finding f326 (edge, on 4dc6cc4d78, 477 T48; carried, not fixed in place, 468 T165) - `spend` marks a waiting Bash record landed as soon as its file differs from `HEAD`, whoever changed it. Case: a spec agent's command names a path it never writes, and the main session edits that same file within `GRACE`. The record turns landed and the session's own edit is then held as the agent's until a commit takes the file, with no time limit. That breaks the decision's stated "held at most that long" and refuses good work. Fix: settle each Bash record when its own call ends (by id, at that call's PostToolUse): drop it if the file still matches `HEAD`, otherwise mark it landed. Keep `GRACE` only as the backstop for a call moved to the background. Pin it with a case where the command leaves the file alone and the session edits it.
      research: rendering
- [ ] T55 the tier review of batch lane-257: finding f327 (edge, on a162cefb0a, 477 T51; carried, not fixed in place, 468 T165) - T51's task line names "a false guard-write for make-only" for a pair joined onto a temp or parameter root. The commit leaves it, its test pins the by-name count, it is not filed past T53, and binding resolution was declined as "new machinery", which is cost rather than a reason. Fix: under make-only, resolve the pair by its root's binding (`Path.home()`, `tempfile` or a function parameter: unplaced; a root computed from the repository: still counted), or file it as an open task of 477.
      research: rendering
- [x] T56 Ruled 2026-12-07 by the coordinating session, no change: both roots stay counted under make-only (fail-closed). ~/.claude/settings.json is the GM's own host file, a guard file by name, and a run that may write it is refused unless escaped (T52); a parameter or home root the reader cannot place is therefore read as naming it. Only temp roots are unplaced (T55). The original line: 477 T55 left a pair joined onto Path.home() or a function parameter counted by name under make-only (rust/guard/shared/src/tree/program/root.rs), against T55's task line asking them unplaced: ~/.claude/settings.json is a guard file by name (shared/src/guard_files.rs named, guard_file_hooks' scratch note) and issue_watch.py install's settings = home / '.claude' / 'settings.json' has home a parameter, which T52 keeps refused; rule whether either root should be unplaced (and T52's refusal held another way) or the counting stands
      research: rendering
- [ ] T57 [bugfix] no make target closes a filed task by a ruling with no code change: 477 T56 (2026-12-07) was ticked by a hand edit of tasks.md under COORDINATOR_EDIT_OK, as 476's T034 'Withdrawn' was; add make task-rule F= T= RULING="<why, two words or more>" that ticks the box with 'Ruled <date> by <who>, no change: <why>. The original line: ...', commits it alone and files it, and refuses an empty or one-word ruling
      research: rendering
- [ ] T58 the tier review of batch lane-258: finding f328 (edge, on a2a1881bd4, 477 T55; carried, not fixed in place, 468 T165) - `scratch_rooted` (rust/guard/shared/src/tree/program/root.rs) unplaces a literal joined onto a temporary directory even when that literal is absolute, e.g. `Path(d) / '/diagram/.claude/settings.json'`, a pair whose first literal is absolute, or `Path(d, '/abs')` / `os.path.join(d, '/abs')`. Pathlib and `os.path.join` drop the root at an absolute part, so the write lands on the real guard file and fail-closed make-only now misses it. Fix: in `each()`, skip `scratch_rooted` when the literal (or the pair's first literal) starts with `/`, or make `operand` return `None` for such a literal, and add the absolute case to the test's still-counted list.
      research: rendering
- [ ] T59 [bugfix] make plan-section T=D<n> answers 'no decision of that id' for a decision written as a bullet (- **D5 <title>.** ...), the form of 27 decisions in specs/479-process-idents/plan.md and of 49 plan.md files (50 use a heading): 479 T01's builder (report /diagram/.git/l7r-reports/479-T01.md, 2026-12-07) could not read D1 or D5 and worked from its task section's wording alone; read a bullet decision from its line to the next bullet decision or heading, and CITED=1 includes the bullet decisions a task's section names
      research: rendering
