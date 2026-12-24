# Conversion: HISTORY_NEVER_REWRITTEN (522 T62), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T62-sources.md`, `/diagram/.git/l7r-close-out/522-T62-*.md`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T09:17:52Z to 2026-12-24T10:43:41Z = 86 min.

## Tokens

The builder's session is a top-level transcript of the `light4` tree (b81f63e2), not a subagent's. No fix round was briefed to a
builder: the fixes were the close-out's `verdict-apply` dispatches.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| b81f63e2 (conversion) | 39 | 195,202 | 6,029,509 | 39,061 | 6,263,772 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none (no stage fell back).

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 22 | 53 | 126,738 | 511,097 | 27,636 | 665,471 |
| fix-reader | 2 | 10 | 94,492 | 306,079 | 10,234 | 410,805 |
| verdict-apply | 3 | 14 | 47,054 | 200,606 | 9,415 | 257,075 |
| process-format | 4 | 8 | 89,679 | 47,701 | 16,485 | 153,865 |
| process-drift | 1 | 3 | 78,229 | 61,596 | 7,710 | 147,535 |
| total | 32 | 88 | 436,192 | 1,127,079 | 71,480 | 1,634,751 |

Builder plus close-out dispatches = 7,898,523 tokens in 127 calls. Main-session turns: 1 (this workflow).

## Sites

23 citations in 16 files (`refs.json`). Found and left uncited (the source notes):

- root `CLAUDE.md` "Never rewrite history": its full text is `docs/process/worktrees/part-3.md`, which is cited.
- `rust/gate/crates/land_carry/src/carry/apply.rs` line 2: a mention of how the carry applies.
- `guide/03-guards.md` line 66: a descriptive row kept for the guides' retirement.
- `docs/process/COORDINATOR_ONLY_ORCHESTRATES/why.md`: another decision's file, which already names it.

Sites missed: none found by the close-out's checks. Duplicates: none (the guard's host-mount half is
`HOST_REPO_NO_GIT_WRITES`'s).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 12 |
| format2 | 3 (no_duplication 1, reasons_sourced 2) |
| format3 | 0 |
| format-close | 0, with a note not counted: `why.md`'s `git_however_spelled` paragraph does not list the three faults filed as 523 T45 |

process-drift: one run, 23 claims, 19 IN-STEP, 4 DRIFTED, all the code's fault (523 T20 and 523 T45).

## Changes the run shows the procedure needs

None named by the source notes or the hand-in.
