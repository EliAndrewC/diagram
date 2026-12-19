---
kind: adopted
title: a red batch's fix-up, and the bound on its wait
for: a batch whose gate is red only in what one pass fixes - lines no test reaches, a lint, a format - ejects nothing: one fix-up builder works on top of the whole batch, the batch is gated once more and lands whole (461 T120; US4, FR-004 as amended 2026-11-28); and make lane-wait says once a batch that has awaited its fix-up's commit for FIXUP_STALL_S (3 hours, LANE_FIXUP_STALL_S), its runner alive or ended
measured: unmeasured
first-audit: the first ten batches that ask a fix-up - for each, the gate runs and the minutes from its fixup line to its landed line, beside what the same reds cost before it (one repair builder and one further gate a placed change); and the minutes from each fixup line to the next carry line, the fix-up builder's own time, which sets the bound
measurement: none of the fix-up itself: no fix-up builder has run. What it answers, measured 2026-11-28 from l7r-lane/lane.jsonl: 29 gate runs had landed 15 changes, each placed red ejecting its change to a repair builder and a further gate of its own (the session's count, in specs/461-landing-lane/request.md); batch 461-6's one coverage gap ejected its change as repair r12
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="fixup awaiting one_pass"
falsifier: batches that ask a fix-up landing in more gate runs, or more minutes, than the ejections they replace; or an awaiting line written for a batch whose fix-up builder was at work and inside its usual time
threshold: more runs or minutes over the first ten such batches (GUESS); one awaiting line for a builder at work (it reopens the knob)
cost: one more gate a batch red in both kinds (the other kind's change ejected first); the wait reads the lane's log each 5 s poll whether or not the runner lives (it read it only for a live runner before)
last-audited: never
cadence-days: 30
covers: FIXUP_STALL_S
covers: FIXUP_UNBUILT_S
covers: landing refusal land/cheap.rs #8
covers: landing refusal land/cheap.rs #9
covers: REPAIRS_LOCK_S
---

461 T120's build half (`rust/gate/crates/lane_batch/src/run/fixup.rs`, `rust/gate/crates/lane_watch/src/wake.rs`,
`rust/guard/shared/lane/src/lane_log.rs`). The GM, 2026-11-28: "I would have expected that we'd be doing something like "6 tasks landed,
so let's fix all the coverage issues allat once"."

FIXUP_STALL_S is a GUESS chosen by the task's builder with nothing behind it: a batch awaiting its fix-up is waiting, not stalled,
so the 45-minute stall bound (`docs/process/audits/test-run-ceiling.md`) and the dead runner's line never fire on it, and this longer bound
is the one word the lane says if the commit never comes - the fix-up's wake may be the last line it writes, and every later
hand-in waits behind the open batch. None was weighed and declined: a builder never briefed would leave the lane silent for good.
Three hours is to be replaced by a figure from the first fix-up builders' own times.

Weighed and not built here: a second fix-up for a batch whose first did not close every gap (one a batch: a red the fix-up's own
gate shows again is ejected by the rules before it, US4); a fix-up asked inside a halving; a fix-up for a red of both kinds that
one line places on several changes (halved as before).

## The unbuilt ceiling (464 T158)

FIXUP_UNBUILT_S (`LANE_FIXUP_UNBUILT_S`, 45 minutes, a GUESS; `rust/gate/crates/lane_batch/src/run/fixup/stuck.rs`): the live
runner's own line for a fix-up owed with no commit, counted from the later of the `fixup` line and the newest pool `brief` naming the
repair, and said again each further ceiling. WHY: lane-43's r80 stopped at its builder's context cap ~13:30Z 2026-11-30 and the
runner waited on its ref about 12 hours, writing nothing (the round arbiter's ruling `ask:lane-43-end`). Measured 2026-12-01 from
`l7r-lane/lane.jsonl` and `builder-pool.log`: of the twelve fix-ups asked, eleven arrived 8 to 50 minutes after their brief
(median 15; lane-34's r66 the slowest, 50 - this ceiling would have said it once, 5 minutes early); r80 never did. Falsifier: an
unbuilt line written for a fix-up whose builder was at work and whose commit then came inside its usual time, more than once in the
next ten fix-ups (raise the knob). In the same file, a batch whose every change `origin/main` holds ends itself as superseded, its
ref deleted and its fix-up's pool tree released - no knob.

**The repairs log's lock wait (lane-72 fix-up r112, review f116).** `REPAIRS_LOCK_S` (30 s, `rust/guard/shared/lane/src/lane_log/write.rs`,
a GUESS knob): how long a writer of `l7r-lane/repairs.jsonl` waits for `repairs.lock` before refusing - far past one read and write
of the file. Why the lock: the lane is not the file's one writer (`take_main.rs` files `integrate` entries from a handout's process
too), and an entry appended between `amend`'s read and its rename was lost. Falsifier: a refused repair write (its error names the
lock) while no writer was hung; threshold one in thirty days. Covered here by 474 T40 (2026-12-02), after it reached main with no
entry by the staged route.
