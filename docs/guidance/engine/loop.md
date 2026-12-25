# The iteration loop: what to run, how much to re-run, and the remote runs

**Load this file when:** You are about to run the gate or a pool sweep, or you are deciding how much to re-run after a change.

The short always-on version of each rule is in the engine index, [`l7r/diagram/CLAUDE.md`](../../../l7r/diagram/CLAUDE.md);
the ladder itself (`make quick` -> `make done`) is the root `CLAUDE.md`'s. What a test costs, how to read a timing on
this box, and the levers already withdrawn are in [`test-cost.md`](test-cost.md). Live costs are asked of the record
(`make audit`, `scripts/measure/gatecost.py <target>`), never typed here: prose cannot tell you it went stale.

## Iterate on the motivating map; let the cache skip the rest

Run the red/green loop against the ONE map (or fixture) that shows the defect, where cycles are cheap, and reserve
the whole gate for after that map is green:

    make map MAP=pool/hamlets/sawada       # draw ONE map through the generation cache: CACHED, REGENERATED or FROZEN
    make cohort N=24                                     # roll N seeds of the hamlet tier, fanned out (JOBS=<workers>)
    make rust-test CRATE=rust/mode_a                     # the pool sweep: every pool sheet through its tier's checks (`make maps` left with the Python engine, its name with 449 T223)

`make map` (one Rust driver over the generation cache since feature 449 T221, [`rust/gate/crates/pool/cache.md`](../../../rust/gate/crates/pool/cache.md)) draws a map only if
something that map depends on actually changed - its spec, a file its engine read or looked for, its engine's binary, the font set -
and prints `CACHED`, `REGENERATED` with why, or (a frozen legacy map) `FROZEN`; `MAP=--all` does every live map in one run, the
read table held once for all of them. A run holds the cache's lock, so two in one tree wait their turn. A whole-pool regen is an ITERATION convenience, never a pre-gate step: the gate
verifies the pool itself and render-sync regenerates the checkout's (`/diagram`'s) renders from main's own tip
([`docs/process/iteration-loop.md`](../../process/iteration-loop.md) has the evidence).

**Score a perf change by A/B-ing the ONE map against HEAD**, never on the gate's total, which is a BUDGET that grows
with every rule for reasons unrelated to generator speed. Anti-pattern on record: using the full suite as the FIRST
check of an engine change - a failure that would have surfaced in ~6 s on one map surfaced 17 minutes in.

## A generator feature: the reference settlement first, then the pool

(The GM, 2026-08-23, feature 126. The plan template asks some of these; no check holds them.)

- **Every step is two tasks**: working on the reference settlement, then, separately and with its own verification, working across the
  pool. A task list that says only "make X work" is incomplete.
- **The reference hamlet is Inashiro** (`TIERS` in `rust/gate/crates/pool/src/maps.rs`). A feature may name a better one, and says why.
- **Each settlement tier that gains a live generator gains a row in that table and a named reference map**: villages, towns and cities
  as they come.
- **There is no second command for the same job.** One command that picks its own scope replaced two that relied on the session
  choosing rightly, a choice its own author got wrong within six hours: *"Just remembering to do the right thing always is much worse
  than having good tooling."* (from that ruling's
  text, which names no speaker.)
- **A feature that adds a knob owes one artifact for each VALUE of it**, not one for each artifact in the pool: three maps, not
  forty-eight.
- **One verification at the end of a batch**, never one for each rule in it (2026-08-26, feature 133 T10).

## NEVER re-run what `make done` just ran, and never beside it

