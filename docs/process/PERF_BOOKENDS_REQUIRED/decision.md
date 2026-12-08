# PERF_BOOKENDS_REQUIRED: both performance bookends exist

## The decision

A performance change carried a measurement before and after it (constitution VI), held by `make perf-gate`.

RETIRED: make perf-gate, the phase of make done FULL=1 that held it, was deleted with the Python perf snapshot it read (feature 444 T39, ea5638968e); the work budget's counters hold the engine's cost now (feature 443)

## Its guards

| rule | mechanism |
|---|---|
| both perf bookends exist (VI) - RETIRED: `make perf-gate`, the phase of `make done FULL=1` that held it, was deleted with the Python perf snapshot it read (feature 444 T39, ea5638968); `make done FULL=1` stopped naming it in 449 T218. The work budget's counters hold the engine's cost now (feature 443, `make work-budget-review`) | - |
