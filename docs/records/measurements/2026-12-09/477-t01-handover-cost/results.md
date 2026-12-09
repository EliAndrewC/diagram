# 477 T01 (470 T86): the coordinator's cost per closed task before and after the handover-at rule - not measurable yet

Measured 2026-12-09 ~10:45Z, read-only, by the builder of 477 T01 in pool tree b4. Verdict: the sample is too thin to compare, and
the "after" world the comparison needs has not existed. No cost per closed task is computed, because a figure from these windows
would measure the autocompact settings, not the handover rule.

## What was asked

`docs/process/audits/coordinator-handover.md`'s first-audit: the coordinating session's cost per closed task before and after the
first handover, the windows cut at `<git common dir>/l7r-handover/log.jsonl`'s lines. The rule (470 T59, landed on main
2026-12-03 09:18 -0500 as a9104c663a) meant the session would restart from a written handover (`make coordinator-handover`, then
the GM's `/clear`).

## Figures

| what | figure | how |
|---|---|---|
| handovers logged | 2 (2026-12-03T15:50:33Z at 207,409 tokens; 2026-12-04T05:40:43Z at 285,602 tokens) | `jq -c '{utc,session,tokens,at}' /diagram/.git/l7r-handover/log.jsonl` |
| sessions in the log | 1 (c6fd72d1-ab6c-4736-b723-0697a1f5ca51, both lines) | the same `jq` |
| `/clear` restarts after a handover | 0 (no `<command-name>/clear` in the transcript; `session.json` still names c6fd72d1 on 2026-12-09T10:36:20Z) | `grep -c '<command-name>/clear'` over the session's transcript (759 MB) |
| the rule's Stop holds | 6, all 2026-12-03 15:49:58Z to 15:50:02Z, each "context is 205k tokens" | `grep -o "pool-idle: the session's context is [0-9]*k tokens"` over the transcript |
| escapes taken | 1 (`HANDOVER_OK: mid deadlock release; ...`) | `grep -o 'HANDOVER_OK: ...'` over the transcript |
| compactions of the one session, all time | 48 since 2026-11-12T14:15Z; 31 before 470 T59 landed | `compact_boundary` lines of the transcript |
| compactions since the last handover | 17 (14 auto, 3 manual), each past 200k (smallest preTokens 272,092; auto ones at ~367k or ~967k) | `jq` on `compact_boundary` with timestamp > 2026-12-04T05:40:43Z |
| holds of the rule since the last handover | 0 | the Stop-hold grep above |

## Why the "after" side is empty

1. The GM chose compaction over the restart (the GM, 2026-12-03, carried in the first handover's `gm` list: "Okay, forget starting
   again - I changed the /autocompact settings to autocompact at 40%"). Compaction keeps the session id, so every window after a
   handover is still the same session, re-reading what it compacted, not a fresh session reading a ~9k-token handover.
2. The rule is silent for the life of a session once it has handed over: `shared::handover::handed_over` (rust/guard/shared/src/
   handover.rs) is true for any log line of the session at or past `handover-at`, and `pool_idle_hooks/handover.rs` returns Quiet
   on it. Under compaction the session never changes, so the 17 passes of 200k since 2026-12-04T05:40Z drew no hold. The second
   handover was a hand-run `make coordinator-handover` (no hold at 285k appears in the transcript).

So the comparison has 2 handovers, 0 restarts and 0 rule holds in the last 5.2 days. That is not a sample, and no number of further
days changes this while both conditions above stand.

## Priced levers (filed)

- The rule's silence after a session's first handover, under the compaction the GM chose: either re-arm it per compaction (key
  `handed_over` on the latest `compact_boundary`, not the session) or retire the restart half and keep only the handover file as a
  compaction aid. 17 compactions in 5.2 days past 200k drew no hold; the decision is the session's or the GM's, not a builder's.
- T01's rest: measure cost per closed task once at least 3 handovers each followed by a `/clear` restart are logged (the window
  either side a like length), or close the audit as moot if the restart half is retired.
