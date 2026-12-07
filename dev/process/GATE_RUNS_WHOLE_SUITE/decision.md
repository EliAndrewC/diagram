# GATE_RUNS_WHOLE_SUITE: the gate runs whole

## The decision

A gate is run whole, never a subset of it before the gate; a command running both `make quick` and `make done` is rewritten to `done` alone, its superset. The escape is `GATE_OK` with a reason.

## Its guards

| rule | mechanism |
|---|---|
| no `-k` subset before the gate; no branches | the `gate` and `no-branch` hooks. Escapes `GATE_OK`, `NO_BRANCH_OK` |
