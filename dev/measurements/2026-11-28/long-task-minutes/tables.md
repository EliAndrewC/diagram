## A. builder-clock minutes by step, each task (all its builders summed)

| task | builders | 1 read | 2 red-first | 3 code+tests | 4 checks+fix | 5 plan section | 6 decide+review | 7 claims | 8 hand-in | 9 report | all |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 461 T104 | 2 | 14.9 | 0.0 | 14.0 | 24.2 | 13.6 | 11.6 | 0.2 | 9.6 | 1.0 | 89.1 |
| 461 T107 | 2 | 7.4 | 0.3 | 11.4 | 17.7 | 3.9 | 15.5 | 0.3 | 7.5 | 0.6 | 64.6 |
| 461 T101 | 5 | 16.6 | 0.0 | 24.8 | 31.6 | 2.4 | 33.4 | 0.1 | 10.5 | 4.1 | 123.6 |
| 461 T129 | 3 | 5.8 | 3.0 | 13.8 | 17.2 | 2.2 | 4.1 | 0.1 | 3.9 | 1.8 | 52.0 |
| 461 T143 | 3 | 6.8 | 0.0 | 15.2 | 36.4 | 3.0 | 10.5 | 0.1 | 1.8 | 1.6 | 75.5 |
| 461 T120 | 3 | 14.1 | 0.0 | 31.3 | 27.2 | 7.8 | 25.7 | 0.1 | 2.6 | 3.8 | 112.6 |
| 461 T152 | 3 | 7.0 | 0.0 | 11.1 | 53.1 | 6.9 | 1.9 | 0.0 | 1.3 | 2.1 | 83.4 |
| 461 T130 | 2 | 7.6 | 0.0 | 15.3 | 15.9 | 9.2 | 8.0 | 0.3 | 13.9 | 0.5 | 70.7 |
| 461 T153 | 2 | 10.9 | 0.0 | 6.7 | 8.8 | 0.3 | 13.8 | 0.0 | 5.5 | 0.4 | 46.4 |
| median | | 7.6 | 0.0 | 14.0 | 24.2 | 3.9 | 11.6 | 0.1 | 5.5 | 1.6 | 75.5 |
| range | | 5.8-16.6 | 0.0-3.0 | 6.7-31.3 | 8.8-53.1 | 0.3-13.6 | 1.9-33.4 | 0.0-0.3 | 1.3-13.9 | 0.4-4.1 | 46.4-123.6 |
| sum (share) | | 91.1 (13%) | 3.3 (0%) | 143.7 (20%) | 232.1 (32%) | 49.3 (7%) | 124.5 (17%) | 1.2 (0%) | 56.6 (8%) | 16.0 (2%) | 717.9 |
| largest single task | | 18% of row | 92% of row | 22% of row | 23% of row | 28% of row | 27% of row | 25% of row | 25% of row | 26% of row | |

## A2. the same clock by what it was doing

| task | model | advisor | make | tool | wait | stopped |
|---|---|---|---|---|---|---|
| 461 T104 | 20.2 | 2.1 | 30.0 | 15.1 | 21.6 | 0.0 |
| 461 T107 | 17.7 | 4.9 | 23.7 | 11.4 | 6.7 | 0.1 |
| 461 T101 | 39.9 | 13.4 | 20.7 | 12.6 | 37.0 | 0.0 |
| 461 T129 | 18.4 | 4.5 | 14.4 | 7.8 | 6.9 | 0.0 |
| 461 T143 | 29.1 | 9.1 | 23.1 | 6.3 | 7.9 | 0.0 |
| 461 T120 | 37.0 | 11.3 | 34.8 | 8.0 | 21.4 | 0.0 |
| 461 T152 | 29.2 | 5.1 | 31.7 | 10.7 | 6.6 | 0.0 |
| 461 T130 | 19.1 | 4.8 | 16.4 | 28.4 | 2.0 | 0.0 |
| 461 T153 | 17.3 | 6.6 | 12.5 | 1.7 | 8.4 | 0.0 |
| median | 20.2 | 5.1 | 23.1 | 10.7 | 7.9 | 0.0 |
| sum (share) | 227.9 (32%) | 62.0 (9%) | 207.3 (29%) | 102.0 (14%) | 118.6 (17%) | 0.1 (0%) |

## B. each builder

