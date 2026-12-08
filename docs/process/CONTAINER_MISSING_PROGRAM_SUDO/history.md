# CONTAINER_MISSING_PROGRAM_SUDO: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T14 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/08-guard-table.md` at adfdd4f185, its relative links rewritten for this directory: the row opening "**IN A CONTAINER, A MISSING PROGRAM IS A REMINDER OF SUDO** " (line 4). Cited by no file (plan D12's exception, class (b): its hook is user-level, `~/.claude/hooks/missing-program-hook.sh`, outside this repository).

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 2 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-2: sorted: a user-level hook outside the repository; its decision.md names missing-program-hook.sh.

| guard | what it does | escape |
|---|---|---|
| `~/.claude/hooks/missing-program-hook.sh` (USER-LEVEL, every project) | in a container, a Bash command that finds a program missing - `command not found`, an empty `which` / `command -v` / `type` / `hash` / `whereis`, a `dpkg` / `apt` / `pip` miss, a missing module - adds a note that the container has passwordless sudo to install it; silent on the host. Self-test beside it, run by `make hooks-test` | - |
