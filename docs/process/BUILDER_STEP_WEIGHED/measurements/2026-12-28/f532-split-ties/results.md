# New ties of the factory's code to the map project in a day (F532 T06, 2026-12-28)

**Answer.** 171 in the 24 hours to 18:25 ET on 2026-12-28, with no step to refuse them: the row `builder-checks: check split-ties` pays for itself at any cost above
2 seconds a tie. Decided from it: the row's `faults`.

## The count

`L7R_DELTA_BASE=461c8c90bf L7R_GATE_OWN_BUILD=1 scripts/gates/l7r-gate.sh check split-ties --delta <tree>` in T06's tree: `develop` as it stood a day before, against the
work tree, by the lists of the work tree. It is the check's own answer over the whole day: what was added and taken out again within it is no tie. Every line is in
`ties.txt`.

| | ties |
|---|---|
| all | 249, in 87 files |
| of them in `rust/gate/crates/split/`, which tells the two sides apart and so has to name them | 78 |
| the rest, counted as faults | 171 |

By kind, of the 249: 155 words, 92 folders and files, 2 crates or modules. 167 stand in lines of tests or files so named. No new code file was on no side.

## What one costs

GUESS: 0.5 minutes a tie, to find it, move the name to the settings and test the crate again. Nobody has taken one out yet: that is stage 3. The step pays from
0.04 minutes a tie on (5.5 minutes a day over 171).

## What the step takes

In T06's own build, which is not optimized: 0.42 processor seconds of user time and 0.06 to 0.09 of system time for a change of 20 code files, of 2,000 lines or so.
The build that answers builders is optimized; `check process-idents` took 27.3 processor seconds in the one and 5.1 in the other, a fifth. ESTIMATE from that:
0.15 processor seconds a run, 0.3 s by the clock with the launcher. To be read from the event log once it runs.

`make split-count TIES=dependencies` gave the same 230 lines before and after modules came to be read only as a path leads to them.

## What it would have caught, and stopped wrongly

`caught 29 of 37`: the lines that the same day added to the factory's code (`git diff -U0 --no-renames 461c8c90bf HEAD -- rust scripts tests`, the files of
`make split-count LIST="map project"` and the crate `split` left out), searched apart from the check for hamlet, village, settlement, shrine, glyph, cohort, map-data,
glossary, building_maps, rust/phases, footnote, compound, and a map beside sheet, draw or render. Each hit was read: 37 hold a new tie, the rest one that
stood, or a word that ties nothing (the factory's own crate `cohort`). The 8 it missed all say `glossary`, which `words.json` lacked and now has. The check was not
run again over the day with that word.

`stopped 8 of 1805`: of the 1,869 factory files of code that the day touched, 72 were refused, 8 of them for nothing but a made-up name in a test: a feature that is
not there (`specs/open/features/301-x`, `1-a`, 6 lines), git's own `.gitignore` and `.gitattributes` in a scratch repository, and `result.json`. 16 of the 171 ties are so.
