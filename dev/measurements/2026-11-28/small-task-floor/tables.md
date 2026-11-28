## per task, per step: wall minutes on the builder's own clock (each second once) | model turns | make runs (transcript count) | output tokens

### T110  transcript wall 17.1 min (booked 17.1)

| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 4.9 | 29% | 152 | 55 | 59 | 29 | 0 | 21 | 23 | 2 | 10694 |
| 2 red-first/repro | 1.7 | 10% | 56 | 0 | 31 | 12 | 0 | 7 | 7 | 3 | 4921 |
| 3 code+tests | 4.4 | 26% | 97 | 0 | 162 | 6 | 0 | 13 | 17 | 8 | 8182 |
| 4 checks | 0.9 | 5% | 0 | 0 | 1 | 0 | 54 | 1 | 1 | 1 | 0 |
| 5 plan section | 0.4 | 2% | 21 | 0 | 0 | 3 | 0 | 4 | 3 | 0 | 3614 |
| 6 decide+review | 1.8 | 11% | 73 | 0 | 26 | 7 | 3 | 11 | 8 | 3 | 2053 |
| 7 claims | 0.0 | 0% | 1 | 0 | 2 | 0 | 0 | 1 | 1 | 1 | 0 |
| 8 builder-done | 2.7 | 16% | 45 | 0 | 113 | 2 | 0 | 7 | 7 | 6 | 3305 |
| 9 report | 0.3 | 2% | 16 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1516 |
| all | 17.1 | | 461 | 55 | 394 | 59 | 57 | 66 | 67 | 24 | 34285 |

### T567  transcript wall 17.6 min (booked 17.6)

| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 1.5 | 8% | 67 | 0 | 12 | 8 | 0 | 6 | 8 | 1 | 6620 |
| 2 red-first/repro | 7.1 | 40% | 49 | 64 | 310 | 2 | 0 | 7 | 8 | 3 | 3982 |
| 3 code+tests | 1.8 | 10% | 66 | 0 | 8 | 6 | 30 | 12 | 9 | 4 | 6454 |
| 4 checks | 1.2 | 7% | 2 | 0 | 70 | 0 | 0 | 1 | 1 | 1 | 0 |
| 5 plan section | 1.1 | 6% | 52 | 0 | 6 | 7 | 0 | 5 | 5 | 1 | 4624 |
| 6 decide+review | 2.5 | 14% | 25 | 0 | 12 | 62 | 50 | 7 | 5 | 6 | 2563 |
| 7 claims | 0.0 | 0% | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8 builder-done | 2.2 | 13% | 2 | 0 | 132 | 0 | 0 | 1 | 1 | 1 | 0 |
| 9 report | 0.3 | 2% | 16 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1860 |
| all | 17.6 | | 279 | 64 | 550 | 84 | 80 | 40 | 37 | 17 | 26103 |

### T124  transcript wall 18.2 min (booked 18.2)

| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 3.3 | 18% | 59 | 43 | 58 | 35 | 0 | 8 | 11 | 2 | 8615 |
| 2 red-first/repro | 1.4 | 8% | 24 | 0 | 61 | 2 | 0 | 3 | 2 | 1 | 2466 |
| 3 code+tests | 0.8 | 5% | 37 | 0 | 11 | 2 | 0 | 3 | 3 | 1 | 2210 |
| 4 checks | 8.0 | 44% | 18 | 0 | 461 | 0 | 0 | 3 | 3 | 5 | 2056 |
| 5 plan section | 1.1 | 6% | 50 | 0 | 0 | 19 | 0 | 8 | 7 | 1 | 4859 |
| 6 decide+review | 1.3 | 7% | 14 | 0 | 12 | 1 | 48 | 6 | 4 | 4 | 1556 |
| 7 claims | 0.0 | 0% | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8 builder-done | 2.1 | 11% | 3 | 0 | 121 | 0 | 0 | 1 | 1 | 1 | 0 |
| 9 report | 0.2 | 1% | 12 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1327 |
| all | 18.2 | | 216 | 43 | 725 | 59 | 48 | 33 | 31 | 15 | 23089 |

### T108  transcript wall 17.8 min (booked 17.8)

| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 3.5 | 20% | 137 | 0 | 0 | 74 | 0 | 16 | 18 | 0 | 11977 |
| 2 red-first/repro | 6.7 | 38% | 138 | 157 | 0 | 6 | 102 | 11 | 9 | 0 | 14285 |
| 3 code+tests | 0.7 | 4% | 33 | 0 | 0 | 7 | 1 | 6 | 4 | 0 | 2510 |
| 4 checks | 0.6 | 4% | 15 | 0 | 1 | 0 | 21 | 3 | 3 | 2 | 1222 |
| 5 plan section | 1.6 | 9% | 52 | 0 | 34 | 8 | 0 | 10 | 9 | 2 | 4768 |
| 6 decide+review | 1.8 | 10% | 29 | 0 | 44 | 1 | 33 | 8 | 5 | 3 | 2785 |
| 7 claims | 0.1 | 0% | 2 | 0 | 1 | 0 | 0 | 1 | 1 | 1 | 200 |
| 8 builder-done | 2.7 | 15% | 2 | 0 | 157 | 0 | 0 | 1 | 1 | 1 | 0 |
| 9 report | 0.3 | 1% | 15 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1734 |
| all | 17.8 | | 423 | 157 | 237 | 97 | 157 | 57 | 50 | 9 | 39481 |

### T147  transcript wall 24.7 min (booked 24.7)

| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 4.2 | 17% | 124 | 113 | 0 | 16 | 0 | 13 | 14 | 1 | 13984 |
| 2 red-first/repro | 0.4 | 2% | 14 | 0 | 9 | 0 | 0 | 3 | 3 | 2 | 246 |
| 3 code+tests | 8.5 | 34% | 253 | 159 | 53 | 44 | 0 | 20 | 19 | 4 | 27383 |
| 4 checks | 4.1 | 17% | 15 | 0 | 233 | 0 | 0 | 3 | 3 | 4 | 1270 |
| 5 plan section | 1.8 | 7% | 61 | 0 | 45 | 2 | 0 | 8 | 8 | 6 | 5565 |
| 6 decide+review | 3.8 | 16% | 13 | 0 | 12 | 0 | 206 | 4 | 3 | 3 | 1151 |
| 7 claims | 0.0 | 0% | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8 builder-done | 1.4 | 6% | 4 | 0 | 83 | 0 | 0 | 1 | 1 | 1 | 326 |
| 9 report | 0.4 | 1% | 21 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 2336 |
| all | 24.7 | | 505 | 272 | 435 | 62 | 206 | 53 | 51 | 21 | 52261 |

### T149  transcript wall 21.4 min (booked 21.4)

| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 8.1 | 38% | 248 | 138 | 34 | 67 | 0 | 23 | 24 | 2 | 22993 |
| 2 red-first/repro | 0.6 | 3% | 4 | 0 | 35 | 0 | 0 | 1 | 1 | 1 | 0 |
| 3 code+tests | 4.2 | 20% | 190 | 0 | 6 | 56 | 0 | 17 | 14 | 1 | 18956 |
| 4 checks | 3.3 | 15% | 24 | 0 | 173 | 0 | 0 | 5 | 5 | 6 | 2108 |
| 5 plan section | 2.4 | 11% | 50 | 0 | 69 | 28 | 0 | 3 | 3 | 1 | 5044 |
| 6 decide+review | 1.5 | 7% | 22 | 0 | 41 | 5 | 24 | 5 | 5 | 4 | 2653 |
| 7 claims | 0.0 | 0% | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 8 builder-done | 0.9 | 4% | 10 | 0 | 39 | 7 | 0 | 3 | 3 | 1 | 395 |
| 9 report | 0.3 | 1% | 17 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1906 |
| all | 21.4 | | 563 | 138 | 397 | 163 | 24 | 58 | 55 | 16 | 54055 |

## across the six: minutes a step

| step | T110 | T567 | T124 | T108 | T147 | T149 | median | min-max | median share | sum | share of sum |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 read | 4.9 | 1.5 | 3.3 | 3.5 | 4.2 | 8.1 | 3.9 | 1.5-8.1 | 19% | 25.5 | 22% |
| 2 red-first/repro | 1.7 | 7.1 | 1.4 | 6.7 | 0.4 | 0.6 | 1.6 | 0.4-7.1 | 9% | 17.9 | 15% |
| 3 code+tests | 4.4 | 1.8 | 0.8 | 0.7 | 8.5 | 4.2 | 3.0 | 0.7-8.5 | 15% | 20.4 | 17% |
| 4 checks | 0.9 | 1.2 | 8.0 | 0.6 | 4.1 | 3.3 | 2.2 | 0.6-8.0 | 11% | 18.2 | 16% |
| 5 plan section | 0.4 | 1.1 | 1.1 | 1.6 | 1.8 | 2.4 | 1.4 | 0.4-2.4 | 7% | 8.4 | 7% |
| 6 decide+review | 1.8 | 2.5 | 1.3 | 1.8 | 3.8 | 1.5 | 1.8 | 1.3-3.8 | 10% | 12.7 | 11% |
| 7 claims | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0-0.1 | 0% | 0.1 | 0% |
| 8 builder-done | 2.7 | 2.2 | 2.1 | 2.7 | 1.4 | 0.9 | 2.2 | 0.9-2.7 | 12% | 12.0 | 10% |
| 9 report | 0.3 | 0.3 | 0.2 | 0.3 | 0.4 | 0.3 | 0.3 | 0.2-0.4 | 1% | 1.6 | 1% |
| all | 17.1 | 17.6 | 18.2 | 17.8 | 24.7 | 21.4 | 18.0 | 17.1-24.7 | | 116.8 | |

