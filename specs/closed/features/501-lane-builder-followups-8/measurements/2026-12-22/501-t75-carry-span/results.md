# What a lost swap's carry spends before it can try again (501 T75)

Measured 2026-12-22 with `carry.sh <from> <to>` (beside this file) over the hand-ins' `Phase` lines of `l7r-events/`, 2026-12-19T00:00Z
to 2026-12-22T08:00Z, before the change. A carry's span runs from its `settle` line's end to its `tick` line's start: the `refs.json`
lists and the claims' rows written again. The crossed-change compile, which has its own line, is taken out of the summary.

| what | figure |
|---|---|
| carries | 240 |
| span: median, 90th percentile, longest | 31 s, 208 s, 1,276 s |
| spans summed | 343 min |
| swaps won, lost | 495, 288 |
| hand-ins stopped after 4 lost swaps | 12 |

Where a span goes, from the two hand-ins the task names, 2026-12-22:

- 501 T09 (its work changes a crate the lists' writer is built from): six carries, of 72 to 710 s. The tree's own tools were built in one
  of them (188 s and 120 s, the `tool-build` lines, after 491 T44 moved the reviews crate); the other five built nothing.
- 500 T59 (a conversion, from a light tree): four carries, of 57, 95, 221 and 436 s, no tool built.

So the part met every time is the scan of the tree, not the build. `git grep` over the tree for the 32 new-layout idents, one `-e` each,
took 5.7 to 7.3 s of processor and 22 to 55 s of clock at load 55 to 80; as one pattern of alternatives 1.5 s and 16 s, the same bytes (sha1
of each output; one run of the one pattern, two of the other). Over the names of all 111 ident directories: 29 to 34 s of processor against 2.2 s.

Of the 879 moves of `staging` in the two days before, 497 changed `specs/` alone (`git log --first-parent`, each move's paths), which no list holds.

After: run `carry.sh` again over two days of hand-ins once this is landed.
