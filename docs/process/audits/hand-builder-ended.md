---
kind: adopted
title: a hand-dispatched builder's end, recorded at its stop
for: a tree left held by an ended builder keeps no builder from starting
measured: 2026-12-21
measurement: b7 stood held for 501 T01 from 12:24:05Z to 14:04:00Z on 2026-12-21, for about an hour of it with no builder at work (its task line); of 191 builders of 2026-12-18 to 12-21 none had its transcript move after its last stop's line, and 38 stopped more than once (each transcript's mtime against its last SubagentStop in the event logs)
command: grep '"event":"builder-ended"' /diagram/.git/builder-pool.log
falsifier: ends read as standing whose builder was still at work - a later line of its transcript, with no brief between - as a share of the ends recorded
threshold: 5% of the ends over two weeks (GUESS)
cost: one short read of the stopping agent's first line and one appended line a builder's stop, unmeasured
last-audited: never
cadence-days: 30
covers: MOVED_S
---
The builder count passed over a held tree only where the lane's runner had logged its builder's end (477 T698); a builder the
session dispatches left no such line. The builder-stop guard now writes it (`rust/guard/shared/queue/src/handout/idle/hand.rs`).
`MOVED_S`, 30 s, is how far past that end the transcript may move and the end still stand: any small allowance serves, since no
transcript moved after its last stop, so 30 is a GUESS with room to spare. Weighed against a bound on a transcript's silence alone,
which would hold the place until it ran out and could end a builder in a long quiet call.
