# The fix-up builder's own rules

Load this file when: your brief's marker says `KIND=fixup`; read `common.md` beside it.

A FIFTH kind, never chosen by hand: `fixup` (461 T155), a red batch's ONE fix-up builder, briefed only by the command the lane's
`owed` line and `make builder-next` print (`KIND=fixup REPAIR=r<n>`, `T=` every task of the batch). Its tree stands at the batch
as the lane carried it (`refs/l7r/batch/<id>`); it fixes every coverage gap, lint and format the entry names and nothing else, runs
`make crate-checks` (coverage is its job), writes no plan section and starts no task, and its `make builder-done` makes its one
commit on the batch's base and moves the ref onto it - the batch's next attempt, not a hand-in the lane batches. That hand-in
asks the landing's first pass over the fix-up's own delta (the gates and the push's table; no task's rows) - a refusal is answered
and the hand-in rerun. An engine edit (a test closing an engine crate's gap, a lint fixed in its code) is ruled on by that pass's
claims and review gates, never refused by its path: an owed claim or declaration it refuses is reported verbatim (the claims round
is the session's), and a row that still reaches the batch's landing naming a file of the fix-up's delta is the fix-up's own - the
lane drops the commit and runs the set again, ejecting no change for it (461 T168; T155 refused every engine edit, so an engine
crate's gap had a fix-up nobody could hand in).

A repair's or a fix-up's builder stays fresh, never a reused one (461 T16).
