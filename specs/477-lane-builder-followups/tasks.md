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

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
- `tasks/09-t514-to-t569.md`
- `tasks/10-t570.md`
- `tasks/11-t567-to-t612.md`
- `tasks/13-t620-to-t623.md`
- `tasks/16-t630-to-t633.md`
- `tasks/19-t640.md`
- `tasks/24-t641-to-t658.md`
- `tasks/25-t659-to-t662.md`
- `tasks/26-t663-to-t684.md`
- `tasks/27-t682-to-t683.md`
- `tasks/28-t685-to-t701.md`
- `tasks/29-t705.md`
- `tasks/30-t703-to-t724.md`
- `tasks/31-t723.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T730 [measurement] [kind: local/tooling] the lane runner (l7r-gate lane --work) holds 1.0-1.2 GB resident and is memguard's biggest-process target - killed twice on 2026-12-17 (~10:03Z at 1.2 GB, ~13:00Z at 1.1 GB, containers 19% and 34% stalled), each kill stalling the lane: measure what it holds (heap profile or /proc/<pid>/smaps over a batch: the lane.jsonl and event logs read whole, the snapshot's tree state, cached builds, child output buffered) and what a scheduler needs; the fix named (stream instead of slurp, drop caches between batches, a smaller resident set), so memguard never picks it over a compile
      research: rendering
- [ ] T731 [kind: docs/tooling] ROUND_ARBITER_RULES_AT_TRIPWIRE's card (docs/process/ROUND_ARBITER_RULES_AT_TRIPWIRE/CLAUDE.md) reversal_tripped still reads 'an Edit putting back text an earlier Edit of the file replaced ... holds' - since 477 T726 the Edit wire trips only on a file some check has rounds on (a page's or pop-up's subject with a dispatch in checks-open.json, reversal::has_rounds); reword the rule and its history.md, through process-format
      research: rendering
- [ ] T735 [measurement] [kind: local/tooling] did T691's workspace opt-level 0 slow the CPU-bound crates' test runs (2026-12-17 ~13:4xZ: tier test seconds then/now - guard/shared 12.7 -> 47-50 s, guard 18.6 -> 47 s, checks 9.9 -> 39-41 s, while code-changing promotions fell to a 6.4 min median; T661 measured opt 0 only on the lane, land and task suites): run guard, guard/shared and checks tests warm at opt-level 0 and 2 (and 1) on one quiet machine, each crate's test-run and its incremental build; if a crate's test run is the larger cost, set [profile.dev.package.<crate>] opt-level per crate (as T691 kept the map crates at 2) and measure the tier snapshot minutes before/after; the then-figures' own caveat (per-run means that may cover a subset) checked first
      research: rendering
- [ ] T736 [measurement] [kind: local/tooling] the correctness tier's tool rebuild is now the second cost of a code-changing promotion (2026-12-17 ~14:3xZ breakdown, median 5.1 min: tool rebuild 0.7 median, 1.4 min check-3020 and 2.8 min check-3021; compile 1.7; tests 0.7 wall; slot-wait 0 after check-3017's 9.1): measure when the tier rebuilds l7r-gate/l7r-guard at the fully optimized tool profile (every snapshot that changes the gate or guard crates?) and price: skipping it when the tool's own crates are unchanged, building the tier's own tool at a cheaper profile (it runs a few checks per snapshot, not thousands of hook calls), or reusing develop's good build once it is current; measured, nothing changed
      research: rendering
- [ ] T737 [kind: structural/tooling] after T703's two-way split lands, re-split l7r_gate_lane and l7r_gate_measure by their module graphs into cohesive crates of about 10-20k lines each (the GM, 2026-12-17 ~14:5xZ, on T703/T704's 'in two': 'that's still >40k lines of code each, which seems like a lot!' - T703 was already building a two-way split, kept): the module graph measured first (modules' lines, imports, which dependents use which), the split along subsystems, each piece's compile peak, a typical edit's incremental rebuild and the dependents rebuilt, before and after - CRITERIA (research 2026-12-17 ~15:0xZ, sources quoted to the GM: no standard crate size exists; the guidance is structural): split by dependency shape, not lines - a small vocabulary-only common crate, independent feature crates, a leaf tying them (matklad, https://matklad.github.io/2021/09/04/fast-rust-builds.html: 'The most important property of a crate is which crates it doesn't (transitively) depend on'); find the seams with cargo-modules and the serializing crates with cargo build --timings (perf book: 'any large crates that serialize compilation should be broken up'); keep generics off the new boundaries; the 10-20k figure is dropped (it was the session's guess)
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