| task | builder | start-end UTC | clock min | gap before (min) | turns | out tokens | context at its last turn (k) | first tracked edit: min, turns, context k | 1 read | 3 code | 4 checks | 5 plan | 6 review | 8 hand-in |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 461 T104 | fix (whole task) | 11:56-12:57 | 61.4 |  | 122 | 91k | 307 | 9.7, 27, 164 | 9.6 | 14.0 | 24.2 | 3.2 | 9.7 | 0.0 |
| 461 T104 | closing half | 13:45-14:12 | 27.7 | 47.7 | 29 | 9k | 85 | 3.2, 5, 68 | 5.3 | 0.0 | 0.0 | 10.4 | 2.0 | 9.6 |
| 461 T107 | fix (whole task) | 11:34-12:21 | 47.3 |  | 99 | 68k | 247 | 6.8, 32, 159 | 6.5 | 7.4 | 15.3 | 3.2 | 11.5 | 2.9 |
| 461 T107 | repair r13 (carry conflict) | 16:00-16:17 | 17.3 | 218.8 | 43 | 28k | 136 | 1.0, 7, 65 | 0.8 | 4.3 | 2.4 | 0.7 | 4.4 | 4.6 |
| 461 T101 | build | 16:28-16:48 | 20.1 |  | 42 | 46k | 206 | 5.7, 22, 148 | 5.3 | 7.8 | 5.7 | 0.0 | 0.0 | 0.0 |
| 461 T101 | closing half 1 (land half) | 16:49-17:16 | 26.9 | 0.8 | 68 | 97k | 319 | 5.8, 18, 177 | 5.3 | 15.9 | 3.0 | 0.7 | 0.0 | 0.0 |
| 461 T101 | closing half 2 (paperwork, hand-in) | 17:16-17:44 | 27.5 | 0.5 | 62 | 63k | 247 | 3.6, 15, 103 | 2.8 | 0.0 | 5.9 | 1.7 | 9.4 | 7.2 |
| 461 T101 | integrate onto T125 | 17:48-18:15 | 26.7 | 3.9 | 32 | 21k | 133 | 3.1, 12, 104 | 2.8 | 1.0 | 3.9 | 0.0 | 15.7 | 3.0 |
| 461 T101 | re-apply onto main | 18:19-18:42 | 22.6 | 4.7 | 40 | 23k | 116 | 4.3, 11, 74 | 0.3 | 0.2 | 13.2 | 0.0 | 8.4 | 0.3 |
| 461 T129 | build half | 17:52-18:17 | 25.6 |  | 61 | 77k | 255 | 4.9, 19, 135 | 4.6 | 11.9 | 3.7 | 0.9 | 0.0 | 3.1 |
| 461 T129 | closing half | 18:19-18:39 | 19.9 | 2.3 | 47 | 38k | 173 | 4.5, 14, 113 | 1.1 | 4.1 | 8.1 | 1.3 | 4.2 | 0.8 |
| 461 T129 | message wordings | 18:41-18:47 | 6.5 | 1.2 | 13 | 4k | 66 | 0.2, 3, 57 | 0.1 | 0.8 | 5.4 | 0.0 | 0.0 | 0.0 |
| 461 T143 | build half | 18:13-18:41 | 28.5 |  | 53 | 88k | 256 | 6.9, 17, 156 | 5.5 | 8.3 | 11.5 | 0.3 | 0.0 | 1.8 |
| 461 T143 | closing half | 18:41-19:25 | 43.1 | 0.4 | 72 | 89k | 271 | 7.8, 21, 165 | 1.2 | 6.8 | 21.3 | 2.7 | 10.6 | 0.0 |
| 461 T143 | one message wording | 19:29-19:33 | 3.9 | 4.2 | 9 | 4k | 73 | 0.3, 2, 59 | 0.2 | 0.1 | 3.6 | 0.0 | 0.0 | 0.0 |
| 461 T120 | build half | 19:29-20:05 | 36.8 |  | 70 | 84k | 304 | 7.3, 18, 193 | 7.2 | 13.4 | 8.0 | 2.6 | 0.0 | 2.6 |
| 461 T120 | closing half | 20:08-20:45 | 37.1 | 2.3 | 65 | 54k | 224 | 6.0, 13, 138 | 1.9 | 4.7 | 8.6 | 4.1 | 17.4 | 0.0 |
| 461 T120 | T155 in the same tree | 20:45-21:24 | 38.7 | 0.7 | 77 | 90k | 297 | 5.4, 19, 175 | 5.0 | 13.2 | 10.6 | 1.1 | 8.4 | 0.0 |
| 461 T152 | build half | 19:31-19:59 | 28.8 |  | 80 | 93k | 326 | 5.2, 15, 186 | 4.8 | 7.2 | 10.0 | 3.8 | 0.0 | 1.3 |
| 461 T152 | closing half | 20:01-20:49 | 48.1 | 1.5 | 89 | 84k | 251 | 1.8, 9, 99 | 1.6 | 3.6 | 37.6 | 3.1 | 1.9 | 0.0 |
| 461 T152 | one message wording | 20:51-20:57 | 6.5 | 1.8 | 17 | 9k | 98 | 0.6, 6, 81 | 0.6 | 0.2 | 5.5 | 0.0 | 0.0 | 0.0 |
| 461 T130 | build (whole task) | 19:28-20:23 | 55.2 |  | 117 | 103k | 309 | 6.0, 21, 142 | 5.3 | 15.3 | 6.4 | 9.2 | 8.3 | 10.4 |
| 461 T130 | repair r26 (coverage) | 20:41-20:56 | 15.5 | 17.2 | 25 | 10k | 106 | 3.0, 12, 89 | 2.3 | 0.0 | 9.5 | 0.0 | 0.0 | 3.6 |
| 461 T153 | fix (whole task) | 20:12-20:49 | 37.3 |  | 53 | 94k | 243 | 9.4, 15, 150 | 8.4 | 6.5 | 6.3 | 0.3 | 13.8 | 1.7 |
| 461 T153 | repair r27 (coverage) | 21:29-21:38 | 9.2 | 39.7 | 11 | 9k | 72 | 2.7, 4, 121 | 2.5 | 0.2 | 2.5 | 0.0 | 0.0 | 3.8 |

