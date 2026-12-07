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
- [ ] T136 two repairs filed for one merge of main: the lane's r339 (lane-282: develop's snapshot efa8ec9c88 not merge-clean with origin/main 7518ab69c0) and the correctness tier's runner-owned r337/r340 (its own take of main), so a builder spent 13 minutes on r339 and was refused at hand-in when r340's merge 287c3263b3 had already answered it; the lane should not file an integrate repair for a main take the correctness tier owns or has open, and builder-next should not offer one
      research: rendering
- [ ] T137 the tier review of batch lane-283: finding f358 (edge, on 96c04310f9, 477 T128; carried, not fixed in place, 468 T165) - `hookrun.sh --stored` falls back to a suite's newest keyed rendering in the common dir's `hooks-test/rendered` without computing its key (the commit calls this a GUESS). That rendering can come from another tree's content, so `SUITE=<guard>` judges wordings this tree no longer renders. A guard's new wording that the other suite renders here is never judged, while its old one is. It has happened: ba4d3d828f's Decisions record `--stored` judging checks-hooks' and workflow-hooks' stale renderings from another tree, with the old wordings, until that builder ran those suites in its own store. Fix: use a fallback file only where its key is that suite's key at this tree's content. Otherwise name each other suite the guard's renderings come from, with `make guard-messages SUITE=<that suite>` to run here, and never owe or clear a review on an unkeyed guess. An unkeyed guess may only keep rows under `PRUNE=1`.
      research: rendering
- [ ] T138 the tier review of batch lane-283: finding f359 (edge, on 51345e5a15, 477 T127; carried, not fixed in place, 468 T165) - `runner/run/unowned.rs` ends the snapshot batch when any refusal row contains `AT_DEVELOP`, and says "no run of it can pass ... nothing is the session's to do". But `at_develop::said`'s line counts only the M units answered at develop's content, beside `record-owed`'s first line of N units owed, and the refusal can list other rows too. With N > M, or another refusal row, units unanswered anywhere are still owed and the sentence is false. Those units surface only after develop's next snapshot re-forms the batch and is refused again. Fix: end the batch with that wording only where every owed unit carries `AT_DEVELOP` (M equals N) and no other refusal row stands. Otherwise keep the existing stop, naming the units answered at develop beside the rest.
      research: rendering
