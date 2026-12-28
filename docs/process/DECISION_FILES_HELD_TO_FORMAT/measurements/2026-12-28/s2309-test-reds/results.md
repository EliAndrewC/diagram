# Which tests the check refuses for naming no rule (2026-12-28, S2309)

`python3 -I tests.py /diagram 2026-12-28T02:44 2026-12-28T06:45`, over the builders' transcripts: 44 of 605 runs, in 33 of 113 sessions, were
refused such a test, the commonest red of the checks that compile nothing. Each test counted once a session, file and decision:

| the rule its `Asserts` lines name on `staging` | there before | the builder's own |
|---|---|---|
| another decision's alone | 98 | 5 |
| the asked decision's and another's | 0 | 12 |
| the asked decision's alone | 7 | 22 |
| none | 35 | 6 |
| the test is gone | 1 | 6 |

12 pairs of a file and a decision were not read: a guard's suite, or a file no longer on `staging`. In 9 of the 39 runs read, every refused test
names another decision's rule alone, so the run would have passed. In 16 every one names another's, some with the asked one's beside it, which
may have been written to answer the refusal. So 9 to 16 of 39 are taken away, and the rest are tests that name nothing.

The baseline counted anew by the changed check over the whole tree: 660 tests in 16 rows before, 122 in 9 after.
