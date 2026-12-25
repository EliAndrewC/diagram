# Conversion (524 T45): RESEARCH_CLAIMS_CHECKED

- Wall clock: 146 min, from 2026-12-24T16:19:18Z to 2026-12-24T18:45:32Z.
- Main-session turns: 1 (this workflow).
- Stages that fell back: none.

## Tokens (`make spent TASK="524 T45"`)

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light4/d395e7c3-dce1-48e1-9fd7-69196c22f49d.jsonl | 31 | 255,759 | 5,498,556 | 41,449 | 5,795,764 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 5 | 26 | 254,984 | 1,111,316 | 26,275 | 1,392,575 |
| close-out-runner | 35 | 95 | 210,498 | 806,188 | 57,324 | 1,074,010 |
| verdict-apply | 8 | 36 | 164,925 | 566,269 | 25,812 | 757,006 |
| process-drift | 3 | 9 | 152,332 | 156,296 | 25,189 | 333,817 |
| process-format | 4 | 8 | 143,432 | 47,995 | 29,255 | 220,682 |
| round-arbiter | 2 | 8 | 37,165 | 118,285 | 5,623 | 161,073 |
| claims-triage | 2 | 4 | 30,673 | 19,159 | 4,583 | 54,415 |
| total | 59 | 186 | 994,009 | 2,825,508 | 174,061 | 3,993,578 |

Builder plus close-out dispatches = 9,789,342 tokens in 217 calls.

## Sites found and left uncited (from the source notes)

UNCITED: Makefile claims-* targets (they only call the commands cited); docs/process/switches.md:11 and claims/CLAUDE.md (descriptive); docs/settings/switches.json (no comment form)

## The verdicts' findings per run

| run | verdict file (`/diagram/.git/l7r-close-out/`) | findings |
|---|---|---|
| format 1 | `524-T45-format1.md` | 18 |
| format 2 | `524-T45-format2.md` | 12 |
| format 3 | `524-T45-format3.md` (on new ground, `524-T45-format3-new.md`: 1) | 1 |
| closing run | `524-T45-format-close.md` (on new ground, `524-T45-format-close-new.md`: 1) | 2 |

A `-new` file holds the new-ground findings of its run; it is not a further run.
