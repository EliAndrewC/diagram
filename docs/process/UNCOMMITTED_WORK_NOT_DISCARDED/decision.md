# UNCOMMITTED_WORK_NOT_DISCARDED: uncommitted work is never discarded unannounced

## The decision

A checkout or restore that would discard uncommitted work in a tracked file is refused; a clean file, a branch switch, a `--staged` restore and a mention pass, and `DISCARD_OK` with a reason escapes it.

Label `CONVENTION`: the row dates the GM's ruling 2026-08-27 but quotes none of his words, and no record of them was found by `grep` of `specs/*/request.md`, `specs/*/gm-request.md` and `docs/gm-rulings.md`.

## Its guards

| rule | mechanism |
|---|---|
| a checkout or restore that would DISCARD uncommitted work in a tracked file is refused (GM 2026-08-27, after a `git checkout -- ways.py` typed into a command as a NOTE discarded a task's working diff): `git checkout -- <path>`, `git checkout <path>`, `git restore <path>`, `.`; a clean file, a branch switch, `--staged` and a mention pass; escape `DISCARD_OK` with a reason | [`rust/guard/tree_rules/src/guards/discard_hooks.rs`](../../../rust/guard/tree_rules/src/guards/discard_hooks.rs) - asks git whether each named path is dirty in the tree the command names; `tests/hooks/test-discard-hooks.sh` (21 cases) |
