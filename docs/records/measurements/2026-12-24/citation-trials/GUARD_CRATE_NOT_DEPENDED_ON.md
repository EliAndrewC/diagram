# Conversion: GUARD_CRATE_NOT_DEPENDED_ON (522 T10), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T10-sources.md`, `/diagram/.git/l7r-close-out/522-T10-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T08:23:04Z to 2026-12-24T09:59Z = 97 min.

## Tokens

The builder's session is a top-level transcript of the `light3` tree, not a subagent one.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 464538a3 | 23 | 158,756 | 2,910,029 | 25,963 | 3,094,748 |

Close-out dispatches, by agent type, in the one workflow run (`wf_506762ea-7be`); this figures step is counted only as far as it
had run when measured. General-purpose stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 27 | 63 | 126,865 | 435,618 | 24,064 | 586,547 |
| verdict-apply | 3 | 14 | 41,418 | 163,214 | 6,401 | 211,033 |
| fix-reader | 2 | 6 | 62,119 | 94,456 | 4,053 | 160,628 |
| process-drift | 2 | 6 | 50,923 | 81,486 | 5,504 | 137,913 |
| process-format | 3 | 6 | 64,320 | 34,232 | 9,958 | 108,510 |
| round-arbiter | 1 | 4 | 13,168 | 40,121 | 2,042 | 55,331 |
| claims-triage | 1 | 2 | 9,450 | 5,945 | 532 | 15,927 |
| total | 39 | 101 | 368,263 | 855,072 | 52,554 | 1,275,889 |

Builder plus close-out dispatches = 4,370,637 tokens in 124 calls. Main-session turns: 1 (this workflow).

## Sites

14 citations (`refs.json`). Found and left uncited (the source notes): `scripts/tool-registry.json` (no comment form);
`rust/gate/crates/checks/CLAUDE.md` line 21 and `docs/process/process-decisions/part-7.md` line 18 (descriptive). No duplicate
rule found.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 5 (no_duplication 2, reasons_sourced 2, scope_and_reason) |
| format2 | 0 |
| format-close | 3 (behavior_named, no_duplication 2); round arbiter: `accept` |

process-drift: run 1, 14 claims, 1 DRIFTED; run 3, 1 claim, 1 DRIFTED, the same one, marked known (523 T28).
