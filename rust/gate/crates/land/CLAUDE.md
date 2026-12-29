# `land`: the command line of `karo-gate land`

Thin: it parses and hands on. The work is in the five crates beside it that `rust/gate/CLAUDE.md` lists.

Here, under `src/`:

- `verbs.rs`: every `--flag` that is not a landing, and the function it calls. Start here from a command.
- `lane_door.rs`: what `karo-gate land` and `karo-gate tick` ask of the lane, as the trait `LaneSteps`; the lane's program answers it in
  `rust/gate/programs/lane/src/lane_steps.rs`. This crate names no lane crate.
- `doors.rs`: the hand-in and the landing with their variables passed in, for the lane's flow test (`lane_flow/src/flow/tests/`).
