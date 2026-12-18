---
kind: adopted
title: the tier review bundle's per-change diff cap
for: one review agent reads a whole develop-to-main batch's diffs without one large change crowding out the rest of its context
measured: unmeasured
first-audit: over the first ten tier-review bundles (`l7r-lane/reviews/<batch>.md`), each change's diff size against the cap, how many were cut, and whether a finding was later raised on a cut change's unread part
measurement: none yet; set as a GUESS knob by 464 T06 (2026-11-29), its comment stating the median hand-in's diff is well under it
command: make tier-review DO=bundle BATCH=<id>, then wc -c over each change's section
falsifier: a finding the develop-to-main tier missed that lay in the cut part of a change's diff, or a bundle whose cut changes exceed a third of its changes
threshold: one such missed finding, or a third of a bundle's changes cut (GUESS)
cost: make task-time books the review's dispatch under the develop-to-main tier
last-audited: never
cadence-days: 14
covers: DIFF_CAP
---
A change's diff is cut at `DIFF_CAP` bytes (40,000) in the tier review's bundle (`rust/gate/crates/lane_dispatch/src/review.rs`), the rest named
by its `git show`, so the one `spec-fidelity` agent that reviews a whole batch is not handed a single change large enough to crowd out
the others. Weighed: no cap (one large change can take most of the agent's context, the batch's other changes read thinly); a cap per
batch (the cut then falls on whichever changes come last, by order rather than size). Filed as 464 T18 by 464 T08's builder; written
by the session at the push that carries T06, 2026-11-29.
