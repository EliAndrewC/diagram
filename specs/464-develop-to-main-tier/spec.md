# Feature 464: the develop-to-main tier - the landing of `develop` onto `main`

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-11-29

**Status**: Done 2026-12-01 - every task ticked on origin/main, report.md written; its follow-ups moved to 465 (the GM 2026-12-01)

**Affects**: tooling

**Approved**: the GM, 2026-11-29, "yes move to a new feature and then mechanically split up those large files, as we did for the previous task just in case a future session comes looking later, so we don't blow up their context windows"

**Input**: `request.md` (the GM's words of 2026-11-29); feature 461's `spec.md` (US7, FR-004, FR-010, FR-012), its `request.md`
(2026-11-28 and 29) and its plan's D22 and D23, read with `make plan-section T=D22 F=461` (no plan of this feature's own); feature
462's `request.md`, 2026-11-29 (early).

## Why

Feature 461 built the builder's tier and the correctness tier (`staging` to `develop`) of its three branches; the third tier,
`develop` to `main`, was not built, and its files had grown large enough to eat a later session's context. The GM: "should we move
to a new feature to avoid our ever-growing files in the current feature which might eat tokens because of how large some of the
files are getting?", then "yes move to a new feature" (2026-11-29, `request.md`). This feature is that tier, and only that tier:
what it needs from 461 is carried below with 461's ids, so its six tasks (moved from 461 T138 to T142 and T172) read their
requirements here. Keeping 461's ids (FR-004, FR-010, FR-012, US7) rather than numbering afresh is the session's choice: the moved
task lines cite them unchanged.

## User story

### US7, its develop-to-main part (from 461 US7, P1)

