### {T} (the finished settings, a deletion alone)

- **Serves**: FR-023, FR-024, FR-002. **Kind**: `docs/tooling`, for a tree that compiles nothing; not held for low priority (FR-001).
- **What goes**, by `sorting/settings.md`, asked again by `git grep` first, at whichever path the folder then has:
  - the switches `slot-wait-report-only` and `host-io-report-only`, both `on` and finished: the entry in `switches.json`, the rows in `knobs.json` and
    `built_in.json`, and in the sampler (`measure_sampler/.../adjust.rs`) the branch that was not chosen, with its tests;
  - `gm-attribution-baseline.jsonl` (0 bytes) with the code that reads it, the check itself staying;
  - `claims-ports.json` with `claims/ports.rs`: all 204 of its units are `.py` files (counted 2026-12-25). `index.rs` keeps its reading of the 18 index
    rows that still say `ported`.
- **Not here**: `coverage-exempt.json` is S1059's, a documentation task already. The other six finished switches stay with T70: the code's default is still
  the way not chosen, so it is rewritten, in 8 to 122 Rust files each (`git grep -l`, 2026-12-25).
- **The reason**, on the hand-in's line `Deletion safe:`: what settled each, and what the search showed.
- **Not lost**: each switch's `why`, author and date, in the record `sorting/settings.md` names; the GM's own words in a dated rulings file here (FR-023).
- **What is left**: an item whose removal needs code rewritten is taken out of the hand-in and named in T70's section, a switch, or T71's, a list.
- **Done**: `make tiers` shows neither switch, the sampler steps as it did with both `on`, and no code names the files gone.
