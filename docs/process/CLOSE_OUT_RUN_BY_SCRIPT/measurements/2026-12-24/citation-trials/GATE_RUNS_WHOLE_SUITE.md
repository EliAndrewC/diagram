# Conversion: GATE_RUNS_WHOLE_SUITE (522 T03), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T03-sources.md`, `/diagram/.git/l7r-close-out/522-T03-*.md`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T06:54:22Z to 2026-12-24T10:29:29Z = 215 min.

## Tokens

The builder's session is a top-level transcript of the `light5` tree (cdd7351e), not a subagent's; its brief's head reads
`BUILDER-BRIEF 522 T03 KIND=fix`. No separate fix-round builder transcript was found.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| cdd7351e (conversion) | 30 | 178,535 | 4,134,583 | 32,232 | 4,345,350 |

Close-out dispatches of both workflow runs (wf_32844f11-3e1, then wf_fa512adc-40a), by agent type; this figures step is counted
only as far as it had run when measured. General-purpose stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 38 | 94 | 168,132 | 797,455 | 42,134 | 1,007,721 |
| fix-reader | 4 | 21 | 160,224 | 669,889 | 17,350 | 847,463 |
| verdict-apply | 6 | 29 | 90,140 | 399,942 | 16,369 | 506,451 |
| process-format | 5 | 10 | 112,070 | 60,995 | 22,181 | 195,246 |
| process-drift | 2 | 6 | 54,316 | 61,419 | 9,017 | 124,752 |
| claims-triage | 3 | 6 | 21,240 | 24,798 | 2,629 | 48,667 |
| total | 58 | 166 | 606,122 | 2,014,498 | 109,680 | 2,730,300 |

Builder plus close-out dispatches = 7,075,650 tokens in 196 calls. Main-session turns: 1 (this workflow).

## Sites

11 citations (`refs.json`), by file:

- `docs/guidance/engine/loop.md`: 1
- `docs/process/iteration-loop.md`: 1
- `docs/process/iteration-loop/part-1.md`: 1
- `rust/guard/command_rules/src/guards/gate_hooks.rs`: 5
- `rust/guard/shared/base/src/make.rs`: 2
- `scripts/container/builder/common.md`: 1

Found and left uncited (the source notes):

- `docs/process/efficiency-tooling/part-2.md` line 18 (a table row) and `docs/process/audits/guards-make-and-gate.md`: descriptive.
- `rust/guard/guide/03-guards.md` line 12: a guide row, left for the guides' retirement; it is stale, filed in 522 T57.

Sites missed: none recorded in the source notes or the close-out verdicts read for this file.

## Duplicates

- `docs/process/NO_LOCAL_BRANCHES/decision.md` holds the same table row, both halves; its conversion drops the `-k` half, which is
  this ident's.
- The reason floor belongs to `GUARD_ESCAPE_STATES_REASON`: pointed to, not restated as a rule of this ident's.

## Verdicts' findings per run

The format verdict files under `/diagram/.git/l7r-close-out/` hold the second workflow run's replies; the first run's counts are
read from its dispatches' transcripts.

| run | workflow run 1 | workflow run 2 |
|---|---|---|
| format1 | 7 | 5 |
| facts1 (the findings completed from the code) | 3 | 2 |
| format2 | 0 | 3 |
| format3 | not run | 0 |

process-drift, drift run 1: in workflow run 1, 11 claims, 5 DRIFTED, and 1 finding put to the text; in workflow run 2, 5 claims,
3 DRIFTED, the text standing and the code faults filed as 522 T59, 523 T40 and 523 T41.

## Changes the run shows the procedure needs

- The figures step looks for the builder under `subagents/agent-*.jsonl`; a light builder is a top-level session, so that search
  finds none.
- The second workflow run overwrote the first run's format verdict files, so a per-run count needs the transcripts.
