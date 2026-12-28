# What a change of `rust/Cargo.lock` made builds compile again (S2217)

2026-12-27. **Answer**: one crate, `l7r_gate_plan`, compiled the whole lock in, so each change of the lock built it and what stands on it again. In 14
builds from 2026-12-26 to 2026-12-28T01:51Z that was 252 units and 1,361 compiler seconds.

| where | builds | units | compiler seconds |
|---|---|---|---|
| tasks' trees | 10 | 153 | 861 |
| promotion's `check` | 2 | 48 | 228 |
| the coordinator's tree | 2 | 51 | 273 |

- Compiler seconds are summed over units that ran side by side, so they are more than the time anyone waited.
- Counted: units whose reason, as cargo gave it to the event log, is the lock, and those whose reason leads back to one of them. Some also stood on
  other changed code and would have been compiled anyway; how many was not measured.
- No other crate was named with the lock as its reason, and a search of `rust/` for `include_str!` and `include_bytes!` finds no second one that takes it in.

## How it was got

`node lock.js /diagram/.git/l7r-events 2026-12-26 2026-12-28T01:52`, run at 2026-12-28T03:50Z.
