# HOOK_SUITES_RUN_BY_CHANGE: a change re-runs only the hook suites it can affect

## The decision

The hook suites a change re-runs are derived from the code, transitively, and run in parallel, so a change that touches no guard's dependency runs none of their suites. The GM, 2026-08-30. The record of his words: `specs/172-hooks-test-deps/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| `hooks-test` COSTS WHAT IT SHOULD (GM 2026-08-30: *"could we not do something similar where if the hooks have not changed, then we do not run the hooks tests?"*): the set of suites a change re-runs is DERIVED, transitively and from CODE rather than prose (a `gatecost.py` change re-runs 4 of 21 suites, a make/rewrite change 5; the constant in both is the TWO whole-tree entries, `sync-with-main.sh`, which resolves script paths at run time, and `l7r-gate stamp`, which reads the whole directory), and the suites run in PARALLEL (194 s -> 63 s on identical content). `hookmatch.py` is three leaves - shape, escape, make/rewrite - with each guard invoking the one it uses. What this cannot fix, measured: the escape family stays at 17 of 18 because every guard reaches its escape through `guardlog.sh`, and no arrangement of files changes that | [`rust/guard/src/suite_tools/deps.rs`](../../../rust/guard/src/suite_tools/deps.rs) (the derivation), [`tests/hooks/hookrun.sh`](../../../tests/hooks/hookrun.sh) (one parallel job), `tests/tooling/test_hook_deps.py` - the derivation is checked rather than trusted, because a hardcoded roster, a filename counted from a COMMENT and a Python import that never writes the `.py` each looked right once |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `SHARD_BAR_S` (no constant: a measured bar, never a gate) | about 20 s a hook-suite shard | GUESS (451 D17) | each shard's kept seconds in a full `make hooks-test`, `<git common dir>/hooks-test/<guard>.<k>.s` |
