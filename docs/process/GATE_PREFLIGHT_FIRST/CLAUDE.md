The gate and a builder's checks begin with what costs seconds, and no gate is green on a tree that moved while it ran

**Run by** `make done` through `rust/gate/crates/measure/src/preflight.rs`; `make quick`'s lines and order pinned by the
checks crate's `derived_quick.rs`.

- `cheap_first`: `make done` runs the probe refusal, the derived files, the record and its pointers, `make quick`; the first
  failure stops the gate (`GATE FAILED: preflight`) before any expensive phase.
- `builder_checks_cheap_first`: `make builder-checks` runs those of its checks that compile nothing right after the format, prints all their
  reds together, and on any red ends there, before a test or a compile. No escape: mend each red, run it again.
  The test run only reads the tree beside them: it takes no lock and no build slot until they are green.
- `promotion_cheap_first`: promotion asks the runner's own questions of a batch, then its checks that compile nothing, then the rest, each
  kind the shortest first by its last 20 runs (GUESS), an order nobody lists. A check that can compile, or that cannot be read, is never a quick one.
  A question that finds something ends the run. A quick check that fails is asked of `develop` at once, and ends the run unless `develop` fails alike.
  A prefix of the search that fails one is asked only what the batch was red in, by those crates and suites alone.
  Of its tests, those of a crate with nothing to compile start before the first build. One that fails stops no build.
- `verified_skips`: where `state verified-done` holds and `FULL` is unset, the preflight stands aside and the gate reuses.
- `derived_in_quick`: each file `cheap_first` regenerates has its check line in `make quick` and its row in `CHECKED`.
- `quick_engine_last`: `make quick` runs its text, size and ident checks first and the engine build (`building-maps`) last.
- `tree_still`: after the preflight the gate snapshots HEAD and each tracked file of its own tree differing from it; a change
  before green fails the gate (`GATE NOT GREEN: the tree moved`), naming each file, or `HEAD`. No escape: leave the tree still, run `make done` again.
- `write_held_while_gated`: a write, `git add`, commit or record-writing make landing in a tree whose own `make done` runs is refused.
  Instead: `make verify-wait` in the background, then the change. A change of `unseen_changes` passes. Escape: `GATE_WRITE_OK="<reason>"`.
- `unseen_changes`: a change the gate does not read moves nothing: the same bytes, `preflight.rs`'s lists, the review
  ledger's month files.

**Escape**: `PREFLIGHT_OK="<reason>"` skips `cheap_first` alone, logged as `preflight-ok`; `tree_still` stands. Set only for a
filed red in a check the change cannot affect, its reason naming the owning task; otherwise fix the red.
