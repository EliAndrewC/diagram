# Tasks - feature 470, builder throughput: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, the pool trees, pre-warm, build slots, briefs and handouts, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 470 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `470 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T12 (462 T398) (451 T398) make builder-tree refuses a handout for a task whose done commit is not yet carried: after make builder-done (451 T394) a task's closing half handed a tree before the build half's carry starts at the clone's HEAD without that work, and make builder-done refuses only at that builder's end; rust/gate/crates/task/src/builder_tree.rs (take) asks builder_done.rs's uncarried refs (refs/l7r/done/<feature>-<task>) and prints the make carry to run first
      research: rendering
- [ ] T13 (462 T484) (451 T484) a builder briefed by hand with no STOP POINT line and no pool tree still passes builder-brief-hooks into the session clone (found by T353, 2026-11-27): of the 357 ad-hoc dispatches of 2026-11-20..27 that wrote source naming no pool tree (dev/measurements/2026-11-27/builder-brief-clone/t353-week.tsv), T353's STOP POINT rule (rust/guard/src/guards/builder_brief_hooks.rs) refuses 23 and misses 334 - 331 before the line existed, 3 after it (P15 cascade and the barracks Guesses tab in the clone, T250 batch 3 in a hand worktree); none since the pool landed. Hold the clone's builder another way that refuses no reader (an Agent dispatch whose own agent then edits the clone, judged at its first Edit/Write by context_cap_hooks' dispatch record, or the clone's own edits refused to a subagent with no marker), or record why not from a week of dispatches since the pool
      research: rendering
- [ ] T14 (462 T540) the session's clone and its pool trees named in the industry's shape once one session coordinates (the GM 2026-11-27, request.md: clones 'named for session titles' are 'weird historical legacy'; one session is now the convention, feature 459 deferred): one fixed clone name in place of the session's (scripts/sync-with-main.sh, the clone-sync guard's resolve, shared::session), the pool trees renamed to match with each tree's build cache directory moved with it (caches are keyed by the tree's basename, so a rename without the move costs every tree a cold build, 15 to 30 min each), the done refs refs/l7r/done/<f>-<t> given a branch-shaped name the branch guard allows (refs/heads/task/<f>-<t>), and the 'an unnamed session asks the GM to /rename' rule dropped; lands after feature 461's phase 4 (land-alone and the clone's own landings retired), so the rename touches the fewest places
      research: rendering
- [ ] T15 (462 T616) a SendMessage carrying a BUILDER-BRIEF marker while the builder-reuse knob is fresh is refused by nothing (builder_brief_hooks.rs reads Agent dispatches only), so the knob's value is held by the doc alone (scripts/container/builder-brief.md, 462 T588); a guard of its own, two builders
      research: rendering
- [ ] T20 [measurement] why a pre-warm's cargo test/lint of rust/guard sat 5h36m in one build on 2026-12-01 (diagram-backlog-t270, its slot-tell at 17:24:46Z, no prewarm Phase line after; its pre-warm before at 17:24:43Z rust/gate/crates/core exited 101): T18 bounds and kills such a build at L7R_PREWARM_HUNG (rust/gate/crates/rustc/src/rustc/prewarm.rs) but the cause - a lock wait, a rustc hang - was never read; on the next hung kill, read its /proc (wchan, children, cargo's lock files) before the kill
      research: rendering
- [ ] T24 [bugfix] make builder-brief's scratch prefix names the task alone ('Prefix scratch files t01-'), so two features' same-numbered tasks share scratch files: 471 T01 and 473 T01, briefed side by side on 2026-12-02, wrote into the same t01-*.log (473 T01's builder) - the prefix carries the feature (471-t01-), as a repair's brief already does (464-t169-)
      research: rendering
- [ ] T21 (470 T06 part 2, split out as a second mechanism) a background writer the session launches - a page session (make page-session), any agent that edits - gets a pool tree as a builder does, and builder-confine-hooks (rust/guard/src/guards/builder_confine_hooks.rs, which confines only a BUILDER-BRIEF marker today) confines it to that tree: measure first what a page session needs there that a builder does not (the built record, make record; the archive, make archive-find) and how its brief would carry the marker; then note in specs/455-*/ where a page session runs (answers 455's open question; change nothing else in 455)
      research: rendering
- [ ] T23 shared::tree::program names a Python literal written when the program writes anything, though the literal is only read through a loop variable: for path in ["/home/agent/.claude/projects/x.jsonl"]: open(path) beside json.dump(out, open("t.json","w")) is a write of the transcript (rust/guard/shared/src/tree/program/uses.rs) - 470 T06's replay: 1 of its 3 remaining builder-confine refusals (agent a40c2e70, 2026-12-01); the coordinator and make-only read the same reader (467's domain)
      research: rendering
