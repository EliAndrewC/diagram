# T05: what the lane crates' sweep sends to the modules' comments

Load this file when: you do T78, which puts these into the modules they are about. Each was found on 2026-12-22.

1. **`rust/gate/crates/lane/src/lib.rs`**, its head comment: "What they stand on is the six crates below it (494 T35, split by the module graph)",
   which lists `lane_base`, `lane_dispatch`, `lane_watch`, `lane_tier`, `lane_batch` and `lane_runner`. They are seven since 499 T99: `lane_snapshot`
   stands between `lane_batch` and `lane_runner` (its `Cargo.toml`, and `lane_runner`'s).
   **T78: placed, in the head.**

No account had to be moved: each one cut is told in the comments of the module it was about, mostly at more length (`lane.md`, "How the accounts were
checked"). Three told only of code since deleted and are cut with it: the lane's own ticks (`runner/run/other_route.rs`, `runner/run/owed_tick.rs`),
the direct route's ticks and their retry (468 T278, 468 T280, 477 T208), and `take_owing` of the watchdog. What replaced them is said in
`lane_tier/src/snapshot/direct.rs` ("NO TICKS"), `snapshot/promoted.rs` and `lane_watch/src/watchdog.rs` ("ONE WAKE-UP A SESSION").
