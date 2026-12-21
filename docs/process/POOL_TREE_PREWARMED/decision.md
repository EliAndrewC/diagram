# POOL_TREE_PREWARMED: a pool tree's moved crates are built while its builder reads

## The decision

A pool tree handed out (and one released, while it stands idle) is pre-warmed: `l7r-gate rust prewarm --since <the tree's warm
commit>`, started detached by `make builder-tree`, asks the test build (`cargo test --no-run`) of each crate whose build reads a
file the commits since moved, fewest dependencies first, then each pass of their lint, so the builder's first run of the checks
finds them fresh (451 T316, T411; the GM 2026-11-26, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-26: a pool tree
pre-warmed at its handout (451 T316)"). Its rules:

- **It starts a crate only while a slot is spare.** It takes a build slot only where one is free at that instant and a second is
  free beside it, never waits in the slots' queue, and with one slot on the machine builds nothing (451 T316).
- **It never cuts a build in flight.** A real run of the checks in its tree, no slot spare, a moved HEAD or its ceiling ends it
  before its next crate, the crate in flight always finished, its slot held to that build's end: a rustc killed past its front
  end leaves an incremental session no later build links from (451 T336, 470 T42, 468 T240). The one exception: while a build on
  the critical path waits for a slot it kills the build in flight and asks it again once none waits (477 T706).
- **A hung build is killed.** One crate's build still running at `HUNG_S` is read from `/proc`, then its process group killed,
  and the pre-warm starts nothing more (470 T18, T20); a build whose pre-warm is gone is swept past the same bound (470 T84).
- **It fails nothing and is booked apart.** It exits 0 whatever cargo said, one pre-warm a tree at a time (`prewarm.lock`), its
  cargo calls written as `prewarm` Phase lines that `make task-time` puts in no task's compile; it writes the tree's warm commit
  only once every build it was asked ended green, and keeps each green build so the next leaves it out (470 T08, 468 T237).

A link a cut or a kill leaves mixed is healed once by the test build itself, `COMPILER_RUNS_SUPERVISED.heal_lock_bounded`'s rule.

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `CEILING_S`, `L7R_PREWARM_CEILING` (`rust/gate/crates/rustc/src/rustc/prewarm.rs`) | 900 s | GUESS | the build slot's own ceiling, past the 4.6 to 5.7 minutes a builder reads before its first edit |
| `HUNG_S`, `L7R_PREWARM_HUNG` (same file) | 900 s | GUESS | eleven times the longest crate pre-warmed on 2026-11-26 (`rust/mode_a`, 82.7 s); a hung line for a crate whose next build ran under it |
| `POLL` (same file) | 500 ms | GUESS | the slot's and the run lock's own half second |

`L7R_PREWARM=0` is no pre-warm; `L7R_PREWARM_LINT=0` warms the test builds alone.

## Its record

The measurements, the falsifier, the threshold, the cost accepted and the alternatives priced stand in the audit entry
`docs/process/audits/builder-prewarm.md` (`make audits`); each rule's own measurement stands at its site in
`rust/gate/crates/rustc/src/rustc/prewarm.rs`'s header. This decision does not copy them.
