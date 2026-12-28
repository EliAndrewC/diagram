# What each of the builders' standing steps should take (S2311, 2026-12-28)

Question: what should one run of each step take, in processor seconds, and which stand ten times above it?

**Answer.** Each of the 51 rows with no sum now has one, in `rust/gate/crates/checks/builder-steps.json` (`should`, `should_sum`, `takes`). Eight stand ten
times or more above it, and each names an open task:

| step | should | takes | times | task |
|---|---|---|---|---|
| `check md-size` | 0.07 | 1.86 | 27 | S2288a; S2320 mends its git questions and was being built that day |
| `make builder-next` | 0.3 | 7.4 | 25 | S1002 |
| `part pick` of a hand-in | 0.2 | 3.5 | 17 | S2321 |
| `check spec-lint` | 0.06 | 0.94 | 16 | S2274 |
| `first-pass` of a hand-in | 0.25 | 3.9 | 16 | S2321 |
| `apply` of a hand-in | 0.24 | 3.5 | 15 | S2321 |
| `check comment-form` | 0.06 | 0.84 | 14 | S2274 |
| `make plan-section` | 0.15 | 1.86 | 12 | S2336, filed here |

Close below ten, where the scatter could put them on either side: `rust comments` 8.7, `tick` 8.7, `keep` 8.6, `part scratch` 8.5,
`make guard-messages` 7.8, `part lists` 7.5, `check feature-sets` 7.2, `swap` 7. `make wait-reply` stands 5 times above and names S2278 all the same: the walk reads its
clock, which is the wait. The hand-in whole should take 2.7 and took 19.1, 7 times above. `check process-idents`, whose row named the closed S2288, now says
the 1.8 that task measured after its mend; the runs of it by hand in `checks.txt` were of a build without that mend and are not used.

## Method

- **`should`**: each thing the step must read, start or write, with its size and rate; every sum is a GUESS put together from measured parts. The parts: a git
  status 0.25 and the rates of `/diagram/.git/l7r-reports/first-principles-S2227.md`; git's other calls, the least of three (`git-calls.txt`); the start of a
  kept build whose path is given, 0.05 (`checks.txt`, `rust base`). What changed is asked once a run and counted on one row alone, that of `builder-green.sh`.
- **`takes`**, of several kinds, and each row says which:
  - by hand, 11 rows: user and system time, the middle of three runs, at a one-minute load of 39 (`checks.sh`, `checks.txt`; `meets-staging.sh refuse` was run apart:
    0.53, 0.51, 0.54). Three rows of the hand-in, `settle`, `part stage` and `part index`, are the sum of their git calls by hand.
  - by the clock on a quiet machine: the median of the runs since 2026-12-26 that ended at a load under 22 on 22 cores (`quiet.py`, `quiet.txt`). In the
    checks timed both ways the processor time was 0.5 to 1.9 times the clock.
  - watched from outside, seven steps of the hand-in: S2298 read the processor time of 19 live hand-ins from `/proc` that day, refused ones among them, and gives
    means (`/diagram/.git/l7r-reports/standalone-S2298.md`, S2321): whole 19.1, `first-pass` 3.9, `part pick` 3.5 (put down for `apply` too), `keep` 3.0, `tick` 2.6,
    `part lists` 7.4 in ten of them. They were busy hours: the quiet clock has 0.46 for `part pick` at the middle. Processor seconds are what the field asks,
    so they stand in the rows. S2298 then cut `part lists`, and expects 1 to 2 of it: its row says 1.5, a GUESS.
  - `make crate-checks`, 33: no call of it ended in those quiet hours, so the medians of its phases over one crate, since 2026-12-15 at a load under 22, are
    added (`phases.py`, `phases.txt`): lint 1.0, build 7.1, test 8.0, coverage build 11.6 (6 runs alone) and coverage run 5.3. Whole runs in the log are of many
    crates and took from 10 minutes to hours. An earlier 170 here was the limit its calls are cut at, and no measurement.
  - `rust test --reaching`, from S2227 taken apart; the five asks and `direct`, a GUESS, since no line of the log is theirs alone.

## Do the parts add up

- The hand-in's rows, parts and asks aside, add to 2.9. Two are left out: `resume` (0.3), taken in place of `apply` once a hand-in has stopped, and `carry`
  (0.3), taken only after a lost swap (`phases.txt` says how often). That leaves 2.3, and 2.7 with the kept commit's 0.4, where the account of S2227 had 2
  from a shorter list.
- An apply writes a conflict record that is named `carry` too (`src` overlap). `quiet.py` first counted it as the step, 105 runs of 0.33; the step ran 5 times,
  median 1.06. `make builder-steps-cost` and the look's walk still count both (S2341).
- The checks that compile nothing add to 1.75 a run, process-idents and the format among them; the account had 1.6 (4.8 over three runs).
- The medians of the hand-in's steps, those two aside, add to 7.4 where the whole is 6.4 by the same clock: they are medians of different runs.

## What it does not show

- `takes` by the clock holds waits: `make rust-test` and `make guard-messages` wait for a build slot within it, so they may stand nearer their
  sum than the row says.
- By hand the three runs of a check lie within a quarter of one another, but for `make switches` (0.78, 0.78, 1.24) and `check process-idents` (25.2, 15.8, 6.8,
  not used).
- The by-hand figures were taken at a load of 39, where git's calls cost about twice a quiet machine's, and the sums use the quiet rates.
- The hand-in's other steps have the clock alone. S2298 puts `cpu` on the line of each step, and no hand-in in the log holds it yet; the look reads it there.
- Steps with no row (`reach-pick`, `shared-back`, `shared-build`) are not summed here; S2084 settles them.
- No reader has judged the sums. The verdicts on the rows were given before the sums stood there.
