# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T204 the tier review of batch lane-213: finding f259 (edge, on 920331aba5, 468 T200; carried, not fixed in place, 468 T165) - `tier.rs` `owe`'s ride copies the live builder's `pid` onto the joined line, but `alive()` checks it against the marker made from the joined line's own `id`, so `running()` reads a live builder as ended and `wake` alerts the session while it still runs; fix: keep the builder's own marker (`AGENT`) on the riding line and have `alive()` read it - already done by ca20cfe436 (468 T201), so the carried task can be closed against that commit.
      research: rendering
- [ ] T205 Measure 468 T203's partial re-run on the first fix-up batches at land-tier-checks fixup-partial (after make tiers SET=land-tier-checks=fixup-partial): for each, the attempt after the fix-up's wall minutes, its 'kept across fix-up' lines (rust-checks and hooks-test) and guard suites run, against the fix-up attempts before it (lane-196-1: 7.9 min, 0 kept, 36 suites run, cover over 5 crates for a one-file fix of rust/gate/crates/measure); and whether the next landing's gate went red in a kept crate or suite (dev/audits/land-tier-checks.md)
      research: rendering
- [ ] T206 [bugfix] a batch's fix-up builder starts only when the whole gate ends, not at its first one-pass red: lane-213 (2026-12-05) - static red on lint at 18:33:08 (its fixup owed), the builder r254 dispatched 18:39:19 once hooks-test and the rest ended, 6.2 min lost; over the day 23 fix-ups waited a median 11.1 min fixup-to-fixed (341 min, a measure-reader over lane.jsonl and l7r-events Phase lines, scratchpad p1.py); start the fix-up builder at the owed line, the gate's later reds joining it as the review's late reply already does (468 T30)
      research: rendering
- [ ] T207 [benefit: 90 min/day, GUESS from 2026-12-05: lint named in 8 of 10 fix-ups, fix-up waits median 11.1 min, 341 min in all] mend lint and format mechanically before a fix-up builder: where a batch's only one-pass reds are format or machine-fixable lint, the lane runs rustfmt and cargo clippy --fix (and the repo's own auto-fixers) on the carried tree, commits the result as the batch's fix-up commit, and re-runs (partial, 468 T203) - a builder is dispatched only for what the tools leave red; red-first on a batch red only on a format diff: no builder, one mechanical fix-up commit
      research: rendering
- [ ] T208 [benefit: 40 min/day, GUESS from 2026-12-05: hooks-test median 119 s a full gate, 12 full gates measured, most batches touching no hook path] validation's gate skips hooks-test when no hook path changed since the last FULL green hooks-test of a validation (the GM, 2026-12-05, docs/process-decisions.md 'Validation skips the hook tests when no hook changed'): the landing gate keeps the commit at which hooks-test last ran whole and green in a validation (a ref or a lane log line), diffs it against the batch's tip, and runs hooks-test whole if any hook path changed - rust/guard/** (with the crates the guard binaries build from), scripts/hooks/**, tests/hooks/**, .claude/settings*.json, the Makefile's hooks targets - else skips it, the skip named on the run line with the base it diffed; the set of hook paths named in one place with its why; red-first on a batch touching only l7r/ or pool/: hooks-test not run
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
