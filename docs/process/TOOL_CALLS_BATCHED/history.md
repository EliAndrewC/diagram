# TOOL_CALLS_BATCHED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "batching: a run of single-call recon turns" (line 58) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/src/guards/batching_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 30 of `docs/guidance/process/guards/10-old-claude-md.md`; line 5 of `docs/guidance/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 10-30: sorted: wake_calls_hooks.rs cites no ident; its notice asks the one-call batch; 11-5: cited.

| guard | what it does | escape |
|---|---|---|
| `wake_calls_hooks.rs` (470 T60) | nothing refused: the coordinating session's tool-calling turns since its last wake (a task-notification, a GM message, a Stop re-prompt), read back from its transcript, past `WAKE_CALLS_BAR` (4, a GUESS) get a notice on a turn's first call naming the count and the one-call batch; each wake's turns and calls written at its Stop as a `Phase` line of `src` `coordinator-wake` in the event log; [`tests/hooks/test-wake-calls-hooks.sh`](../../../tests/hooks/test-wake-calls-hooks.sh) (9 cases) | none (a notice) |
| `batching_hooks.rs` | blocks a run of single-call recon turns, warning on every loaded turn before it | - |
