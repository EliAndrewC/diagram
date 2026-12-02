# Tasks - feature 467, guard and hook correctness: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 27 boxes, false refusals and misses in the guards (the shell walk, make-only, the Python-program reader, shared::tree, gate-write), renumbered T01 to T27 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 467 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `467 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T55 main's coverage debt make crate-checks names on lane-75's tree and no lane repair named (r120, 2026-12-02): lane review.rs 339, runner/run.rs 297-301, run/fixup.rs 306, fixup/late.rs 40 49 93-99 (468 T40's late reply untested), snapshot/review.rs 404, stream.rs 192 203 286 295, stream/root.rs 32 47 54; guard builder_confine_hooks.rs 59-63 82, spec_commit_hooks.rs 25 lines, readme_hooks/tests.rs 227 231, suite_tools/deps/own/readers.rs 59; guard/shared context.rs 29-46, shape.rs 174-209, tree/bind.rs 12 lines, tree/program/parse.rs 77-80, uses.rs 108 143 155, builder_queue.rs 435, facts.rs 193, freeze.rs 94, tree.rs 253, program.rs 174; measure book/gates.rs 79, book/loops.rs 99, tier_tests.rs 399-400, warm.rs 148; land carry/apply.rs 123, carry/overlap.rs 125, hand_in/fixup/later.rs 78 117, ready/tests.rs 379
      research: rendering
- [ ] T56 test-gate-write-hooks.sh reads 13 cases let through when the guard binary rebuilds inside its fake gate's 30 s sleep: twice red (passed 34, failed 13, every refusal case) on a first run after an edit of rust/guard, green on a warm rerun (24.1 s); tests/hooks/test-gate-write-hooks.sh, make guard-messages SUITE=gate-write-hooks (467 T25, 2026-12-02)
      research: rendering
- [x] T59 (f159 travels with b39ca344c8, 467 T26, held out of lane-110 by the 19:04 cut, so its fix rides with T26 again - the round arbiter, ask:lane-110-tier-state-2) the tier review of batch lane-110: the fix-up 21eb81e731's own finding f161 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - Allowing `)` in the path class now refuses commands that only name a binary's path inside a command substitution and never run it. `POS` counts the position just after `(` (the one in `$(`) as a command position, so the prefix can start at `pwd` and cross the closing `)`. I checked this with the same Python `re` rebuild. `ls $(pwd)/tool/l7r-guard`, `ls -la $(pwd)/rust/target/release/l7r-gate`, `test -x $(pwd)/tool/l7r-guard && echo y`, `echo $(pwd)/l7r-guard` and `cat x | grep $(whoami)/hamlet` all passed under the old pattern and are now `bare-binary`. The fix is to allow a whole `$(...)` group as a path segment rather than bare parentheses: `(?:(?:[^\s=;&|()]|\$\([^\s()]*\))*/)?`. With that class, in the same rebuild, f159's two commands and `tool/l7r-guard x` are still refused, and `ls $(pwd)/tool/l7r-guard`, `echo $(pwd)/l7r-guard`, `b=$d/tool/l7r-guard` and `b=$(pwd)/tool/l7r-guard` pass. Add `ls $(pwd)/tool/l7r-guard` to the test as `ok`. Withdrawn 2026-12-02: already done by 467 T58 (8865fd3fc7, on develop): the same BINARY class and the ls $(pwd)/tool/l7r-guard ok test
      research: rendering
