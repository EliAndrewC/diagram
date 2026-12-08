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
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first
      research: rendering
- [ ] T158 the tier review of batch lane-295: finding f371 (edge, on 0cf2a4e402, 477 T156; carried, not fixed in place, 468 T165) - `ejects()` in `rust/gate/crates/lane/src/end/eject.rs` treats an eject word as negated only when the word just before it is `not`, `never`, `no` or `don't`. So a ruling that says to keep a change still counts as ejecting it: "Re-run without ejecting 454 T15", "Rather than ejecting 454 T15, ...", "no need to eject 454 T15" (the word before is `to`), and "Eject neither 454 T15 nor 477 T141" all return true for 454 T15. That is the wrong-change eject the guard exists to stop, and the Decisions' claim that it "errs toward refusing" is false here. Fix: accept only an eject word that starts its clause as a command, optionally after an item marker like "(1)". Otherwise, treat any negating word earlier in the clause as negation (add `without`, `rather`, `instead`, `neither`, `nor`, `need`, `nothing`). Pin each of these four phrasings as refused.
      research: rendering
- [ ] T159 a task whose work a lane fix-up or repair already built stays open and is handed out: 481 T22 (guard message ff8983905809d86d, reviewed in lane-283 fix-up r342 beed8e9b3e) and 481 T07a (built by T07's rebuild under repair r341, 4ef51085d7) each cost a builder a handout before it withdrew them (657b3cf132, c3d7624a5d) - have a fix-up or repair that does a filed task's work tick or withdraw that box, or builder-next pass over a box whose verify line already holds
      research: rendering
- [ ] T160 the tier review of batch lane-297: finding f372 (edge, on 40eac9b031, 477 T158; carried, not fixed in place, 468 T165) - `ejects()` still ejects a task when the ruling names it only to leave it out. "Eject everything except 454 T15", "Eject 477 T141 except 454 T15" and "Eject 477 T141 to keep 454 T15" each return true for 454 T15. The cause: `names_batch` (rust/gate/crates/lane/src/end.rs:57) only checks whether the text from the eject word up to the task contains `454 t15`, and `except`, `excluding`, `other`, `apart`, `save`, `keep`/`keeping` and `leave`/`leaving` are not in `NEGATING`. This is the same keep-read-as-eject case T158 exists to close, so the Decisions' "errs toward refusing" does not hold for these phrasings. Fix: add these exclusion and keep words to `NEGATING`, and pin "Eject everything except 454 T15" and "Eject 477 T141 to keep 454 T15" as refused in `a_ruling_that_keeps_the_change_in_other_words_does_not_eject_it`.
      research: rendering