A batch of what `develop` holds and `main` does not is landed onto `main` by the full set of checks - the project's standards among
them - while builders keep branching from `develop`. An uncovered line is "an issue with our project standards not being fully
met", not a reason another task cannot build on the work (the GM, 2026-11-28, evening; 461 `request.md`); so the standards hold
`main` only. The task review runs here too, batched over the changes this tier lands (the GM, 2026-11-28, late evening: "I agree
that develop to main is the correct place to put this").

**Acceptance** (461 US7's, the develop-to-main clauses): `main` moves only on a green run of the full set of checks over exactly
what lands; a change with only a standards gap (lines no test reaches, a lint, a format) holds `main` and no other task; the time
from `develop` to `main`, and what broke for building on work this tier refused, are counted under the staged setting and under the
`origin/main` setting; the review runs once over each `develop` to `main` batch and each finding is recorded with its class,
whether a dependent had to change and whether the wrong case had occurred.

## Requirements

- **FR-004** (461 FR-004, carried with its id) A red batch: attribute; the placed reds one pass can fix (coverage, lint, format) to
  one fix-up builder on top of the batch, then one more gate (at this tier run beside the fix-up's check, FR-012's "The order of a
  batch's steps"); any other placed red ejects the change it is placed on, by bisection
  over those changes where it is placed on several; bisect a red placed on no change; eject only a conflict, a red the fix-up's
  gate repeats, a placed red of another kind, or the change bisection finds; land the rest; file each ejection's repair as a queue
  entry. A batch takes every hand-in waiting when it forms, at no maximum size, and nothing that arrives while it is open (the GM,
  2026-11-28: "... not [pulling] in more things mid-landing").
- **FR-010** (461 FR-010, carried with its id) Every before-and-after count is stated with the concurrency of the window it was
  taken in - trees held, time-weighted from the pool's log, and the machine's load - and two windows of unlike concurrency are
  never compared bare (461 FR-010 holds the like window's definition and its baseline).
- **FR-012** (461 FR-012, its develop-to-main part, carried with its id) Under the staged setting the lane (461 FR-003) is the
  `develop` to `main` tier:
  - **The batch** is a frozen snapshot of `develop` - every hand-in `develop` holds that `main` does not - landed by the unchanged
    route and push lock; nothing that reaches `develop` while it is open joins it; the tier "pulls nothing more in until it is
    green" (461 FR-012). After the push `main` is taken into `staging`, so the ticks and the batch's own commits flow back (461
    plan D22, its steps 1 to 3 and its hold rule).
  - **The checks** are `land-tier-checks` = `full`: the gate and the push checks whole (461 FR-008, "nothing of the existing checks
    is dropped"), the ticks among them (461 plan D22 step 2). What that tier runs is listed below, with whose words put each there.
  - **A red** is handled by FR-004's rules: the placed coverage, lint and format reds to the one fix-up builder on top of the batch;
    any other placed red's change ejected by a revert, never rewriting a branch, and returned as a repair; bisection of a red placed
    on no change (461 plan D22's reds).
  - **The task review** at `review-tier` = `develop-to-main` (its starting value, 461 FR-012 as amended 2026-11-28, late evening):
    one review over the `Decisions:` lists and the code of the changes the tier lands, beside lint, coverage and the other standards
    checks. A finding is recorded with its class - edge case inside the task, the mechanism redone, an interface others use
    changed, scope only, prose only (the class names the session's rubric, 461 FR-012) - whether a dependent had to change, and
    whether the wrong case had occurred before the fix; never a bare count ("number of code changes is the wrong metric unless we
    are classifying those code changes", the GM, 2026-11-28). A finding is a red of this tier, fixed by FR-004's one fix-up
    builder; `main` moves only on a green batch, the review included.
  - **The order of a batch's steps** (amended 2026-11-29, 464 T66; the session's choice, not the GM's: he asked "can you show me
    some breakdowns of the time of our develop to main promotions? I'm interested in whether there is any similar low-hanging fruit
    there", the GM, 2026-11-29, as T66's line carries him). Measured on batches lane-17 to lane-24 (T66): the tier review took 5 to
    18 minutes and the first gate 1.3 to 17.1 minutes (observed 2026-11-29, method: the lane log's step times for those batches, T66),
    one after the other (`review.rs`, 464 T09: "each attempt ... before anything
    runs"); the second gate likewise ran after the fix-up's check (464 T28). The steps now overlap:
    - **The first gate runs beside the tier review.** That gate pushes nothing (`make land` gates and pushes in one run, the reason
      T09 put the review first). The one fix-up builder is asked only once both have reported, and takes the reds of both - the
      review's findings and the gate's placed coverage, lint and format reds - so an early gate red never asks a second fix-up.
    - **The second gate runs beside the fix-up's check.** Exception (ruled legitimate by `spec-fidelity`, 2026-11-29): where the
      check stops the runner with the batch open (findings on a commit no ejection takes out - the fix-up's own or a review-only
      change; under T64 only those marked `stops: yes`), that gate's result is dropped, read neither green nor red; where the
      check's open findings eject a change, the gate's result is read as FR-004's red the fix-up's gate repeats.
    - **What does not change**: `main` moves only when the review (or the fix-up's check) is green and a gate is green over the same
      tree, the one pushed - SC-008's "exactly what lands". A gate green over a tree the review did not read, or a review green over
      a tree no green gate ran on, moves nothing.
    - **A review or fix-up check owed reaches the session at once**: while one is owed the session is told, and its turn may not end
      by `LANE_WAIT_OK` until it dispatches it, save a stop the GM asked for or the soft cap's set-down (a reason naming either
      is accepted, recorded).
  - **The integrate repairs** of the staged setting - `staging` unable to take `main`, a merge that took `main` where a prefix
    turns red, a revert that cannot be made - each handed to a fresh builder as a queue entry (461 US5; 461 plan D18 and D21
    step 5).
  - **The counts** of 461 US7 under both settings (461 plan D23), each stated as FR-010 says.
  - **The switch** to the staged setting and back, and its documents (461 plan D24).

### What runs at develop-to-main, and whose words put it there

- **Coverage**: the GM, 2026-11-28 (evening, 461 `request.md`): uncovered code is a standards gap, not a correctness one.
- **Lint and format**: 461 US7's acceptance, "a change with only a standards gap (lines no test reaches, a lint, a format) reaches
  `develop`"; the GM had taken "lengthy checks like our landing gates and linting" from the builders (2026-11-28, late evening).
- **File length, and the checks he listed beside it** (in his words, "research pointers ... money mentions, partial citations,
  attributions to be, entry headings, the file length checks, etc."): the GM, 2026-11-29 (early, 462 `request.md`): "that is something that we should be checking when we move from develop
  to main. Same thing with ... the file length checks, etc."
- **Audit entries**: no words of the GM's name them; they run here as part of `full` (461 FR-008), and 464's `request.md` lists
  them in the session's context.
- **Every hook suite**: the GM, 2026-11-29 (early, 461 `request.md`): "I don't think that the full set of 72 hook suites needs to
  gate us going from staging to develop"; that the full `make hooks-test` runs here follows from `full` (461 FR-008), not from his
  words.
- **The guard-message check**: the GM, 2026-11-29 (early, 462 `request.md`): "Landing on main with an unchecked warning is indeed
  bad. I don't know whether or not we need to get it earlier than that"; its place at this tier, not earlier, is the session's
  reading (462 T603).
- **The dependents' tests** (the crates built on a changed crate): the GM, 2026-11-29 (461 `request.md`): "for now doing it at the
  develop to main level seems sensible to me unless you have data indicating otherwise", and "the kind of decision / setting that
  the process reviewer should eventually measure and evaluate". `full` runs `make done`, "every test" (its Makefile
  line), and so runs them; that no knob of their own is built here is the simpler route, the session's choice.
- **The task review**: the GM, 2026-11-28 (late evening): "I agree that develop to main is the correct place to put this".

## Out of scope

The builder's tier and the correctness tier (461's, built); 461's other open tasks; feature 463's layout; any change to what
`full` holds. The plan's decisions stay in 461's plan, cited by id; this feature writes no plan of its own (at `review-tier` =
`develop-to-main` a builder writes no plan section, 461 FR-012 as amended 2026-11-28).

## Success criteria

- **SC-003** (FR-004; 461 SC-003's, at this tier): a batch red only with placed coverage, lint or format reds lands whole after one
  fix-up builder and one more gate run; any other red batch lands its other changes, the failing change returned as a repair for a
  fresh builder; no batch is cut at a size, and nothing that reaches `develop` while it is open joins it.
- **SC-008** (FR-010, FR-012; 461 SC-008's develop-to-main clauses): `main` moves only on the full checks' green over exactly what
  lands, the review included; a standards gap holds only `main`; every review finding is recorded with its class, its dependent
  test and its occurred test; the time from `develop` to `main` and what broke on work this tier refused are counted under the
  staged and the `origin/main` settings, each with its window's concurrency.

## Review history

- 2026-11-29, round 1 (spec-fidelity, MODE 2 against request.md and 461's request.md): FAITHFUL, no changes required. Two notes,
  neither required: FR-012's list under "What runs at develop-to-main" names each item's source, not every check `full` runs (the
  task-rows check, the claims gate and the record check run under `full` too); the moved lines' `Waits on` still name 461 ids, which
  the mapping note in tasks.md explains.
- 2026-11-29, round 2 (T66's amendment of FR-012, 5ab1a69a7b): CHANGES REQUIRED, 2 items (stop trigger: runner stopped, ejection
  red; owed dispatch: turn end, two exceptions), applied; the dropped-gate exception ruled LEGITIMATE.
