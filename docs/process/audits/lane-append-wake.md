---
kind: adopted
title: the seconds the lane holds an appended red's wake for another red to join it
for: once a batch's fix-up is owed while its gate runs, each later red one pass fixes is amended into the repair at once, but its owed wake is held until no red has been added for L7R_APPEND_WAKE_S seconds (the stream's WAKE_KNOB, default WAKE_S, 90) or the gate ends, so a run of crate-after-crate reds wakes the coordinating session once, naming them all and, where every red crate builds on one red crate, that crate as the likely root (rust/gate/crates/lane_batch/src/run/stream.rs, Held; stream/root.rs)
measured: 2026-12-01
measurement: lane-72's attempt 1 (2026-12-01, 19:24:37-19:30:30Z): after its early fix-up (rust/gate lint), 16 appended wakes, one crate's lint each (rust/gate/crates/arbiter ... rust/guard), 5 to 70 s apart (median 12 s, one gap of 70 s); a hold of 60 s would have said them in 2 wakes, 90 s in 1. Not yet measured with the hold in place.
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="run::tests::stream"; make rust-test CRATE=rust/gate/crates/lane_batch ONLY="run::stream::root"; grep '"appended"' .git/l7r-lane/lane.jsonl
falsifier: over the next ten attempts with appended reds, an attempt with more than two appended wakes (the hold too short), or a fix-up builder at work that handed in before a held wake was said and so missed reds it could have mended in the same pass (the hold too long)
threshold: two such attempts in ten (GUESS; it reopens the knob)
cost: up to the hold's seconds, 90, before the session hears of the first red held, so before a builder already at work is told of it; the repair entry itself is amended at once, so a builder briefed meanwhile reads it whole
last-audited: never
cadence-days: 30
covers: KARO_APPEND_WAKE_S
covers: WAKE_KNOB
covers: WAKE_S
covers: LANE_APPEND_SETTLE_S
covers: SETTLE_S
---

468 T37: lane-72's lint woke the coordinating session crate after crate, each a "tell the builder at work on it" line, when one
shared-crate error turned every dependent crate red. No words of the GM's set the value; 90 s is a GUESS read from lane-72's gaps.
`0` says every red's wake at once, as 468 T20 built it.

468 T45 (2026-12-02): with the hold in place, lane-84 and lane-85 still woke the session twice at each gate's end - the reds read at
the end, then the tier review's reply appended at the runner's next poll, 23 s and 7 s apart (lane-72 7 s and lane-73 19 s before
it). The stream cannot hold the reply's wake (another writer, after the gate), so `make lane-wait` holds unread appended wakes
alone for `LANE_APPEND_SETTLE_S` (the lane crate's `wake::SETTLE_S`, 30 s, a GUESS from those four gaps), counted from the oldest,
and any other owed line takes them at once (rust/gate/crates/lane_watch/src/wake.rs, `settling`). Its falsifier: an attempt whose
gate-end pair is still two wakes (the window too short), measured by the same grep.
