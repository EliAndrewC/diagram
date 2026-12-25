### {T} (three finished switches and two finished lists, a deletion alone)

- **Serves**: FR-023, FR-024, FR-002. **Kind**: `docs/tooling`, for a tree that compiles nothing; not held for low priority (FR-001).
- **What goes**, by `sorting/settings.md`, asked again by `git grep` first, at whichever path the folder then has:
  - the switches `slot-wait-report-only` and `host-io-report-only`, both `on` and finished: the entry in `switches.json`, the rows in `knobs.json` and
    `built_in.json`, and in the sampler (`measure_sampler/.../adjust.rs`) the branch that was not chosen, with its tests;
  - the switch `land-tier-checks`, at `fixup-partial` and finished: the same rows, and the way not chosen in `lane_batch/src/run/fixup/across.rs`, its one
    reader in the lane, where cutting it is a deletion by the hand-in's own rule (tried by the reviewer, 2026-12-25), and in `tiers.rs`;
  - `gm-attribution-baseline.jsonl`, 0 bytes, measured 2026-12-25 (`stat -c %s`), with the code that reads it, the check itself staying;
  - `claims-ports.json` with `claims/ports.rs`: all 204 of its units are `.py` files, measured 2026-12-25 (the keys of its `ports`, `retired` and
    `rebuilt`, counted by a script, each path before `::` ending in `.py`). `index.rs` keeps its reading of the 18 index rows that still say `ported`,
    measured 2026-12-25 (`grep -c '"ported"' docs/generated/claims-index.json`).
- **Not here**: `coverage-exempt.json` is S1059's, a documentation task already; the other five finished switches, `links/settings-deleted-lane.md`'s.
- **The reason**, on the hand-in's line `Deletion safe:`: what settled each, and what the search showed.
- **Not lost**: each switch's `why`, author and date, in the record `sorting/settings.md` names; the GM's own words in a dated rulings file here (FR-023).
- **What is left**: an item whose removal needs code rewritten is taken out of the hand-in and named, with the place that needs it, in T70's section, a
  switch, or T71's, a list.
- **Done**: `make tiers` shows none of the three, the sampler and the lane do what they did with each as it stood, and no code names the files gone.
