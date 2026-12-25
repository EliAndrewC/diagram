# What a test costs, and the levers that do and do not move it

**Load this file when:** you are making the gate or a test cheaper, deciding whether a test may roll a map, reading a
timing off this box, or a target got slower and you are about to say why.

Split out of [`loop.md`](loop.md); the dated measurements behind each rule are in the specs named, and the gate's
live costs are `make audit` and `scripts/measure/gatecost.py <target>`, never a figure typed here.

## A test earns its time

The GM, 2026-08-26 (feature 133 T19): *"our project has gone through a phase in which for a long time, we had problems with the maps
being wrong. And so we really ratcheted up our standards for what it took to make a map pass. But now that we have locked in on a
way to generate maps in a scripted way which is generally correct ... having tests that take a long time to run is the bigger
problem, and that is impairing our ability to move forward."* No check holds these rules; `TARGET_TIME_RATCHETED` holds a make
target's time, not one test's.

- **Ask of a slow test what takes its time, and whether a cheaper form gives nearly all its value**: one seed and not a sweep, two
  cardinals and not four, a 3-fan comb and not a 5-fan one, one axis of a matrix and not the product.
- **The smaller form still proves the property.** What it drops is size and repetition, never the assertion.
<!-- PROCESS: HOOK_SUITES_RUN_BY_CHANGE.affected_alone -->
<!-- PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few -->
- **A guard's shell suite, or a Rust test kept in an `e2e` module, runs the real thing, not a mock** (a Rust unit test starts no
  process: `docs/process/TESTS_DECIDE_ON_VALUES/`) - `make` in a fixture, a git repository in a scratch directory - and a suite runs
  only when the tooling it tests changed (`HOOK_SUITES_RUN_BY_CHANGE`): *"paying the price of that type of test in order to ensure
  correctness is probably worthwhile, but only if we're running it in situations where it is actually called for."* (from the
  rule of 2026-08-26, feature 133 T22, which names no speaker.)
- **The balance may swing back, on evidence.** On passes that depend on the seed slipping through, the GM's judgment was *"not based
  on any real evidence in this case"*, and: *"we might reach a point ... where we find that maps with problems being generated is a
  larger issue than the iteration time"* (2026-08-26, feature 133 T19). The tests then widen again, as a documented setting.

## Reading a timing on this box

**The cores are not the same speed** (measured 2026-08-31). The GM ruled out the obvious answer first, `specs/503-top-level-tidy/rulings-2026-08-31.md`, "The cores are not the same speed (2026-08-31)". Right - the GIL is not involved.
The host (an Intel Core Ultra 7 155H, 22 logical CPUs) has P-cores (cpu0-11), E-cores (cpu12-19) and LP-E cores
(cpu20-21), and the same roll pinned with `taskset` took 15.7 s on a P-core and 32.1 s on an LP-E core - more than
the clock ratio, so IPC differs too. A batch's wall time is set by its SLOWEST worker. So:

1. **A test that "got slower" may simply have landed on a slower core.** Re-run it before believing a regression,
   and prefer a pinned or repeated measurement over a single reading.
2. **Adding workers has diminishing and then NEGATIVE returns here**: the marginal worker goes to a slower core
   while the fast ones gain a hyperthread sibling.
3. **It says nothing about CodeBuild**, whose vCPUs are homogeneous; do not carry a parallel-scaling conclusion from
   this laptop to the build.

**The method, when a timing matters: idle box, `taskset` to pin, and say which core class you pinned to.** An
unpinned single reading on this hardware carries a 2x uncertainty band.

**Suite-level timings cannot be read from single runs**: the run-to-run spread (several sessions gate at once) is
wider than most savings. Measure the FILE (`make test-file`, or the per-file CPU in `make durations N=3000`), where
the numbers are clean, and take a median of at least three runs before claiming anything about the suite. And
before bisecting seeds for a slow run, ask `make durations` - it names the slow test in one run.

## What moves the wall and what does not

- **On N workers, a CPU reduction moves the wall only if it shortens the longest item.** A slow-test list is worth
  far less than its headline suggests.
- **Collection is xdist process orchestration, not imports** (feature 135's directory split already took module
  import to ~12% of startup). Don't split `tests/` again for startup.
