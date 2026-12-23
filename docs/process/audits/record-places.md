---
kind: adopted
title: the record's heavy commands take turns on the machine
for: the knob record-places (3) of make tiers (511 T04) - each `l7r-gate record check-bundle`, `record-owed`, `apply-edits` and `modal-bundle` holds the flock of one of the machine's places from before it reads anything to its end (rust/gate/crates/record/src/record/places.rs); how often a waiting call looks (1 s) and says so (60 s), the longest a landing's record gate waits before it runs all the same (15 minutes, scripts/gates/entry-gate.sh; every other call, a hand-in's record gate among them, waits on), and how many readers mark the base's pages at once (8, rust/gate/crates/core/src/record/units.rs)
measured: 2026-12-23
measurement: peak resident memory by /usr/bin/time on tree pages3, question 0471, before and after 511 T04 - quote-check bundle 223 and 91 MB, record-format 238 and 107 MB, translation-check 223 and 214 MB, record-owed 224 and 202 MB (511 T62 holds the translation pairs)
first-audit: once ten sessions have run beside another, the waits said and memguard's kills
command: make tiers
falsifier: memguard kills a process while three of these commands run, or a record gate waits past its 15 minutes
threshold: either twice in a week (GUESS)
cost: one lock file a place, and a second's look a waiting call
last-audited: never
cadence-days: 30
covers: record-places
covers: RECORD_PLACES
covers: POLL
covers: NOTICE
covers: L7R_RECORD_PLACES_MOST
covers: READERS
---

It replaces the coordinating session's stopgap of 2026-12-22, a `make` on the research sessions' PATH that let two, then three, run at
once: that one held a call only where the session's PATH named it, and said nothing of the wait.

At 2026-12-23 01:41Z seven bundles of 208 to 228 MB each started within a minute, the container stood at 11.1 of its 12 GB, and memguard
killed three processes. The count, the times and the readers are GUESSes, unmeasured.
