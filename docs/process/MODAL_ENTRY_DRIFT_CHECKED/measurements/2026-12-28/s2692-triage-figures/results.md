# The triage's misses and its share sent on (S2692, taken 2026-12-28)

For `docs/process/audits/triage-text-rules.md`: its threshold is one miss in thirty days, or more than half the pairs sent on. A pair
is one claim, or one pop-up unit, judged against one change.

## Share sent on by the agent's replies

Method: every `make claims-triaged` and `make modal-triaged` call in the saved transcripts (`~/.claude/projects/**/*.jsonl`), its
summary line read from the call's result, one row for each distinct reply file and pair of counts. The transcripts go back to
2026-12-18, so this is ten days and not thirty.

| triage | replies | sent on | of | share | replies sending more than half |
|---|---|---|---|---|---|
| process claims | 156 | 734 | 4237 | 17% | 5 |
| research claims | 7 | 104 | 269 | 39% | 1 |
| pop-ups | 0 | - | - | - | - |

The largest process reply sent 32 of 201, the largest research reply 70 of 145.

## The tool's own clears, not in the shares above

Method: the summary lines of `make claims-triage` and `make modal-triage` in the same transcripts, summed over runs.

- Research claims: 404 cleared by the tool and 126 cleared because a cited page moved; 5 sent straight on in 3 bundles of at most 3.
- Pop-ups: 27 units cleared by the tool in 2 runs, none left for the agent.

## Pop-up records, 2026-11-28 to 2026-12-28

Method: the answer records in `.git/record-checks`, which keep each unit's latest answer alone, so these are lower bounds. 79 units
cleared by the tool; 38 answered `triage: untouched` by the agent; 1 sent on and since answered by its check (matched by the
fingerprint in `modal-triage-touched.json`).

## Misses

A miss is a pair the triage cleared that a later check found drifted on the same change.

- Claims: the 172 commits of `docs/generated/claims-index.json` and `docs/process/claims-index.json` since 2026-11-28, each row laid
  beside its row one commit before. 9 rows turned from `IN-STEP` to another verdict. 0 of the 9 had been cleared by the triage with the
  code, cited blocks, research and section they were then found drifted on.
- Pop-ups: none recorded in `MODAL_ENTRY_DRIFT_CHECKED/history.md`. A cleared unit's record is overwritten by its next answer, so this
  cannot be counted.

## What the figures cannot see

A cleared pair is read again only when something else asks for it (a later change, a decision's close-out), and a drift found and
mended before its commit leaves no `DRIFTED` row. So 0 misses is a floor, not a rate.
