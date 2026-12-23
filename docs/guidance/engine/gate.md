# The gate: what proves a map is right, now that nothing audits one

**Load this file when:** you are adding a rule about how a settlement is built, deciding where that
rule belongs, or wondering why a rule you expected to catch something did not.

**Written for the Python engine, deleted on 2026-11-07 (feature 444):** the test trees this page names (`tests/gate/`,
`tests/hamletgen/`, `tests/waterfields/`, `tests/full/`, `tests/tooling/test_incremental_gate.py`) and the packages
(`hamletgen/`, `waterfields/`, `overlap/`, `l7r/diagram/ci/`) are in git history. The rules stand for the Rust stages in
[`rust/phases/`](../../../rust/phases/): a placer's unit test sits beside its stage (`src/<stage>/tests.rs`), and the
finished map's checks are `src/driver/check.rs`, which `make cohort` runs on every seed it rolls.

Nothing audits a finished map any more: the post-placement check battery (`check_village`, `gate(M)`,
`pool/regressions/`) retired with feature 166. The GM's reasoning (`specs/163-checks-into-the-placer/gm-request.md`, "2026-08-30, opening the feature"): the placement algorithms should not be buggy, so a check that catches something means the placer is bugged.

A check that fires on a generated map reports a defect in the code that placed the feature, and the place to fix it
is the placer, once. And on whether any category should survive:

> *"I'd be really, really surprised if our win is actually only eleven checks ... can you describe to
> me a single category of automated check which should still exist?"*

No category survived the question. What replaced the battery is not a smaller battery.

## Where a rule goes now

Four destinations, and the choice is usually obvious once the question is asked in the right form:
**who guarantees this, and when?**

| the rule is about | it belongs in | example |
|---|---|---|
| a clearance, spacing or seat a placer decides | a UNIT TEST of that placer, on plain inputs | `rust/phases/src/seat/tests.rs` (the Python `tests/hamletgen/test_unreached_houses.py` before it) |
| a property of a FINISHED map that no single placement owns | a CHECK in `rust/phases/src/driver/check.rs`, which `make cohort` runs on every seed it rolls (the Python seed tests of `tests/gate/`, on a cached roll, before it) | the dry plots off the paddy and the water (`check.rs`; the Python `tests/gate/test_scatter_frame.py` before it, and feature 287 moved the rest into their placers - the overlap matrix into the registry of what stands, M8) |
| a fact about the CODE rather than about a map | a static test | every mark a roll draws named by a registry kind, `every_mark_drawn_is_a_registry_kind_in_the_census` in `rust/phases/src/driver/tests.rs` (the Python `all_ink_is_ruled_on` and the operations registry before it) |
| a feature no scripted generator produces | a RECORDED DROP, with its grounding kept | `pond_fed_from_edge`, and the urban vocabulary |

**A found defect becomes a unit test of the placer first.** A check of the finished map is added only where a later stage can undo the
placer. The GM, 2026-08-28 (feature 141): a check that measures again what a correct placer guaranteed *"wastes time with no benefit"*;
a label checked again after later additions *"is an example of a useful automated check"*.

**A kept check proves it fires** on a rolled map broken in one deliberate place, not on a frozen manifest, as the hamlet's checks do
(`a_planted_break_is_named`, `rust/phases/src/driver/check/tests.rs`). Nothing asks it of a new check.

The 142 rules the battery held were migrated one at a time under feature 166, and
[`specs/166-retire-the-check-battery/migration-record.md`](../../../specs/166-retire-the-check-battery/migration-record.md)
is the ledger: one row per rule, naming its destination and the mutation that proved the replacement
carries it. A drop names what was measured and why nothing on any live map can exercise the rule.

## Feature 287: a finished-map rule is a guarantee of its placer (2026-09-29)

Feature 166 left one kind of rule outside the placers: a SEED test that rolls or reads a finished map and checks it. Such
a rule holds on the seeds the gate rolls and nothing stops the next seed - feature 284's speed levers moved the pool
within every tolerance and five of them broke. The GM, `specs/287-placer-guarantees/request.md`, "Feature 287 - the GM's request, verbatim (2026-09-29)", and the tests no longer
needed afterwards retired. What changed in what the gate tests:

