# SHELL_COMMAND_CHECKED_FIRST: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T13 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/07-guard-table.md` at 9446630e5e, its relative links rewritten for this directory: the row opening "**a Bash command that cannot work is refused BEFORE it runs*" (line 3). Cited by `rust/guard/src/guards/shell_check_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 17 of `docs/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-17: cited.

| guard | what it does | escape |
|---|---|---|
| `shell_check_hooks.rs` | a command that does not parse, an executing backtick, a `-m` with a quote or newline, a foreign co-author | `SHELL_CHECK_OK` |

## 2026-12-23: the decision names all seven rules (489 T41)

The decision said "Four rules" while the guard held seven: `cut-conflict` (477 T549), `heredoc-prompt` (497 T83) and `sed-address` (500 T17) had been added without it. It also called `commit-dash-m` "a refusal rather than a rewrite", though the guard rewrites a message it can move exactly. The rules moved out of the table's cell into a list of their own, each read against the guard's source. No rule's behavior changed.

## 2026-12-24: an eighth rule, `whole-disk` (519 T94)

On 2026-12-24 at 04:29Z and 04:31Z two builders looked for a test binary with `find /`; the two walks held 773 and 389 MB for over 4 minutes, and the builders' `pkill -f "find / -name ..."` matched nothing, the process being named `bfs`. At 12:51Z a third ran `find / -name "l7r_gate_reviews-*"` for 121 seconds. The guard now refuses both commands.

## 2026-12-24: a ninth rule, `whole-history`

On 2026-12-24 at 15:29Z and 15:46Z two builders asked which commit brought a word in with `git log -S<word>`, the second over `.`: the first ran 244 seconds and held 280 MB, the second had run 212 seconds and read 2.0 GB from disk when it was measured, a second search queued behind it. Up to nine builders ask such questions at once. `make word-origin` answers them in seconds (`docs/records/measurements/2026-12-24/word-origin/results.md`), and the guard refuses the search and gives that command. The GM's expedited route, no task number.
