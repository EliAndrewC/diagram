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
- [ ] T18 [bugfix] pool scheduling: a SCHED_OK set-aside whose reason is a lane repair holding no tree outlives that reason - it lasts 'until the pick changes', and when the repair takes its tree the pick stays the same, so builder-next keeps passing it over and the Stop hook stops offering it while a tree sits free (476 shakedown 2026-12-06: 476 T56 set aside 19:53Z for r291, r291 took its tree ~20:3xZ, T56 idle until the session cleared it 20:5xZ by hand; again 476 T89 for r292). Fix: a set-aside on the repair-holds-no-tree refusal lifts itself when that repair holds a tree (or builder-next re-offers it then); pin both in pool-idle's suite
      research: rendering
- [ ] T19 [bugfix] pool-idle: 477 T18's self-lifting set-aside works only when the SCHED_OK line names the repair's id ('(repair rNNN)'); a line that paraphrases the handout refusal without it still sticks until make pool-hold CLEAR=1 - tooling, not remembering: when an owed repair holds no tree, the Stop hook's pool-idle offer prints the SCHED_OK line to copy with the id in it, and a SCHED_OK citing a repair with no r<n> while one is owed is refused naming the id; pin both in pool-idle's suite
      research: rendering
- [ ] T20 [bugfix] eject_revert.rs foreign() attributes a stacked later hand-in's files to the ejected change: lane-251's eject of 476 T56 (2575b63175) stopped on scripts/sync-with-main.sh and tests/hooks/test-sync-with-main.sh, stops() stacked 476 T98's (11627cd556) revert, then foreign() diffed the whole staged stack (git diff --cached --name-only <tip>) against T56's files alone and worded T98's five files (docs/guards.md, land cheap.rs, cheap/tests/push_parity.rs, hand_in/tests/fixup.rs, parity.rs) as 'the revert of 2575b63175 would touch it, a file 2575b63175 never changed'; the repair brief (r295) listed them as in conflict while its tree held only T56's revert with tests/hooks/test-sync-with-main.sh alone unmerged. Fix: name each path against the stacked revert that brings it (or the stop's own unmerged paths) and list in conflict only what the repair tree holds unmerged; pin with a two-revert stack test. Also: a builder whose repair is ALREADY_BUILT cannot make task-add (its tree must carry no change) - give it a route (report CANDIDATES the session files, as 476 T56's did, named in the refusal)
      research: rendering
- [ ] T21 [bugfix] guard-messages' bundle directory /tmp/l7r-check/guard-messages/ is one shared path: a second make guard-messages SUITE=... BUNDLE=1 (another builder's, in parallel) overwrites the first's MANIFEST.md before its message-check reads it (476 T15's builder worked around it by copying each to scratch) - key the bundle directory per tree or per suite and name it in the command's output; pin with two bundles written back to back
      research: rendering