- **A green `make done` already covers every test.** Re-running any of them "to be sure" buys nothing - the gate is
  the proof (one such re-run once cost 19% of a feature's wall clock). Re-run only what changed since it went green.
- **Do not run a test BESIDE the running gate** - not merely wasteful, but a source of false RED. Both runs
  regenerate the same live maps in the same tree, and a test that snapshots a manifest and reads it back read `b''`
  from a second writer mid-write (2026-08-16, feature 116). Determinism makes concurrent writers safe for the BYTES;
  it does not make them safe for a test that reads a file someone else is rewriting.

## NEVER poll a backgrounded command

A backgrounded Bash command NOTIFIES you when it exits: background the gate, spend the turn on the docs or the
commit message, and act on the notification. the no-poll guard (`rust/guard/command_rules/src/guards/no_poll_hooks.rs`) enforces it (`docs/process/guards/CLAUDE.md` has the rule and the
self-matching `pgrep` story). Keep the backgrounded command simple enough that its EXIT CODE is real -
`make done > <log> 2>&1` and nothing more: a wrapper ending in `; echo EXIT=$?` exits 0 whatever make did, and once
reported a red gate green. The log's tail is the authority; the notification is a summary of the wrapper.

## Before the gate, run the WHOLE affected test file - not a `-k` subset

<!-- PROCESS: GATE_RUNS_WHOLE_SUITE.whole_before_gate -->

A `-k torii` pre-gate check once missed the existing test the change broke and paid a whole extra gate round trip.
The whole files for the modules you touched reach every test the change can (the gate-hooks guard (`rust/guard/command_rules/src/guards/gate_hooks.rs`) refuses a `-k` subset
as the only run before the gate):

<!-- PROCESS: EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence -->

    make quick                                        # lint, types, every test that rolls no map, change-selected
    make test-file FILE="tests/settlement/ tests/gate/"   # the files you touched, WHOLE
    make done                                         # once, backgrounded, not watched; reports every failure together

### Probe vs survey: when `-x` pays (GM 2026-08-15)

Every test run is one of two things, and fail-fast is right for exactly one of them:

- **A PROBE** - "did anything break?", and you will fix whatever surfaces one at a time. Fail fast (`make quick`
  stops at the first failure): the first failure arrives in seconds and you were going straight back to the code.
- **A SURVEY** - you need the failure SET to scope a problem: how far did this ripple, is this one bug or five?
  Run everything. The pattern of failures is the diagnostic.

The decision follows from RERUN COST: when a rerun is cheap, fail-fast costs nothing; when a rerun costs minutes, one
complete run beats N fail-fast runs. That is why `make done` stays report-everything (the GM's 2026-07-25 decision -
every phase runs, all failures report together, fix them all, re-run once). A fail-fast run that fails says nothing
about the tests it never reached, so it never substitutes for the whole-file pass before the gate.

## Update the predictably-affected tests in the SAME edit

Touching a `settlement/` method breaks its unit tests deterministically - you know which ones before you run
anything. Changing `channel_footbridges`' placement semantics (e.g. "a plank now needs cultivation on both banks")
means its `tests/settlement/` setups need cultivated ground added. Update them in the same turn as the engine change;
grep for the method name in `test_*.py` before editing.

## Converge on a new rule with ONE pool-wide dry run, not one variant per turn

When adding a placement rule, the pool IS the test bed: the right predicate flags exactly the defective features and
spares every good one across all maps. Write ONE script that loads every pool manifest and, for each candidate
predicate, prints what each would drop or keep per map - then read it once and pick the winner. This is how the
footbridge rule's edge cases (polder toe-planks crossing onto the DIKE, village-edge planks, dry-to-wet crossings)
surfaced in one pass instead of five. And ask every overlap question in both directions, with one shared
implementation: a VERTEX-only test misses what passes BETWEEN the vertices (a stream between a farmhouse's corners).

## The paired gate

<!-- PROCESS: REVIEW_ON_GREEN_GATE.verify_prepares, REVIEW_ON_GREEN_GATE.green_first, REVIEW_ON_GREEN_GATE.gate_as_typed -->
`make verify T=<task(s)>` starts the gate and takes the snapshot of each unit that owes a review, both in the review tree at a commit
of the bundle's own files (feature 451 T164, `docs/process/reviews.md`). The reviews are dispatched once that gate reports green:
`pair-hooks` refuses one before then (`PAIR_OK="<reason>"` in its prompt lets it go while the gate is not green, never on a red
one, and logs it). The gate itself may run alone: `make done` runs as typed and asks no review. `make verify` prepares the reviews
because one dispatched from memory, last, once cost a 17-minute wait at the end of a fix (feature 151).

## The push

<!-- PROCESS: PAID_CI_RUN_CONDITIONS.route_by_delta -->
Under the staged tiers (`make tiers` shows `hand-in-base` `staged`) a delta is filed onto `staging` (`make file-staged`, or a
builder's `make builder-done`), the correctness tier's checks move it to `develop` and the lane's full gate lands `develop` on `main`
([`docs/process/worktrees.md`](../../process/worktrees.md), "The three branches and the switch"). At `hand-in-base` `origin`, engine code in the
delta is the GATED route: `sync-with-main.sh done` runs `make gated-check`, and it lands only with a complete
feature and a green local `make done` of exactly the engine content the merge lands. `make ci-status` prints the route and each
condition. Everything runs on this machine; the remote test path was deleted (feature 449 FR-001a, the GM 2026-11-09).

