# 469 T04: the four guard tests under a scratchpad TMPDIR, re-measured

Measured 2026-12-01 on the tree at develop 03fb2111d8, test binary `l7r_guard-dbd1296ef60d6557` (built 10:08, after that commit).

Method: the guard crate's test binary run directly, from `rust/guard`, with `TMPDIR` set to
`/tmp/claude-1000/-diagram/<session>/scratchpad/t365/t365-emptytmp` (the shape of T365's failing run, 2026-11-26) and to `/tmp`;
then `make rust-test CRATE=rust/guard ONLY="builder_pool_hooks make_only_hooks static_runs_hooks"` with the same scratchpad TMPDIR.

| run | TMPDIR | result |
|---|---|---|
| the four named tests | scratchpad | 4 passed, 0 failed |
| the four named tests | /tmp | 4 passed, 0 failed |
| the whole binary | scratchpad | 743 passed, 0 failed |
| make rust-test, the three guards' modules | scratchpad | 67 ran, clean |

Verdict: the failure no longer reproduces; no code changed. Likely cause of the change (not bisected): `TempDir` now makes every
fixture under `<temp>/l7r-tmp/` (`rust/guard/shared/src/tempdir.rs`, `SUBDIR`), T365's option B, adopted after its run.
