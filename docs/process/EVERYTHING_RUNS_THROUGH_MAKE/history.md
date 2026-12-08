# EVERYTHING_RUNS_THROUGH_MAKE: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "everything runs through make" (line 48) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/src/guards/make_only_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 21 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-21: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| `make_only_hooks.rs` | refuses an engine entry point, a bare cargo or binary, a foreign makefile, and a guard file written from the shell - each write resolved through the command's own `cd`s (`shared/tree.rs`: a redirect, `sed -i`, `perl -i`, `tee`, `cp`, `mv`, `install`, `rsync`'s destination, `dd of=`, `truncate`, a git subcommand's tree write - 451 T50, the main-tree row's) and judged by `guard_file_hooks::held`, the one list (a guard file's name in scratch is none, 451 T87; it overrules the text patterns hit by hit, each for its own statement only, and the Python patterns for a program the walk placed there, so a write beside it the walk cannot place or cannot see - `printf x > /tmp/q/Makefile; F=$(ls); sed -i s/a/b/ $F/Makefile`, `cp Makefile /tmp/q/Makefile; ls | xargs sed -i s/a/b/ Makefile` - stays refused, and a command naming a `CDPATH` or a `worktree add`, which can carry a write out of scratch or make a project's worktree there unseen, keeps the reading by name), with a `python3` write and what the walk cannot reach (`find -exec`, a loop's body) matched by pattern, a program `shared/tree/py_c.rs` judges a read writing nothing - its subprocess argv's f-string long option whose name is literal and whose value calls nothing (`f'--since={x}'`) judged as that option, a writing one (`f'--output={p}'`) still a write (451 T63) - not seen: names fed through `xargs`, and a target in a variable the command does not set (feature 449 T227); not seen, the text patterns' limits: `rsync`, `dd of=`, `truncate`, names fed through `xargs`, a target written through a variable the command does not set; rewrites an entry point a target wraps (its pytest branch left with pytest, feature 449 T213) | - |
