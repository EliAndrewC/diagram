# Tasks - feature 474, docs, records, wording and small bugs: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 21 boxes, docs, records, wording and small bugs, renumbered T01 to T21 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 474 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `474 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling but three: 474 T05 may drop the refusal in `rust/phases/src/seat/margins.rs`, which is placement code
(`docs/reviews.md`, The declaration), or may amend 0058's drawing page; 474 T09 labels a sentence on 0222's drawing page; 474 T11
adds passages to 0140 and 0001. Every task's `research:` line is as it moved from 462. A task whose files include a HELD file
(`rust/guard/src/**` but its tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs
`make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: every task but T05 changes no map feature, sheet, glyph or placement rule; T09 and T11 change research pages (0222; 0140
  and 0001) in page sessions, and T05 may amend 0058. T05 changes placement code only if it drops the refusal in
  `rust/phases/src/seat/margins.rs`; it then adds its own occasion line, naming itself, before its push (`docs/reviews.md`, The
  declaration).

## Tasks

- [ ] T18 (462 T368) (451 T368) a string that only names include_str! is read as a compiled-in path (found by T347, 2026-11-26): rust/gate/crates/rustc/src/rustc/kept.rs INCLUDE matches the macro's name inside a string literal, so rust/gate/crates/core/src/build.rs (which lists the macros as strings) gives its crate a compiled-in file named ', ' with an empty id in every test and coverage key and in the small lane's key - harmless today (an empty id never moves; T347 stopped such a path spanning lines, which had moved keys after each rebuild of the checks) but a file really compiled in through a macro written across a string would be missed the same way: read the includes from code::code_text's tokens outside string literals
      research: rendering
- [x] T20 (462 T534) (451 T534) reviews' prereq reads the one-shot label case-sensitively where spec-lint reads it in any case: rust/gate/crates/reviews/src/reviews/prereq.rs's own ONE_SHOT is r'\bobserved \d{4}-\d{2}-\d{2}\b' where core's (rust/gate/crates/core/src/checks.rs) is (?i), so a figure labeled 'Observed 2026-11-27, method: ...' passes spec-lint and the push but is listed unresolved in a review dispatch's prerequisite check - use core's ONE_SHOT there, pinned by a test (found by 451 T519) Withdrawn 2026-12-03: built by 461 T185 (026c5c7b33); prereq/tests.rs:640 pins it
      research: rendering
- [ ] T21 (462 T634) the tier review of batch lane-64: the fix-up 02e4bf4fca's own finding f101 (prose, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - Two statements still describe `--touched` the old way. (1) The module doc of `rust/gate/crates/land/src/land/hand_in/spec_lint.rs`, which the commit did not touch, still says the lint runs "over the WHOLE of each spec file the work touches (`--touched`, against the base the work was applied onto, `L7R_DELTA_BASE`)". After this fix-up, `--touched` removes what `git merge-base HEAD origin/main` holds and uses `L7R_DELTA_BASE` only to pick which files count as touched. (2) The task line for 462 T629 (`specs/462-efficiency-backlog/tasks.md:261`) still says "make builder-checks runs spec-lint --delta on the spec files the hand-in touches". The code runs `--touched`, and someone who follows the line literally in a builder tree gets the develop-based removal that missed the 358 T03 case. Fix: in the module doc, say the whole of each touched file minus what main's merge base already holds in it, with `L7R_DELTA_BASE` choosing the touched files and never the base that is removed. Restate T629's line to name `--touched` and the same rule.
      research: rendering
- [ ] T49 tests/hooks/test-l7r-guard.sh: other clock-bound cases flake under bursty load (24 runs each, cpus bursting 0/16 burners): 'link failure, heal that never takes: three builds over three calls' 4/24 old 2/24 new (got 4), 'locked: no wait on another call's build' 2/24 (same 3x calibrated bound as T48's case), 'link failure, cargo's lock held: inside the limit' (2.5 s hard bound) 1/24 each, 'edited mid-build' x2 and 'a good binary, stale, another build running: no wait' 1/24 - read events, not clocks, as 474 T48 / 469 T14; harness 474-t48-burst.sh in the shared scratchpad
      research: rendering
- [ ] T50 Relabel the country shrine's dedication knob in docs/building-programs.md: impl-drift (2026-12-02) ruled it MISLABELED - it decides which kami the shrine serves and so its furniture, so its claim is the question claim research/questions/0222-inside-a-village-shrines-precinct-halls-basin-sacred-tree-and-offerings-keidai.drawing.html#shrine-s-dedication-named (no default, each plan names its own), only the name written at the sanctuary being a map drawing convention; and cite research/questions/0221-the-country-monk-who-keeps-a-village-shrine-and-their-dwelling-kuri.drawing.html for the hall-and-dwelling form knob, which rests on it uncited (claims-checked dropped that cite)
      research: rendering
- [ ] T51 the tier review of batch lane-124: the fix-up ee42b338c8's own finding f176 (prose, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - In rust/gate/crates/lane/src/dispatch/builder/tier/tests.rs, `env_of` and its test were put between `within`'s doc line and `within`. So "Whether `done` holds within five seconds, asked every 20 ms." now documents `env_of`, and `within` has no doc. Move `env_of`, with its own doc line and its test, above that line, so the line stays on `within`.
      research: rendering
