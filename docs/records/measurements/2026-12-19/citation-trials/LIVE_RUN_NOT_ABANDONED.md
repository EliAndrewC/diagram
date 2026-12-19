# Conversion trial 7 figures: feature 495 T46, ident LIVE_RUN_NOT_ABANDONED (UTC, 2026-12-19)

Same method as trial 5's (`CONFLICT_MARKERS_NEVER_STAGED.md`): agents only, the main session's turns and tokens left out; a turn is one
model request; tokens are fresh input + cache read + output, the builder's agreeing with `make spent`. Minutes of the close-out are the sum
of (last record - first record) of its agents' transcripts.

| | min | turns | fresh | cache read | output | total tokens |
|---|---|---|---|---|---|---|
| Builder (942c43ca, b4; brief 19:40:01 to hand-in 20:08:15) | 28.2 | 36 | 295,292 | 8,048,441 | 44,516 | 8,388,249 |
| Close-out (wf_d35a3449-599, 40 agents, + 1 arbiter on the scope) | 22.3 | 122 | 708,288 | 1,612,295 | 80,797 | 2,401,380 |
| **Total working** | **50.5** | **158** | 1,003,580 | 9,660,736 | 125,313 | **10,789,629** |

By agent type (agents / min / turns / tokens): fix-reader 2 / 4.5 / 14 / 665,628; close-out-runner 25 / 7.5 / 56 / 603,331; verdict-apply
5 / 6.0 / 24 / 499,601; process-format 4 / 1.9 / 8 / 177,736; round-arbiter 2 / 1.1 / 11 / 297,767; process-drift 2 / 1.2 / 7 / 134,067;
claims-triage 1 / 0.1 / 2 / 23,250.

- Findings by format run: 20, 2, 0; the closing run 0. The facts reader completed 6, then 1.
- Drift: run 1, 25 claims: 20 IN-STEP, 4 DRIFTED, 1 CANNOT-TELL; run 2, 1 claim, CANNOT-TELL, accepted by the arbiter
  (ask:LIVE_RUN_NOT_ABANDONED-drift). The drifted code was filed as tasks: 495 T48, T49. No builder fix round.
- Stopped once, at the record: `make procedure-close` refused two other idents' `refs.json`, each one line short at the hand-in's commit. An
  arbiter waived them (ask:495-T46-close-scope) and the session ran the last steps by hand. Cause filed: 495 T50.
- Sites: 24 citations added, 1 stood before; those left uncited are in the handoff 495-T46-sources.md.
- The builder ended at 303,772 tokens of context, past the 300,000 cap. By its report: about 6 min on a gate rebuild, 2 min on a hung command.
