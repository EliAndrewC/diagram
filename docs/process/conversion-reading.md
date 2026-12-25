# The conversion's reading: read less before you write

Load this file when: you run the process-decision conversion
(`docs/process/procedures/process-decision-conversion.md`), before you read its first source. Its working checklist names this
file at that step; the rules were moved here whole from it when it neared the 20,000-byte bar (500 T10).

<!-- PROCESS: BUILDER_CONTEXT_CAP.conversion_reads_in_parts -->

Read less before you write (495 T61):

- A source or test file: `grep -n`, then about 15 lines around each hit (a GUESS); whole only where a rule cannot be stated
  without it, and then once.
- No directory of another decision is read as a model: `docs/process/process-format.md` is the model.
- An old task: its line first, then of its plan section only the part that holds the reason
  (`make plan-section T= F= | grep -n -A15 "<the reason's words>"`).
- A grep over the repository prints file names and counts first (`git grep -c`), then the lines of the files chosen.
- The source notes are begun with the first source read, and the card, `why.md` and `history.md` are written from them as each
  rule is settled, so nothing is read twice.

Pitfall: the builders of trials 7 and 8 passed the cap, 245,000 and 254,000 tokens of it used at their first write of
`CLAUDE.md`. They had read guard, tool and test source whole (27,000 and 35,000), other decisions' directories as models
(12,000 each, one of them four times in trial 7), greps over the repository and the rest (19,000 each) and old plan sections
whole (14,000 in two calls of trial 8); measured 2026-12-19 from their transcripts, the parts at four characters a token. What
reading less may lose is a behavior or a reason: the format review names it.