## C. first-tier check runs (make builder-checks / crate-checks) and their reds

| task | runs | red | unseen | red kinds (a run may hold several) | minutes from a red result to the next run's result: sum; median; largest |
|---|---|---|---|---|---|
| 461 T104 | 5 | 2 | 1 | format 1, lint 1, test 2 | 5.2; 2.6; 3.5 |
| 461 T107 | 5 | 1 | 0 | format 1, lint 1 | 6.2; 6.2; 6.2 |
| 461 T101 | 15 | 2 | 5 | format 1, lint 2 | 2.7; 1.3; 1.8 |
| 461 T129 | 6 | 2 | 0 | format 2, lint 1, static 1, test 1 | 3.5; 1.8; 2.5 |
| 461 T143 | 17 | 6 | 0 | format 2, lint 4, static 1, test 1 | 8.3; 1.1; 3.1 |
| 461 T120 | 12 | 6 | 0 | format 3, lint 4, static 1, test 1 | 28.7; 3.6; 11.3 |
| 461 T152 | 17 | 4 | 3 | cover 2, lint 1, test 1 | 5.2; 1.1; 2.2 |
| 461 T130 | 5 | 1 | 3 | lint 1 | 5.8; 5.8; 5.8 |
| 461 T153 | 8 | 2 | 0 | format 1, test 1 | 2.2; 1.1; 1.3 |
| all | | | | cover 2, format 11, lint 15, static 3, test 7 | 67.7; 1.6; 11.3 (n=26) |

by the red run's kinds: test: n=4, sum 17.4, median 2.4, largest 11.3; lint: n=8, sum 15.8, median 1.2, largest 5.8; lint+format: n=4, sum 14.8, median 3.4, largest 6.2; format+static: n=2, sum 6.5, median 3.3, largest 5.7; format: n=3, sum 5.0, median 1.1, largest 3.1; cover: n=2, sum 2.9, median 1.5, largest 2.2; test+lint+format+static: n=1, sum 2.5, median 2.5, largest 2.5; test+lint+format: n=1, sum 1.7, median 1.7, largest 1.7; test+lint: n=1, sum 1.1, median 1.1, largest 1.1

## D. reviews dispatched by the builders

