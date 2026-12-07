# NO_LOCAL_BRANCHES: no feature branches

## The decision

Work is isolated by its tree, not a branch: a local branch made by hand is refused. The escape is `NO_BRANCH_OK` with a reason.

## Its guards

| rule | mechanism |
|---|---|
| no `-k` subset before the gate; no branches | the `gate` and `no-branch` hooks. Escapes `GATE_OK`, `NO_BRANCH_OK` |
