- The settings as they stand, the crates whose lint table differs from the workspace's, and the exceptions made at a site to the two
  lints 477 T680 allowed; by the commands in a run's commands.txt.
- The bound: nothing is compiled, so a run says that the settings hold and not that they still pay. A setting's own trial is timed by the
  `bench.sh` under `docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/rust-opt-level-0/`.
- `2026-12-27/standalone-s1811-share-served/` - a day of real builds: what the filled cache served, and what the fill cost promotion.
- `2026-11-26/feature-unify/` - compiler runs before and after each library had one feature set.
- `2026-12-27/standalone-s1917-guard-at-0/` - the guard's eight crates at 0 over 36 hours: what the builds saved and the suites lost.
- `2026-12-27/standalone-s2118-own-copies/` - why a tree missed libraries the cache held: a copy an earlier task had compiled itself.
- `2026-12-26/standalone-s1947-filled-cache/` - a cold tree over the cache promotion fills: what it is served, and what the fill adds.
- `2026-12-26/standalone-s2067-kept-state/` - why promotion missed in the cache what it had stored, and the cost of compiling without kept state.
- `2026-12-26/standalone-s2033-cache-misses/` - which libraries a tree misses in the filled cache, and what the cache drops first.
- `2026-12-26/guard-crates-opt-level-0/` - the guard's other seven crates unoptimized: their builds and their suites.
- `2026-12-26/command-rules-opt-level-0/` - one guard crate unoptimized: its build, its suite, how often it is built from nothing.
- `2026-12-16/rust-opt-level-0/` - the workspace unoptimized: compile time against test time.
- `2026-12-16/477-t672-first-attempt-reds/` - why 35 of 87 batches failed their first try, with the lint sites a tool could not mend.
