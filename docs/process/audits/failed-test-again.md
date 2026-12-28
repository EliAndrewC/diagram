---
kind: adopted
title: a test that failed in promotion is run again alone, and one that then passes is filed
for: promotion is not held by chance, and a fault that shows now and then is still mended
measured: 2026-12-28
measurement: before - 10 of the 52 promotion failures from 2026-12-22 to 2026-12-25 that named a test were chance, and held it about 222 minutes (docs/process/RED_CHARGED_TO_ITS_CAUSE/history.md); after - 144 test-again rows in l7r-lane/lane.jsonl from 2026-12-25T21:48Z to 2026-12-27T17:03Z, 12 of them passed the second time
command: jq -c 'select(.event == "test-again")' /diagram/.git/l7r-lane/lane.jsonl
falsifier: tests reported so whose fault was in the code the batch brought
threshold: more than 2 of the first 20 reported (GUESS; the decision's own), looked at once 20 are, or on 2027-01-25
cost: a few tests run again in a program that stands built, and one filing for each that passes
last-audited: never
cadence-days: 28
covers: SOON_S
---

`RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone`, where what was weighed is kept.

`SOON_S`, 7 days, a GUESS (`rust/gate/crates/lane_tier/src/snapshot/again.rs`): a test reported a second time within it goes to the front of the
queue. Too long where tasks put first so are for tests that then never fail again; too short where the same test comes back every other week and
its task is never reached.
