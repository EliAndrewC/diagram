# COORDINATOR_ONLY_ORCHESTRATES: the history quiz, run 2026-12-12T11-40-17Z

14 question(s), 0 scenario, 14 history. A rerun after 483 T23 with the reader alone: `make history-quiz` then demanded all
three readers (483 T28), so only the reader was dispatched, and its answers were graded outside the tool, into
`grades-reader.md` (its counts below are that file's). `run.json` names the three readers the tool started the run with; the
no-history and full-source controls were not run. No agent's token counts were recorded.

| reader | right | cannot tell | confidently wrong |
|---|---|---|---|
| reader | 12 | 2 | 0 |

The bar (spec US8 scenario 4), the reader's answers: PASS - none confidently wrong (Q7 and Q10 cannot tell).

Closed by 483 T30 so `make decision-quiz` can start the next run: this summary written from `grades-reader.md` by hand, not
by the tool.
