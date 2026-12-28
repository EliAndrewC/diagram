# How often `make decide` refused an answer for its form (S2121, 2026-12-28)

Question: does the look's figure `paper-turns` hold a cause that no open task holds?

**Answer.** Yes: `make decide` refused 84 times for an answer that names nothing it can look up, 52 of them for nothing else, in 81 of the 319 tasks
whose builders ran it. Each costs an edit and another run.

| builders' runs of `make decide` | whole day to 18:30Z | from 15:26Z, S2281 landed |
|---|---|---|
| runs | 1,311 | 245 |
| refused | 429 | 87 |
| refused, such an answer among the findings | 84 | 23 |
| refused for that alone | 52 | 17 |
| that alone, of 100 runs | 4.0 | 6.9 |

Most often it was Aim 2 (22) and Aim 3 (20). Read: S2532's Aim 3, "It takes it away: the page is gone and no refusal is silenced or loosened", a sound
answer that names no file.

## Method

`count.py <since> [<until>]` beside this file, over the transcripts of the pool trees' sessions; a heredoc's words are no run. Whether a refusal held
nothing else is told by the words of its finding.

## What it does not show

- The turns it cost: runs are counted, not turns. The refused answers were not all read, so how many were sound is not known.
- What `paper-turns` will be: most of a reviewed task's turns are its second round (S2586) and the blocks for earlier attempts (S2514, S2592).
