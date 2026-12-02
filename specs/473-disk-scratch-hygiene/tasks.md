# Tasks - feature 473, disk and scratch hygiene: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, the scratch sweeps, the archive split, the clone's .git size, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 473 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `473 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T07 (462 T552) The scratch sweep's /tmp root is the real /tmp whatever HOME says (scratch_sweep_hooks.rs Config::from_env: tmp and root default to /tmp and /tmp/claude-<uid>, state and sessions to HOME): a guard run with a moved HOME (tests/hooks/parts.sh gives each part its own) and no L7R_SELF_CHECK on a UserPromptSubmit finds no stamp, starts a real detached sweep, and judges the real /tmp and session root with an EMPTY session registry and no transcripts - not observed, read from the code by 462 T301's builder; since T301 widened the /tmp rule that sweep could take 2.96 GB of hand-named scratch idle past three days. Measure whether any suite reaches start() so, then default tmp and root to a fixture when HOME is not the real one, or refuse to judge with an unreadable or empty registry
      research: rendering
- [ ] T08 (462 T569) the hooks suites' TMPDIR on the tmpfs too: tests/hooks/hookrun.sh sets each suite's TMPDIR and runs its own leak pin from outside, so it was left on the disk by 462 T565 (which wrapped the Rust runners only, rust/gate/crates/rustc/src/rustc/tmpfs.rs); wrap it the same way (unshare -Urm, a tmpfs, a nested --map-user/--map-group, the listing read by its leak pin), untrialled by T563 - measure the hooks suites before and after
      research: rendering
- [ ] T09 (462 T593) the clone's .git holds 1.8 GB of which 33 MB is checked in (measured 2026-11-29, du over the clone's git directory): reclaim what no reader needs - the 100 MB of loose objects by git gc (3,247 loose, 215 MB packed); .git/review-snapshot's 805 MB (about 90 review units' frozen pages and drawings, 2026-11-23 to 26, up to 60 MB each - drop only units whose verdicts no reader of the review tree still carries: rust/gate/crates/reviews prereq/tree.rs and checkpoint.rs say which are read); .git/l7r-events/449-rust-codebase.jsonl.pre-t168 (27 MB, a pre-migration copy); and keep them reclaimed (a prune step where each is written). Paths: rust/gate/crates/reviews/src/reviews/snapshot.rs, rust/gate/crates/reviews/src/reviews/prereq/tree.rs
      research: rendering
