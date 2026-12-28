---
trial: standard-change
---

### {T} (the standard 4-line change, timed)

One of several runs of the same small change, each built by a builder of its own and timed step by step (`make standard-change`). Build it
as any other task, and hand it in as any other: its hand-in keeps the code off `staging` by itself, so the change is never found built.

**The change.** In `rust/gate/crates/measure_session/src/measure/standard_change.rs`, the function `shown` writes a time in whole seconds.
A time of 600 seconds or more is to be written in minutes with one decimal: `754 s` becomes `12.6 min`. About four lines of code. One test
beside the others in `standard_change/tests.rs` holds both forms.