- **The worker count is a courtesy to the other sessions, not a tuning knob.** A few more workers measured a
  fraction of a second faster, inside the noise, by taking cores from peers (GM 2026-08-26: *"the laptop runs
  several sessions at once"*). `XDIST_WORKERS` in the Makefile is the one definition.
- **Map rolls do not parallelize on this box** (measured 2026-08-31): a roll is single-threaded, and
  rolls run side by side slow each other by memory bandwidth and page cache, not CPU. `-n 1` beat `-n 8` on the
  heaviest file. Scheduling work, `--dist` tuning and more workers are worthless for a roll-bound phase; only fewer
  or cheaper rolls help.
- **One expensive construction repeated is the usual shape of a slow test file.** Build the subject once and hand
  out a deepcopy (a comb build costs ~270x its deepcopy) - and always a deepcopy when a downstream step mutates
  the subject (`draw_comb_field` rewrites the net it is given), or one test's draw changes what the next builds on,
  as an ordering-dependent failure.
- **A per-process cache shares almost nothing under `--dist worksteal`.** `functools.lru_cache` and a module-level
  dict help only when two tests reading the same subject land on the SAME worker, which they usually do not; both
  attempts CUT CPU AND RAISED WALL. Only a disk-backed cache keyed on the engine (`pipeline/rollcache.py`) shares
  across workers.
- **The roll cache is bypassed where the coverage floors are judged** (`L7R_TESTS_FULL`, `rollcache.FULL_ENV`): a
  served roll executes none of the code. Any "optimization" that restores serving there buys its speed by not
  running the code the floors exist to check.

## The gate rolls only what 100% coverage strictly needs

The GM, 2026-09-08 (feature 216): *"the make done tests are trying to minimize the number of map rolls and are doing only what is
strictly necessary in order to reach one hundred percent code coverage. the correct place for the kind of test in which we make
more map rolls than are strictly necessary is in the AWS tests. or the CI tests if we want to speak of it generically. Currently,
that is not a type of test that we actually run, but that is the correct place for that type of test if we ever decide to create
it."* And the same day (feature 217): *"if it is literally ever possible for us to achieve one hundred percent code coverage in our
make done tests, Without adding a new map roll to the unit tests. then we should always do that"*.

So a test that rolls more belongs in the tier above the gate (`tests/soak/`, which no ordinary run collects), and a
behavior that no coverage line needs a map for is a unit test of the placer that decides it. The one later exception is the GM's
own (feature 444 amendment 5, 2026-10-31 and 2026-11-07): at the port switch's `rust-only`, `make done` runs `make seeds`, the list
of failing seeds and fresh seeds of each field form.

**No check holds this now.** A census of the gate's rolls and its roster (`tests/rolls.py`, `ci/rollverdict.py`, `make roll-audit`)
did, after the count had drifted from 8-9 rolls to 37 in a week (feature 213); they went with the Python engine and pytest (444 T39,
449 T213), and nothing replaces them.

**A roll that exists for what a TEST does, rather than for lines nothing else reaches, is a roll to question**
(feature 214; GM, `specs/214-pack-the-roster/request.md`, "Feature 214 - the GM's request, verbatim (2026-09-08)"). The assertions almost always fit on a roll already made.

### Asking whether two rolls can be one

The GM's question is not subsumption (is X's coverage inside the union of the others) but PACKING, `specs/503-top-level-tidy/rulings-2026-08-31.md`, "Asking whether two test hamlets can be one". Subsumption cannot see a merge, because two hamlets can each carry unique lines and still be
mergeable. The method:

- **Record what each roll's tests REQUIRE**, not what its spec happens to set, split in two: DECLARED knobs
  (archetype, form, households - one value per dimension, so requirements from different dimensions pack for free)
  and EMERGENT conditions ("the reservoir must have to walk" - these pin a seed, and two share a hamlet only if some
  seed satisfies both).
- **Test a candidate merge by rolling it and running every assertion set against every map.** Do not reason about
  it; the probe is twenty lines.
- **An assertion matrix is necessary and not sufficient: read WHY the seed was chosen.** A seed picked to force a
  path (a reservoir that must walk) is load-bearing however green the matrix looks - another seed passes its
  assertion without ever exercising the mechanism, and a rule that never runs looks exactly like a rule that passes.
- **Measure the merge, do not model it.** Three coverage predictions in the 2026-08-31 packing pass were all
  overturned by one FULL run each, in both directions: "unique among the maps" is not "covered only by this map",
  because another TEST may reach the line.
- **A roll that reaches a guard but never the branch beneath it is paying map prices for unit-test work.** Cover the
  branch with a unit test on a module-level function instead.
- **Line coverage is weaker than branch coverage**: a zero is a candidate, never a verdict; read the test before
  touching it. And `set(a) | set(b) - rest` is `a | (b - rest)` - the wrong one reads plausible.

## Levers measured and withdrawn - do not re-try

- **Shrinking a test's `plan.envelope` to shrink its fan**: the canvas clamps a saturated fan, not the envelope; the
  plot count (`plot_across`, `row_step`) is the lever (feature 158; `lessons.md`).
- **`COVERAGE_CORE=sysmon`**: slower here than the C tracer (feature 158; `lessons.md`).
- **Pinning the suite to the P-cores**: slower, because the workers then share hyperthreads (feature 191, `specs/191-refusals-that-tell-the-truth/research.md`).
- **Raising the worker count or tuning `--dist` for the roll phase**: see above (2026-08-31).