## across the six: what the clock was doing (kind), minutes

| kind | T110 | T567 | T124 | T108 | T147 | T149 | median | min-max | share of sum |
|---|---|---|---|---|---|---|---|---|---|
| model | 7.7 | 4.6 | 3.6 | 7.0 | 8.4 | 9.4 | 7.4 | 3.6-9.4 | 35% |
| advisor | 0.9 | 1.1 | 0.7 | 2.6 | 4.5 | 2.3 | 1.7 | 0.7-4.5 | 10% |
| make | 6.6 | 9.2 | 12.1 | 4.0 | 7.3 | 6.6 | 6.9 | 4.0-12.1 | 39% |
| tool | 1.0 | 1.4 | 1.0 | 1.6 | 1.0 | 2.7 | 1.2 | 1.0-2.7 | 7% |
| wait | 1.0 | 1.3 | 0.8 | 2.6 | 3.4 | 0.4 | 1.1 | 0.4-3.4 | 8% |

## model seconds by the size of the turn (a turn = one API message; its seconds = the gaps before its blocks)

| task | turns | model min | turns under 8 s: n, min, share | 8-30 s: n, min | over 30 s: n, min | median s a turn | output tokens |
|---|---|---|---|---|---|---|---|
| T110 | 63 | 7.7 | 50, 4.4, 57% | 13, 3.3 | 0, 0.0 | 5.6 | 34285 |
| T567 | 36 | 4.6 | 28, 1.9, 42% | 6, 1.6 | 2, 1.1 | 4.4 | 26103 |
| T124 | 29 | 3.6 | 21, 1.3, 36% | 7, 1.7 | 1, 0.6 | 4.0 | 23089 |
| T108 | 51 | 7.0 | 35, 2.0, 28% | 15, 3.9 | 1, 1.2 | 4.4 | 39481 |
| T147 | 49 | 8.4 | 30, 1.8, 21% | 15, 4.1 | 4, 2.6 | 4.3 | 52261 |
| T149 | 54 | 9.4 | 33, 2.4, 26% | 15, 3.2 | 6, 3.8 | 6.3 | 54055 |

## read-only turns (a turn whose calls are all shell reads or Read: no write, no make, no agent)

| task | read-only turns | their model s (the latency batching could save, upper bound) | longest run of consecutive read-only turns | runs of 3+ : n, turns in them | context a turn: median k tokens |
|---|---|---|---|---|---|
| T110 | 30 of 60 | 208 | 10 | 3, 17 | 137 |
| T567 | 12 of 32 | 96 | 3 | 3, 9 | 110 |
| T124 | 10 of 27 | 47 | 5 | 2, 9 | 108 |
| T108 | 20 of 44 | 114 | 4 | 2, 7 | 144 |
| T147 | 19 of 47 | 127 | 4 | 3, 10 | 173 |
| T149 | 24 of 52 | 254 | 9 | 3, 15 | 168 |

## fixed pieces, seconds on the builder's clock

| task | first plan-section call (fg s) | advisor calls: n, s | review: dispatch s, wait s after the turn ended | steps 5+6 min | steps 5-9 min | steps 1-3 min | builder-done fg s (runs) | builder-checks fg/bg runs |
|---|---|---|---|---|---|---|---|---|
| T110 | 57 | 1, 55 | 3, 3 | 2.2 | 5.2 | 11.0 | 55, 17 | 1bg, 25 |
| T567 | 12 | 1, 64 | 62, 50 | 3.5 | 6.0 | 10.4 | 132 | 70 |
| T124 | 58 | 1, 43 | 1, 48 | 2.4 | 4.7 | 5.5 | 121 | 166, 170, 125 |
| T108 | 31 | 1, 157 | 1, 33 | 3.3 | 6.3 | 10.9 | 157 | 0bg, 0bg |
| T147 | 0 | 2, 272 | 0, 206 | 5.6 | 7.4 | 13.1 | 83 | 65, 83, 85 |
| T149 | 34 | 1, 138 | 0, 24 | 4.0 | 5.2 | 13.0 | 39 | 117, 29, 25 |
