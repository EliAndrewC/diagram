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
- [ ] T174 the Agent-dispatch hook's step-back check runs the mirror's build (checkpoint.rs SWITCH = dev/step-back.json) against the coordinator's tree, which holds staging's move of the switch to docs/settings/step-back.json, so it finds no suspension and refuses every builder dispatch with 'the feature's hour is up' while make step-back (the tree's own build) says the step-back is suspended since 2026-10-21 - read the switch at both paths during a move, or run the hook's build from the tree it judges
      research: rendering
- [ ] T175 the lane batches a repair's hand-in without the ejected commit it builds on: 484 T13's repair r369 handed in 91b6941ba5 on top of the ejected b39f875c33, lane-323 carried 91b6941ba5 alone and conflicted (r371), and r371's hand-in cannot carry both because staging already holds them - when a hand-in builds on an ejected commit, carry the ejected commit with it, in order, or refuse the batch naming it
      research: rendering
- [ ] T176 the lane left the staged setting while the switch record moved: from lane-321 (2026-12-08 11:15Z) every batch line lacks mode snapshot (lane-312..320 had it), so b39f875c33, 2b40db8c4f and 91b6941ba5 (base staged) were batched one commit at a time as origin hand-ins - 484 T13 moved dev/switches.json to docs/settings/switches.json, the coordinator tree has the new path, the mirror /diagram the old, and l7r_shared::tiers::record (rust/guard/shared/src/tiers.rs) reads a missing file as an empty record, so hand_in_base fell to its default origin with no word (runner/run.rs step, snapshot::staged) - a missing switch record should refuse or say so, and the runner's switch_home should be read from the tree whose layout matches its build
      research: rendering
- [ ] T177 the tier review of batch lane-324: finding f384 (edge, on f0f39fff28, 477 T175; carried, not fixed in place, 468 T165) - `chained` never consults `make repair-moot`. A moot answers a repair whose change is already on origin/main, but `state_by` asks about ejection before landing and reads no `moot` line, so the dependency stays `Ejected(r)`. A hand-in built on it then waits for good, and the cut holds every later hand-in out of the lane, where before this commit it would have been carried and most likely landed; 470 T36's tier wait lifts on a moot. Fix: in `chained`, treat a dependency whose `Ejected` repair `lane_log::mooted`/`moots` answers, read from the pool `step` already holds, like a landed one (it adds nothing), and add a test.
      research: rendering
- [ ] T178 the tier review of batch lane-324: finding f385 (edge, on f0f39fff28, 477 T175; carried, not fixed in place, 468 T165) - `chained` carries a `Superseded` dependency ahead on the strength of `superseded_all`, which only says a later hand-in of its task exists in the pool. That is not "its repair is in", the reason the decision gives for carrying it. If that later hand-in is not in this batch (put off by `held::put_off`, cut behind a held hand-in by `form`'s `take_while`, or itself ejected), the ejected change is carried with nothing to answer its red, and is ejected again with its dependent. Fix: carry a superseded dependency ahead only when a hand-in superseding it is in this batch (the formed list or already carried), otherwise make the dependent wait as for any other state; add a test with the repair put off.
      research: rendering
- [ ] T179 the other readers of docs/settings/switches.json still read a record missing from a tree of this project as unset, as T174/T176 did: l7r_shared::switches::research (research reads open while the GM deferred it - research_switch_hooks.rs reads it from switch_home), l7r_gate_core::cohort::port_mode (rust-only) and ci/switches.rs - each should ask l7r_shared::settings::missing (T174) and say or refuse
      research: rendering
