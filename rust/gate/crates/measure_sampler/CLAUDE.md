# `rust/gate/crates/measure_sampler/` - the memory and load sampler

`measure`'s command line alone runs it. It builds on `measure_usage`, whose lines without a task it writes. Paths are under `src/measure/`.

| file | look here when |
|---|---|
| `sampler.rs` | `make sampler-start` and its loop, the samples' rotation |
| `sampler/adjust.rs`, `adjust/` | the steps of the builder count and of the memory limit |
| `sampler/pss.rs`, `others.rs` | each tree's memory; the other containers' |
| `sampler/report.rs`, `report/` | `make sampler-report` |