| task | builder | at min | kind | reviewer min | verdict |
|---|---|---|---|---|---|
| 461 T104 | fix (whole task) | 44.6 | spec-fidelity: Plan review 461 T104 blocks | 6.5 | BLOCKED |
| 461 T104 | closing half | 16.2 | spec-fidelity: Plan review 461 T104 round 2 | 1.6 | CLEAR |
| 461 T107 | fix (whole task) | 30.4 | spec-fidelity: Plan review T107 blocks | 3.9 | CLEAR |
| 461 T107 | fix (whole task) | 35.3 | spec-fidelity: Plan review T107 round 2 | 0.8 | CLEAR |
| 461 T107 | fix (whole task) | 41.4 | spec-fidelity: Plan section review T107 | 2.9 | CLEAR |
| 461 T107 | repair r13 (carry conflict) | 11.3 | spec-fidelity: Plan review 461 T107 | 1.4 | CLEAR |
| 461 T101 | closing half 2 (paperwork, hand-in) | 5.6 | spec-fidelity: Plan review 461 T101 | 3.3 | BLOCKED |
| 461 T101 | closing half 2 (paperwork, hand-in) | 16.8 | spec-fidelity: Plan review 461 T101 round 2 | 1.5 | CLEAR |
| 461 T101 | closing half 2 (paperwork, hand-in) | 24.7 | spec-fidelity: Plan delta review 461 blocks | 1.1 | CLEAR |
| 461 T129 | closing half | 14.8 | spec-fidelity: Plan review 461 T129 | 1.8 | CLEAR |
| 461 T143 | closing half | 2.3 | claude-code-guide: Stop hook notice protocol | 0.6 | ? |
| 461 T143 | closing half | 20.0 | spec-fidelity: Plan review 461 T143 | 4.6 | BLOCKED |
| 461 T143 | closing half | 32.9 | spec-fidelity: Plan review 461 T143 round 2 | 3.5 | CLEAR |
| 461 T120 | closing half | 18.7 | spec-fidelity: Plan review 461 T120 section | 8.3 | BLOCKED |
| 461 T120 | closing half | 28.3 | spec-fidelity: Plan review 461 T120 round 2 | 3.5 | CLEAR |
| 461 T120 | closing half | 28.3 | spec-fidelity: Plan review 461 blocks round 2 | 1.8 | CLEAR |
| 461 T120 | closing half | 35.7 | spec-fidelity: Plan review 461 D6 block | 1.0 | CLEAR |
| 461 T120 | T155 in the same tree | 18.6 | general-purpose: Trace landing first-pass ownership rules | 5.9 | ? |
| 461 T120 | T155 in the same tree | 31.7 | spec-fidelity: Plan review 461 T155 | 6.2 | BLOCKED |
| 461 T152 | closing half | 19.6 | spec-fidelity: Plan review 461 T152 | 4.5 | BLOCKED |
| 461 T152 | closing half | 39.3 | spec-fidelity: Plan review 461 T152 round 2 | 5.0 | CLEAR |
| 461 T130 | build (whole task) | 36.5 | spec-fidelity: Plan review 461 T130 | 4.0 | CLEAR |
| 461 T130 | build (whole task) | 40.7 | spec-fidelity: Plan delta review 461 | 1.0 | CLEAR |
| 461 T153 | fix (whole task) | 21.9 | spec-fidelity: Plan review 461 T153 | 2.8 | BLOCKED |
| 461 T153 | fix (whole task) | 31.5 | spec-fidelity: Plan review 461 T153 round 2 | 2.9 | CLEAR |

## E. make decide, advisor, hand-in

| task | decide runs | refused runs | findings counted | advisor calls | advisor min | builder-done runs |
|---|---|---|---|---|---|---|
| 461 T104 | 4 | 4 | 2 | 1 | 2.1 | 1 |
| 461 T107 | 6 | 2 | 1 | 3 | 4.9 | 3 |
| 461 T101 | 4 | 4 | 7 | 9 | 13.4 | 4 |
| 461 T129 | 2 | 2 | 5 | 3 | 4.5 | 2 |
| 461 T143 | 2 | 2 | 12 | 4 | 9.1 | 2 |
| 461 T120 | 4 | 4 | 11 | 6 | 11.3 | 1 |
| 461 T152 | 2 | 2 | 9 | 4 | 5.1 | 1 |
| 461 T130 | 2 | 2 | 1 | 2 | 4.8 | 3 |
| 461 T153 | 4 | 4 | 3 | 3 | 6.6 | 3 |
