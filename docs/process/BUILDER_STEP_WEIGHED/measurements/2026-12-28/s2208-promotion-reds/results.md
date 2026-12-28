# Why promotion went red, 2026-12-23 to 2026-12-28 (S2208)

Question: S1199 counted 80 of 464 promotions red from 2026-12-23T22:07Z to 2026-12-26T22:07Z, against 25 of 327 before, and 73 of the 80
were no compile fault. What were they, and what would make them fewer?

**Answer.** Lists kept by hand that a change left behind: 35 of the 73. The commonest single check among them is `builder-steps`, 15. The
rate has since fallen by itself to 11 of 173 (6.4%, 2026-12-26T22:07Z to 2026-12-28T01:53Z), but `builder-steps` is still 3 of those 11.

## The 73, by cause

Method: `causes.py` (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s1199-promotions-after/`) for the reds, then each log's
first failures read by hand; `python3 -I episodes.py <from> <to>`, beside this file, for what followed each and how long `develop` stood
still until its next move. A promotion red in two ways is put once, under `builder-steps` where that was one of them.

| cause | promotions |
|---|---|
| `builder-steps`: what builders are told or run is past the list | 15 |
| another list or generated file behind the tree | 20 |
| red by chance or by the machine's load: a timing, a memory figure, a place at the compiler, a program not there | 11 |
| a quick check of ids or reverts (`taken-ids`, `reverts-develop`) | 4 |
| a test and the code disagree: a real fault, or two changes meeting | 23 |

- **The 15**: 6 over a page builders read grown past its row (check-3795, 3923, 3925, 4027, 4209, 4212), 4 over a command the row lacks (3953,
  4108 and 4154 in a page, 4117 in the brief), 4 over a step of the hand-in with no row (3861, 3902, 3903, 3991), 1 over a moved file (4134).
  Five of them (3902, 3923, 3925, 3953, 4027) had a failing test too. The other ten held `develop` 182 minutes.
- **The 20**: the closure tables of `rust/gate/crates/core/src/build.rs` 6 (3772, 3773, 3810, 3811, 3812, 3890; none since 2026-12-24T20:56Z);
  a file past 1,000 lines 3 (3788, 3802, 3813); a file with no carry rule 2 (4091, 4092); the agent files behind their page 2 (3926, 4034);
  the index of make targets 2 (4182, 4208); five others once each (3863, 3916, 3957, 4025, 4030).
- **By chance**: 11 (3759, 3815, 3873, 3876, 3881, 3882, 3894, 3901, 3907, 3968, 4003), all before a failed test was first run again alone
  (2026-12-25T21:48Z).
- **The same red again**: 4060 to 4062, 4050 to 4052, 3810 to 3812 and others are one fault met two to four times, so 73 promotions are fewer faults.

## What the note would have said

The note of `own_page_told` run by a test, on 2026-12-28, over the changes at fault, each against the commit before it:

| change | promotion | told |
|---|---|---|
| 980bd7c37f | check-4154 | name no `make plan-section` |
| 0298a2690c | check-4209 | cut 1000 bytes |
| a1c9291fa5 | check-4212, 4214 | cut 80 bytes |
| 9fb0df2793 | check-4226 | cut 248 bytes |
| 236ca7fe5f, 1d7cc91853, 7139658e05, eb2b198953 | check-3795, 3953, 4108, 4027 | nothing: the pages stood in another folder then |

`python3 -I replay.py`: of 94 changes to those pages on `staging` since 2026-12-23T22:00Z, 5 took one past its bytes.

## What the figures do not show

- The causes were read by one reader from the logs, and "by chance" is a judgment on the failure's own words, not a rerun.
- `develop` standing still is not a builder waiting: what the builders lost was not measured.
- That a builder told in time would have cut the page is supposed. The looks at S2208 will show it.
