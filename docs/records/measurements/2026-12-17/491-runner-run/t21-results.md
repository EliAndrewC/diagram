# 491 T21: the lane_batch crate's deciders, their branch figure (measured 2026-12-21)

Plan D5 asks each module's task to run `cargo llvm-cov --branch` over its crate and record the decider's branch figure. T09's item
(3) runs it over the lane crate alone. 491 T17's plan review (round 2, 2026-12-20) asked for the same figure over
`rust/gate/crates/lane_batch`, whose new deciders T16-T20 built. This record gives that figure, before and after four tests added for
the arms that no test reached.

## Method

- **The run.** No make target runs `cargo llvm-cov --branch`, so it ran directly, as T03's did, with the hook's override naming D5.
  The command was `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=/tmp/491-t21-target cargo llvm-cov --branch --json -j 4 -p l7r_gate_lane_batch
  --lib -- --skip e2e::`, run in `rust/gate` of pool tree b5 at staging's tip `6aa69c2703`, which holds T16-T20. That is the crate's
  unit tests only: the 17 kept real-git `e2e::` tests are left out, so a figure says what the tests on values reach.
- **The figure.** `t21-branch-arms.py <report>` reads the report's `branches` for each file. LLVM lists a generic function's branch
  once per instantiation, so the summary's own count for `run/fixup/head/step.rs` (48 of 50) counted arms that another
  instantiation reached. The script merges the entries by (line, column), so an arm counts as reached where any instantiation
  reached it. It prints each file's arms reached of all, its lines, and each arm missed (`line:column true|false`; on a `let ...
  else`, `true` is the pattern matched).
- **The tables.** `t21-branch-before.tsv` is the first run (579 passed, 0 failed). `t21-branch-after.tsv` is the run with this
  task's tests (583 passed, 0 failed).

## Figures

The deciders T16-T20 built, from the unit tests alone:

| file | task | arms before | arms after |
|---|---|---|---|
| `fixup_carry/onto.rs` (`next`) | T17 | 10 of 10 | 10 of 10 |
| `fixup_carry/conflicts.rs` (`next`) | T17 | 12 of 14 | 12 of 14 |
| `run/snapshot/red/onto.rs` | T18 | 14 of 14 | 14 of 14 |
| `run/snapshot/red/candidate/step.rs` | T18 | 14 of 14 | 14 of 14 |
| `run/snapshot/red/bisect/gate.rs` | T18 | 6 of 8 | 6 of 8 |
| `run/snapshot/red/hunks.rs` | T18 | 12 of 16 | 12 of 16 |
| `run/snapshot/recheck/step.rs`, `recheck.rs` | T19 | 10 of 10, 26 of 26 | 10 of 10, 26 of 26 |
| `run/fixup/head/step.rs` | T19 | 49 of 50 | 50 of 50 |
| `run/repeat.rs` (`content_of`, `answered`) | T20 | 46 of 48 | 48 of 48 |
| `eject_ask.rs` | T16 | 41 of 42 | 42 of 42 |
| `run/snapshot/out.rs` | T16, T18 | 34 of 38 | 35 of 38 |
| `fixup_carry/stands.rs` (`unheld`) | T16 | 52 of 56 | 52 of 56 |

Each decider function (`onto::next`, `conflicts::next`, `red::onto`, `candidate::step`, `bisect::gate`'s decider, `recheck::step`,
`head::step::stand`, `stands::unheld`) has every arm reached.

- **The arms given a test (5).** None of these needs git:
  - `repeat::runner_line`'s `stop` test false: a line of no runner between a restart and a start
    (`a_start_after_another_supervisor_s_restart_is_by_hand_and_a_batch_line_between_changes_nothing`).
  - `answered`'s restart by a supervisor other than the lane's, in the same test.
  - `head::step::taken` on a held line that is no object (`a_held_line_that_is_no_object_is_taken_as_it_stands`).
  - `out::held_all` on a change that two hold-outs took (`a_change_two_hold_outs_took_is_named_once`).
  - `eject_ask::asked` on another batch's ask of the same change
    (`another_batch_s_ask_of_the_change_does_not_refuse_this_batch_s`).
- **The arms left (10), each in an actor.** Each is a git or make call, or reads one, so only the kept `e2e::` tests reach it (plan
  D1, D4):
  - `conflicts::act`'s write and `git add` (244).
  - `stands::narrow`'s `git diff-tree` reading (215, 222, 230).
  - `bisect::gate::act`'s gate call failing (130).
  - `hunks::rust_compiles` with crates to compile (128), `ours`'s write and `git add` (148), and `take`'s blob reading (184).
  - `out::hold_out`'s `brings` (108), `whose`'s `same` (210) and `hold_again` with changes held (310), each of which reads git.

## Not measured

- The `e2e::` tests' share of these arms. With them in the run, the actors' arms are their reach, and D5 asks for the decider's figure.
- The crate's unit tests with `git` and `make` off `PATH`. That is T09's item (3) and SC-001's run, and T17-T20 each ran it for
  their own modules.
