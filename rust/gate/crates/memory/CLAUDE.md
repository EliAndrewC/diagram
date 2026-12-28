# `memory` - the container's memory limit and its memory in use

Read by `rustc` (the build slots), `measure_sampler`, `lane_dispatch`, `lane_runner` and `land_run`, and by no guard. Under `src/`:

| file | look here when |
|---|---|
| `mem_limit.rs` | the live limit, and the wide slots and compiler tokens it leaves; `scripts/hooks/lib/build-slot-pool.sh` reckons the same in shell; room for a ninth token or a builder's start; the memory free to a landing's cohort |
| `memuse.rs` | the memory in use, the shared slice's or this container's, and the line the correctness tier's runner is started under |

How many compiler tokens there are at the full limit is a setting, `rust/guard/shared/lane/src/compiler_places.rs`.
