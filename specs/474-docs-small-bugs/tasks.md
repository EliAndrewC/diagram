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

- [ ] T51 the tier review of batch lane-124: the fix-up ee42b338c8's own finding f176 (prose, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - In rust/gate/crates/lane/src/dispatch/builder/tier/tests.rs, `env_of` and its test were put between `within`'s doc line and `within`. So "Whether `done` holds within five seconds, asked every 20 ms." now documents `env_of`, and `within` has no doc. Move `env_of`, with its own doc line and its test, above that line, so the line stays on `within`.
      research: rendering
