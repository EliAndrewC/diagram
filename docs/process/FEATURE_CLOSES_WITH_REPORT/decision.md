# FEATURE_CLOSES_WITH_REPORT: no route closes a feature without its report and its carried keys

## The decision

Every route that closes a feature - its last tick, `make gm-reviewed` and the push of a touched feature that reads closed - asks the close check, so no feature closes without its report and its carried measurement keys. Feature 375 (FR-009, FR-014). Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| NO ROUTE CLOSES A FEATURE WITHOUT ITS REPORT AND ITS CARRIED KEYS (feature 375, FR-009/FR-014): the last `make tick`, `make gm-reviewed` and the push of a touched feature that reads closed ask `l7r-gate close-check` (Rust since feature 449 T127); features closed when it landed are listed in `closed-before-375.txt` and not asked | `rust/gate/crates/reviews/src/reviews/closing.rs`, `rust/gate/crates/cohort/src/close_check.rs`, `l7r-gate tick` (`rust/gate/crates/task_tick/src/tick.rs`, feature 449 T131), `sync-with-main.sh`; `rust/gate/crates/reviews/src/reviews/closing/tests.rs`, `rust/gate/crates/cohort/src/close_check/tests.rs` |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `INLINE` (shared `features/archive/report.rs`) | 16 KiB | GUESS (462 T555, beside 451's) | the feature reports' section sizes (451's: 83 to 24,344 bytes) |
