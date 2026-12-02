# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T72 [bugfix] the pulls-of-main tasks driver (rust/gate/crates/land/src/land/carry/pull_tasks.rs, keep_both) keeps an open box and its withdrawal both where each side added one in one hunk - 468 T70 fixed taken::again, which the carry and hand-in run, not the driver; found 2026-12-02 reading T70's paths, no instance seen
      research: rendering
- [ ] T73 the lane applies cargo clippy --fix's machine fixes before it asks a fix-up builder for lint (proposed in 464 T145; escalation-check 2026-12-02 against the GM's 462 request.md lines 93 and 108): every develop-to-main batch from lane-84 to lane-91 went red on lint at attempt 1 (rust/gate and its crates), each costing one fix-up builder of 30 to 75 minutes, the window five of them were superseded in; the lane already reports lint first, so the remaining cost is the builder - let the tier or the batch's gate run clippy --fix (and cargo fmt) on the batch's crates, commit the result as the fix-up's head start, and ask a builder only for what is left
      research: rendering
- [ ] T74 [bugfix] a pull of main keeps a withdrawn task's unfilled plan stub the other side added: plan.md has no merge driver (.gitattributes names none), so T72's withdrawn_once (rust/gate/crates/land/src/land/carry/taken.rs) settles the box in tasks.md but not the stub taken::unstubbed drops on a carry and a hand-in (468 T70; T67's 29-line stub was put back by hand there); found 2026-12-02 building T72, no instance seen on a pull
      research: rendering
- [ ] T75 [blocking] 468 T74's new test trips the pipe-race check and holds the correctness tier red (check-670, 2026-12-02): tests/hooks/test-sync-with-main.sh:992 pipes 'git -C "$D/github.git" show main:specs/468-x/plan.md | grep -q T68', which under pipefail reads a present line absent when the writer dies of SIGPIPE (451 T253) - grep a here-string instead (in a suite: seen VAR -q <pattern>); the tier's bisection blames 475 T02 (7207d05bfe) and cannot eject it, so develop stays at afb96f990e until this lands (the round arbiter, ask:tier-475-T02-stuck: a red other than the two r141 fixes takes its own repair)
      research: rendering
- [ ] T76 [bugfix] a correctness-tier bisection that ends on a change it cannot eject repeats each check (check-669, -670, -671 on 2026-12-02 each ended on 475 T02 7207d05bfe, 'which it cannot eject ... a flaky red?'), so develop holds at afb96f990e while the real reds (468 T74's pipe-race line, lint in land/measure/task) sit later on staging; when the blamed change cannot be ejected, the tier should name each red's own source (a pipe-race or lint line names its file, the commit that last touched it), ask the round arbiter once, and stop re-running the same snapshot
      research: rendering
