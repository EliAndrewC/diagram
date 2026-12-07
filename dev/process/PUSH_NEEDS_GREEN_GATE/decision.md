# PUSH_NEEDS_GREEN_GATE: nothing is pushed that a green gate did not see

## The decision

A push carries only code a green gate has seen (constitution XIII): each gate stamps what it ran over on success, and the push refuses an area whose code changed with no matching stamp.

## Its guards

| rule | mechanism |
|---|---|
| nothing is pushed that a green gate did not see (XIII): engine Python needs a green `make done`, a guard script (`scripts/*.sh`, `scripts/*.py`) a green `make hooks-test` - because a red `hooks-test` chained with `;` once landed on main | [`rust/gate/crates/tree/src/stamp.rs`](../../../rust/gate/crates/tree/src/stamp.rs), stamped by each gate on success and checked by `sync-with-main.sh` at PUSH time; `tests/hooks/test-gate-stamp.sh` proves both refusals |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `STAMP_KEEP` (gate `tree/src/stamp.rs`) | 6 keys | GUESS (451 T304) | trees gating at once; hooks-test reruns after another tree's gate (the event log's gate Phase lines) |
