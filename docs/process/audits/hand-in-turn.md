---
kind: adopted
title: hand-ins onto staging take turns at the last step, one waiting at most an hour for those before it
for: a hand-in is not sent back to the start by another's landing, and its work is a commit from its first step, so a finished builder leaves nothing unsaved
measured: 2026-12-22
first-audit: the swaps lost for each won and the longest wait for a turn, two days after the coordinator's tool holds it
measurement: docs/records/measurements/2026-12-22/501-t91-hand-in-turns/results.md
command: docs/records/measurements/2026-12-22/501-t75-carry-span/carry.sh <from> <to>; docs/records/measurements/2026-12-22/501-t91-hand-in-turns/spans.sh <from> <to>
falsifier: a hand-in that waited the whole hour behind one still at work, or more than one swap lost for every five won over two days
threshold: 1 such wait, or 0.2 lost for each won (GUESS)
cost: three flock processes and one more commit a hand-in; one that builds its own tools carries its commit once more, in its turn
last-audited: 2026-12-22
cadence-days: 30
covers: TURN_WAIT_S
covers: LOCK_WAIT_S
---
501 T91, the GM 2026-12-22: "Surely there's a better way to protect unsaved work, right? ... why would a builder be finished but then have
unsaved work that we need to protect?" In the two days before, hand-ins lost 238 swaps of `staging` for 273 won, and 19 stopped after four
losses with their work uncommitted. Three parts, in `rust/gate/crates/land_hand_in/src/hand_in/`:

- `kept_work.rs`: the whole work is a commit before the hand-in does anything with it, kept at `refs/l7r/hand-in-work/<feature>-<task>`
  until it is handed in. It is not on the task branch: every reader takes a commit there as a hand-in already made (463 T158).
- `turn.rs`: one hand-in at a time reads `staging`'s tip, applies, checks and moves it; the others wait in the order they came. The swap
  still decides, so a turn that cannot be had costs time and never a wrong landing.
- `past_filing.rs`: a move of `staging` in `specs/` alone, outside the features the work touches, costs the hand-in its swap and no more.

`TURN_WAIT_S` = 3,600 is a GUESS: the 99th percentile hand-in ran 33 minutes, so an hour outlasts all but a hung one. `LOCK_WAIT_S` = 10
is a GUESS: that lock is held for a directory's listing. The turns were weighed against 501 T75, which made a carry shorter: a shorter
carry still starts over at each other hand-in, and 346 of the 922 moves were hand-ins.

A hand-in that goes on after its builder ended stands outside the builder count already, where that end is recorded (501 T09, T68:
`handout/idle.rs` reads a live `claude` in the tree, and a hand-in's process is none). Its tree is released once the work is handed in, not
before: the apply, the builds and a conflict's files are in it. Moving it to another tree was declined, since its build cache would stay
behind and each check would compile from nothing while the others wait. A hand-in that stops keeps its tree held. One stopped on lost
swaps alone with its builder gone still waits for the session: a note under 501 T81, built if two days' count finds such stops.

502 T86, 2026-12-23: a hand-in that builds its own tools takes its turn only before the swap. 501 T15's hand-in had held the head of the
line for 22 minutes, building its tools a second time and waiting for a compile place, with ten hand-ins behind it. Its build, checks and
commit are now made first, and in its turn the commit is carried onto the tip that stands, as after a lost swap; it builds again there only
where `staging` changed the code of the program that answers the checks. That is one program, where two were built: on 2026-12-22 the
second took 182 of the 442 minutes of builds inside `make builder-done` (138 builds; the `tool-build` lines of `l7r-events/`). A
hand-in's builds go ahead of the builders' other builds for a common compiler token, and never take one kept for promotion. Owed: the
minutes from a hand-in's start to its filing, and the builds of each, over a working day.
