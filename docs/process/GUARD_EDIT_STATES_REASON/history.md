# GUARD_EDIT_STATES_REASON: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "guard files are not edited casually" (line 49) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/src/guards/guard_file_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 22 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-22: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| `guard_file_hooks.rs` | a guard-file edit carries `GUARD_EDIT_OK` and a reason, or follows `make guard-edit` (the root Makefile: only that); a Makefile recipe comment must not run. The guard files (`held`, read by `make_only_hooks.rs` for the shell route too): any `Makefile`, `scripts/**/*-hooks.sh`, `.claude/settings.json`, `tests/rolls.py`, `docs/settings/switches.json`, `docs/settings/work-budget.json`, and (T229, ask:449-guard-sources-held) the guards' own sources: every file under `rust/guard/src/` (the `.rs` and the data files the guards read, `agent_model_rule.txt`, `house_style_words.tsv`) but the test files (`tests.rs`, anything under a `tests/` directory), `rust/guard/Cargo.toml`, `scripts/hooks/l7r-guard.sh` and (451 T169) the hook entries' launcher `scripts/hooks/l7r-hook` - `make guard-edit` grants these too; not the gate scripts (`scripts/gates/review-gate.sh`), the suites (`tests/hooks/`) or the Rust guard test files (T227); and not such a name in scratch (451 T87, found by T79: a builder's fixture `Makefile`, a `docs/settings/work-budget.json` copied into a `$(mktemp -d)` preview, a scratch copy of a guard source were refused): a path whose real path lies under `/tmp` or `$TMPDIR` and in no project tree (`/diagram`, `/host-l7r-repo`; `CLONE_MAIN` names a test's world), nor in a git worktree of one (its `.git` pointer's common git dir in a project tree, its commits reaching that repository: T87 review round 2, 43 of the 110 logged let-throughs), is no guard file, so a scratch link into a clone is the clone's; every other place keeps the reading by name - `/Makefile`, where the walk puts `$UNSET/Makefile` and `$CLAUDE_PROJECT_DIR/Makefile`, and `~/.claude/settings.json`, which registers the GM's own hooks | - |
