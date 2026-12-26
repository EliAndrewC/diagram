# What a documentation tree takes from compiled work (529 T13, 2026-12-26)

Load this file when: you ask where the processor figure on `docs/settings/sheets/builders-light.md` came from, or take it again.

`python3 -I takes.py 2026-12-26T16:34:00Z 2026-12-26T22:21:00Z`, beside this file, gave `takes.txt`, while the sampler's files last. It reads the
`kinds` of each sample (529 T10): the memory and the processor time of the live processes in each tree. A tree is at work in a sample that finds a
process in it, whether that process computes or waits for the model.

## The figure

**A documentation tree at work uses 0.60 of a processor**, of the machine's 22, and 0.09 GiB at the middle, 0.13 at the 90th percentile.

- Read: 5.8 hours. One documentation tree or two were at work in 1.76 of them, 2.32 hours when each tree is counted by itself, for 10 tasks.
- By the clock that is short of the two hours the task asked for. This task's own tree is in it; without it 2.16 tree-hours, and 0.61.
- By task it runs from 0.27 to 0.82, 0.52 at the middle. With any one task left out the whole stays between 0.57 and 0.64.
- The sum agrees with `make sampler-report`: 5,035 processor seconds over 5.78 hours are its 0.24 in use all together.

So ten more trees at work would take about 6 processors, a quarter of the machine (reckoned, never seen: no more than two were at work here). With
15 places some 8 were at work at the middle (529 T10), which is about 5. The writers' third of the processor told of at 20 places is 12 at work.

## Whether the compiled work got less

| documentation trees at work | hours | their processors | compiled trees' own | compilers running | processor stall | load, middle / 90th |
|---|---|---|---|---|---|---|
| 0 | 4.02 | 0 | 9.4 | 7.4 | 35% | 50 / 68 |
| 1 | 1.20 | 0.64 | 9.5 | 8.0 | 40% | 55 / 75 |
| 2 | 0.56 | 1.12 | 8.0 | 9.3 | 38% | 49 / 69 |

Not settled by this. The hours of each row held other compiled tasks, and one or two documentation trees take too little to show beside that.

## Research

None. Processes stood in pages trees for 0.75 hours and used no processor to speak of; research has been switched off since 2026-12-25T19:17Z and
no session ran. F529.T16 takes it.

## Where it is weak

- A process that ends without being waited for takes its time with it, and the compilers that the shared compiler server starts are in no
  tree. A child's time is booked when it ends, so one short gap between samples shows more than the whole machine; the sum is right.
- Ten tasks of one afternoon, at 12 places for builders.
