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

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
- `tasks/09-t514-to-t569.md`
- `tasks/10-t570.md`
- `tasks/11-t567-to-t612.md`
- `tasks/12-t621.md`
- `tasks/13-t620-to-t623.md`
- `tasks/14-t624-to-t626.md`
- `tasks/15-t627-to-t629.md`
- `tasks/16-t630-to-t633.md`
- `tasks/17-t636.md`
- `tasks/18-t637.md`
- `tasks/19-t640.md`
- `tasks/20-t643.md`
- `tasks/21-t644.md`
- `tasks/21-t644-to-t645.md`
- `tasks/22-t648.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T646 [detection] [kind: local/tooling] a lane attempt whose runner died is never ended by the lane (477 T625's first half, left by its arbiter fix): memguard killed lane-551's runner at 2026-12-16 14:24Z, its gate ended red 14:53Z with no run line written, the batch deadlocked until make lane-end at 15:18Z - the restarted runner adopts an orphaned attempt (its attempt log ended, the pid that started it gone: the last lane start line before the attempt's lines): reads its result from the attempt log and writes the run line itself, or re-runs the gate; in rust/gate/crates/lane/src/runner/; with a test that kills the runner mid-gate. T625 (later.rs running()) only stopped the fix-up hand-in waiting on it
      research: rendering
- [ ] T650 [kind: local/tooling] request.md lacks the GM's words that 477 T589's ALSO quotes (2026-12-16 ~16:2xZ 'won't that cause the same issue? ... should the plan itself perhaps be split into multiple files?' and ~16:3xZ 'do we need the task numbers if we have unique IDs?'), so make decide on T589 refuses its box (the quote rule, 451 T308); also the T589 amendments 8dff008b2a and ffc4cc7c7c appended that text to all 63 lines of tasks.md and its parts (stripped by repair r577) - append the GM's words verbatim to specs/477-lane-builder-followups/request.md, and find the amendment step that edited every line
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