- **No re-roll.** `generate` builds a map once. The re-roll on a stranded farmhouse (a check of the finished map and a
  retry, which is not a guarantee) is gone with its tests; the reach is guaranteed by the access corridors the seating
  reserves and the web's settle draws (`ways/settle/`). `meta.roll_failures`, the roll's report on itself, is deleted
  with its writer: the settle's last resort drops only ordinary lanes and refuses by name (`ways/last_resort.py:WebRefused`)
  a web only the tree could mend or one that leaves a farmhouse or the reserved field unreached (research R9, R12).
- **One predicate per rule, in the engine.** A rule coded in two places is a defect. The placer asks the predicate of each candidate
  before placing it, and the check of the finished map calls the same one ([`MAP_RULE_KEPT_BY_ITS_PLACER`](../../process/MAP_RULE_KEPT_BY_ITS_PLACER/CLAUDE.md), "PLACED RIGHT,
  NEVER REPAIRED"). That check (`check` in `rust/phases/src/driver/check.rs`) is called by the cohort, the seed runs, `make maps`'
  judging of a spec and the tests, and never inside the run that generates a map. Nothing refuses a call there. In the Python
  engine (in git history since 2026-11-07, feature 444) a rule's test body was lifted into an engine predicate that its placer
  and its test both called: every lane
  rule in `hamletgen/ways/law.py` (`LAW`, by name), every paddy-ring rule in
  `waterfields/ring_rules.py` (`ring_violations`), the overlap matrix in `overlap/registry.py` (`element_extents` +
  `pair_forbidden`, which `matrix_violations` also reads). The placer and its test cannot drift because they are one
  function.
- **The registry of what stands (M8).** Every footprint is recorded through one indexed registry that answers "may this
  kind lie on what is already here" by the matrix; every placer the matrix could refuse asks `Settlement.admits` first,
  and on a hamlet a record the matrix forbids raises `OverlapRefused` by name rather than landing on the map.
- **The settle** (the Python engine's, gone with it, and no model: it repaired). The web's last pass (`settle_the_web`) cut
  ordinary lanes or drew reserved corridors until every lane-law predicate passed. By the rule above a lane is laid right or not laid.
- **The retirements.** 84 finished-map tests and their helpers left the gate and quick trees, each with the placer that
  now decides its rule and the unit test that drives that placer on the violating case (research R8 is the ledger, with
  each test's cost). A finished-map test is KEPT for exactly one reason, named beside it in R8: a property no single
  placer owns (a stage contract, the pool's declared content, determinism), or a rule not yet guaranteed whose reason
  is recorded (the board caption at plan D12's terminal, the GM's question).
- **The end-to-end proof is not a gate test.** The acceptance sweep (`specs/287-placer-guarantees/sweep/harness.py`, once run
  by the since-retired `make spec-harness`) rolls the pool and cohort 1-48, plain and under feature 284's two levers as probes, and asks
  every predicate above - and each retired test's body as the baseline ran it - of every finished map. Run it again when
  a change could move many maps at once.

So the second row of the table above now holds only what no placer owns; a new rule about how something is placed goes
to the placer that places it, with a unit test on the input that would have violated it.

**MODE A IS DIFFERENT, AND DELIBERATELY SO** (GM 2026-08-30):

The GM (`specs/166-retire-the-check-battery/gm-request.md`, "2026-08-30, the GM on the documentation sweep and the Mode A carve-out"): the hand-drawn, nonscripted diagrams such as the magistracies still have automated checks, which serve a purpose because no scripted process generates those maps.

A compound plan is placed by a person, so the argument above does not reach it: there is no placer to
fix. Mode A keeps its independent review - the `building-review` and `size-audit` subagents, run
before any plan ships - and its negative fixtures, the frozen bad SVGs in `tests/fixtures/`
(`ubame-privy-in-wall-red.svg` and its siblings), each a plan exhibiting one defect the review must
catch. Do not "tidy" those away on the strength of this document. When a building type gets a
generator, its rules move to that generator's tests the way the settlement rules moved here.

## The lessons that OUTLIVED the mechanism

These were learned inside the battery and are about verification itself, so they still bind - and
they bind harder now, because a placer test that judges nothing is quieter than a check that judges
nothing.

### A rule that never RUNS looks exactly like a rule that passes

The single most expensive shape in this repository's history. Three separate times in one feature
(2026-07-25, the water-flow work) the defect was not a bad map but a rule silently not running, with
everything green throughout. The form is always a rule gated on an optional declaration that almost
nothing declares: `meta(down_deg)` gated the whole drainage-slope block and the two provincial cities
declared none; the legacy `meta(downhill)` gated the flow rule and only 2 of 17 maps declared it.

It survives the migration intact, in two new forms:

- **A seed test whose subject list is empty passes.** So every test in the Python `tests/gate/` (deleted 2026-11-07,
  feature 444) asserted what it FOUND before it asserted the found thing is well formed - the fan exists, the flooded plots matched
  a ring, some vertex fell along a supply stroke's span. Feature 166 hit this twice while writing the
  replacements: `field_ditches_reach_source_and_sink` asserted against Inashiro would have passed on
  an empty list for ever, because only Kuwabata lays laterals.
- **A threshold calibrated against the generator rather than against the world goes blind together
  with it.** `dry_plot_furrows_vary` capped its adjacency radius at 50 px while the plots grew to
  81-87 ft sides, so it compared ZERO pairs on all four maps - and it went blind in the same moment
  and for the same reason as the generator feeding it, whose own radius was also a flat pixel figure.
  The two were calibrated against each other rather than against the plots.

**The ratchet.** When a rule needs a declaration to work, assert that the DECLARATION EXISTS.
`settlement_declares_a_land_fall` was the model and survives as
`test_the_map_declares_the_fall_its_drainage_is_judged_against`.

### An ABSOLUTE path in a test predicate is a guard that disables itself

`tests/hamletgen/test_surface.py`'s census skipped any file with `.clones` among its path parts -
which reads as "do not walk other sessions' clones" and tests the ABSOLUTE path. Every session works
inside `/diagram/.clones/<name>/`, so the condition was true for EVERY file, the census returned the
empty set, and its pin compared nothing. Inside a clone it saw **0 names; with the guard gone, 50** -
and it had been hiding two genuinely unpinned consumers introduced by the feature that added it.

Match on a path RELATIVE to the root being walked, or not on paths at all. The main-tree guards
(`settlement._assert_not_main_tree`, the Makefile's `guard`) are the legitimate exception: inspecting
the absolute path IS their job, and each is tested with synthetic paths rather than the one it happens
to be running under. And **a census must assert it FOUND something** - that is this whole section in
one line.

### The placer and its test must read the SAME source

A test that re-derives what the placer computed is testing its own arithmetic. Where the engine
already answers the question, IMPORT the answer rather than restating it - `floor_overhang`,
`pointed_ring`, `supply_bank_clearance`, `jog_vertices`, `cluster_aspect`, `unreached_houses`,
`surface_water_dist`, `matrix_policy`. Feature 166 found that three of the retired checks had already
reached this conclusion and said so in their own comments (*"imported from the engine and NOT
restated - the same call the carve makes"*), which is the clearest possible statement of what the
battery had become: the placer and the check asking one function the same question, twice.

Where a rule genuinely must be restated in a test, restate it EXACTLY. Feature 166's first draft of
the supply-bank test sampled ring CORNERS and fired on a bund past the centerline; the rule walks each
ring EDGE at a 3 px step and fires at the band plus the abutment. Both differences were the difference
between catching the defect and not.

### MEASURE WHAT THE RULE MEASURES

A gap verdict reads FOOTPRINTS, never centers (`edge_gap`, `within_edge_gap`, `sat_overlap`).
Classification, association-reach and prefilters may use centers, deliberately - say which family your
rule is in, in a comment, at the assertion. And never let an aggregate stand in for the distributed
thing a verdict is about: measure to the nearest member, or to the wall.

Units and sign conventions are measured, not guessed, and the measurement is recorded where it was
needed. Feature 166 got two wrong in one sitting: `theta` on a dry plot is in RADIANS (compared in
degrees, it called all 24 adjacent pairs identical and nearly reported a defect that is not there),
and a notice board's `rot` is PARALLEL to the way it faces, not perpendicular. Both corrections live
in the tests that needed them, because a sign convention guessed is a sign convention that will be
guessed again.

### A ROTATION-BLIND RULE PASSES AT ONE ORIENTATION AND FAILS AT ANOTHER

A whole family of defects here were correct measurements taken in the PAGE's frame instead of the
FEATURE's. A settlement rolls its own fall, so a rule asserted at one `down_deg` proves nothing about
the map that rolls another. Assert across several falls where the rule is about orientation
(`tests/waterfields/test_comb_flow.py`), and make rotation itself an assertion where the property is
supposed to be invariant (`cluster_aspect` under rotation).

### THE RECORD OF WHAT HAS FIRED BEATS THE DATAFLOW VERDICT

A census that reads the manifest and not the code cannot see a placer that fails softly, so "no later stage changes
this check's inputs" is never a ruling. **Before deciding a placer guarantees something, grep the record for it
catching that placer out.** `bridges_span_their_water` was kept on exactly those grounds - `hamletgen/ways/checks.py`
records it catching the scripted placer on oblique crossings.

### A DEFECT LEDGERED SOMEWHERE NOTHING READS IS A DEFECT LOST

`hamletgen.COHORT_BASELINE` pinned one expected cohort failure. Feature 166 rolled that seed and put
it through the battery one last time before deleting the pin: the verdict was EMPTY. The defect had
been fixed at some point and the pin went on excusing a seed that no longer needed it - which is
precisely the "STALE PIN ... Blocking" case `baseline_verdict` exists to catch, unnoticed because the
24-seed cohort runs only under FULL and the idle runs. Check a pin before you delete it, and record
what the check said; a migration that loses a defect on the way past looks exactly like one that fixed
it.

## Waivers are gone, and the doctrine they carried is not

A map could break one rule in writing: `s.meta(waivers={...})` with 60+ characters of real reason, and
two meta-checks (`waivers_are_documented`, `waivers_are_live`) that stopped the hatch rotting - a
waiver had to carry an actual reason and had to name a rule that really failed on that map. Neither
could itself be waived, *"or the hatch would swallow its own guard"*.

There is no gate to be exempt from, so there are no waivers. What survives is the rule they enforced,
which is a project rule rather than a mechanism: **an exception is written down with its reason and
its cost, or it is not an exception.** That is "Record a decision to ACCEPT a limitation" in
`docs/guidance/research/research-doctrine.md`, and the worked example it points at
([`research/questions/0068-how-wide-canals-and-ditches-are-the-ladder-of-channel-widths.drawing.html`](../../../research/questions/0068-how-wide-canals-and-ditches-are-the-ladder-of-channel-widths.drawing.html), "What drawing at true size left open") is
unaffected by any of this.

## What `make done` means now

The same thing it always meant to a session - the merge gate - with a different interior. It runs
lint, the static checks, the reference map, every test and the 100% floors (the Makefile's `done` line). What it
no longer does is put every map through a validator: the finished map's checks are `rust/phases/src/driver/check.rs`'s,
which `make cohort` runs on every seed it rolls, and every other rule about a map is proved by its stage's unit test on
constructed input.

Until 2026-11-07 (feature 444, which deleted the Python engine and these trees) it ran the type check, the `tests/gate/`
tree (real rolls of representative specs, served from the roll cache while nothing they executed had changed) and the
pool sweep in `tests/full/`, which no longer gated the manifests it produced: it proved every shipped generator RAN,
inside its time budget, and emitted a manifest - which was always the half the battery did not cover. Since feature 287
the `tests/gate/` tree held only the finished-map tests no placer unit test could replace (each named with its reason in
`specs/287-placer-guarantees/research.md` R8's "Kept" table), and no roll re-rolls.

**The Rust checks reuse a crate's last green result by default** (feature 449 T93): a crate's tests run again only when
its sources, the crates it builds from, or what its tests declare they read moved (`rust/gate/crates/rustc/src/rustc.rs`),
and `make done FULL=1` runs every crate fresh. The Python gate's form of it, below, is history.

**From feature 207 (GM 2026-09-07) the Python gate was INCREMENTAL by default.** A run that does happen re-runs
only the tests the change can reach - selected from the last full green run's per-test and per-fixture
coverage contexts - and judges the 100% floor and the hamlet floor over that run's coverage merged over
the kept coverage. The argument for why that is exact, every fallback to a full run, and the coverage-core
finding are in `l7r/diagram/ci/incremental.py`'s docstring; the proof on a fixture project is
`tests/tooling/test_incremental_gate.py` (five shapes, each one a way the merged floor must still fail).
`make done INCREMENTAL=0` is a full run, and a full run is what records the next baseline.
