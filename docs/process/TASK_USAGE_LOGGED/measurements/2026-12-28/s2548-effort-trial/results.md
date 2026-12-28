# Builders at low effort against medium: how the trial is read, and the two halves before it (S2548, 2026-12-28)

**The trial**: from S2548's landing a run-list task whose first id is odd is built at low effort, one whose id is even at medium
(`docs/process/audits/builder-effort.md`). `read.py` beside this page reads it from the lane's log and the usage log.

**The flag holds**: a builder started with `--effort low` wrote `"effort":"low"` in its transcript's records; three at work wrote
`medium` (2026-12-28, the records counted by grep).

**The halves alike before the trial**: `read.py 2026-12-27T00:00:00Z 2026-12-28T17:00:00Z ids`, all at medium. Price is in fresh tokens, as S2536's.

| | odd ids | even ids |
|---|---|---|
| tasks begun, finished | 202, 193 | 200, 182 |
| price a finished task, mean | 1,301 k | 1,389 k |
| price a finished task, middle | 875 k | 878 k |
| tasks with a second builder | 17.3% | 20.0% |
| builders a finished task | 1.30 | 1.44 |
| finished tasks put out of promotion for a red | 4 (2.1%) | 5 (2.7%) |

Odd against even: mean -6.3% (95% range -22.5% to +14.1%), typical -4.3% (-17.7% to +12.0%). Neither half is favored.

**How long it must run**: to show 15% less in price 4 times in 5 takes 342 finished tasks an arm, 20% takes 181, 10% takes 813. Some 110 to 130
an arm finish in a day, so 15% takes about three days. Reds are too few to tell 2% from 4% in that time: about 1,100 an arm would (a sum, not a run).

**What the price holds**: a task's builders with the agents they started, all its hand-ins and the work after them. A builder that ended with nothing handed in is
in its task's price only as far as the usage log puts it there (not checked); the count of second builders shows it apart.

**Since S2596** a small change may be built on Sonnet, at medium: `read.py` leaves every task with a builder on another model out of both arms, so
fewer tasks an arm finish in a day than the count above.
