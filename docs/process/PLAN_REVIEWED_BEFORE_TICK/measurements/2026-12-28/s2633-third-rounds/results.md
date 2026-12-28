# Third rounds of plan reviews: what they changed, and what they were held for (S2633, 2026-12-28)

**The answer.** Of 20 third rounds, 2 found a serious fault and 2 an edge case. Both serious ones followed a second round that had itself found
one, so a rule that goes on past the second round only for a finding with a harm lets neither end there. Both were found by a reviewer's
third round: where the arbiter rules first, as S2633 has it, such a one is found only if he says `continue`. 9 of the 20 followed a second round that had found none.

## How it was found

`block_reviews` in `l7r-plan-reviews/`, read 2026-12-28: a round is a reviewer's row, and a task's run ends at a CLEAR or the arbiter's accept. Since
2026-12-10, 40 reviews were some task's third or later round in a run, 32 CLEAR and 8 BLOCKED. 20 were drawn evenly by day; the second round's
findings and the third's verdict were read in the reviewers' own words. One reader's judgment.

| the second round's findings | tasks | what the third found |
|---|---|---|
| a harm: 11 | 477 T356, T436, T461, T476, T487, T646, 500 T06, S1720, S1839, S1927, S90 | T476 a stalled promotion that nobody is told of, S90 seven sources recorded wrongly: serious. The other 9 were CLEAR |
| no harm: 9 | 477 T151, 485 T03, 486 T09, T11, S1539, S1711, S1751, S2586, S2625 | T09 and S1711 an edge case, S2625 an answer's words. The other 6 were CLEAR |

**Where the arbiter said `continue`.** The task counted 12 from 2026-12-25; 11 are found by their trigger (529 T14, S90, S122, S1539, S1549, S1711, S1720,
S1751, S1819, S1839, S1927). The next round was CLEAR on 9, and blocked on S90 (serious) and S1711 (an edge case).

**What is left after S2586.** On 2026-12-28, S2586's own review and S2625's reached a third round. `rounds.py 2026-12-28`: 109 tasks, 205 rounds, 1.88 a task.

## The other checks that go in rounds

- `rule-check`: the same rule now, in this task.
- The spec review (`spec-fidelity` MODE 2 and 3, capped at 5): its verdict is FAITHFUL or CHANGES REQUIRED, with no kinds. Its own task.
- `process-format`: at most two rounds of fixes by its stopping rule already, and what is left goes on. Nothing to gain.
