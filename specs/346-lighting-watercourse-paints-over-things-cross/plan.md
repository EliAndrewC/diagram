# Implementation Plan: Feature 346 - lighting a watercourse paints over the things that cross it

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: [`spec.md`](spec.md) (FAITHFUL at round 2, 7ec3e11b9f)

**Input**: Feature specification from `specs/346-lighting-watercourse-paints-over-things-cross/spec.md`; the GM's words in [`request.md`](request.md), "The GM's request".

## Summary

The spec asks for the defect to be re-measured on today's engine first (FR-001), and only then for the crossings to be kept above a lit watercourse on the page in raster mode (FR-002), priced before it is built (FR-003), with the sheet, the vector page and the filled classes unchanged (FR-004 to FR-006).

**The plan's own re-measurement finds that FR-001 cannot be taken yet: today's engine writes no hamlet page.** The page the spec names, `pool/hamlets/inashiro/inashiro.html`, is the deleted Python engine's last page, and today's Rust driver draws no footbridge and no washing place on Inashiro (Phase 0 below, each finding with its date and method). So the plan has two parts:

1. **Phase 0, the re-measurement, gated on a precondition.** FR-001's three runs are step 1, taken once today's engine writes Inashiro's page (feature 444 T42) and a crossing the runs can measure is drawn. Nothing after it starts before its record exists (SC-001).
2. **Phases 1 to 3, the fix as designed now**, for the day the precondition holds: the filed candidate (carry the ORDER, not the geometry). At page-write time the writer records, for each watercourse class, which later leaves overlap its stroke. In raster mode the page shows those few leaves while that class is lit, so they draw above the lit stroke in the sheet's order and their own colors. FR-003's measurement prices it before it ships.

**Waiting is the drafter's choice.** The plan does not build a hamlet page writer here, which is 444 T42's work, and it does not measure the stale page as if it were today's engine's. The session or the GM rules on the routes; they are listed under "What the session rules on" below.

## Phase 0 opening: the re-measurement the spec requires

### What today's tree holds (observed 2026-12-01)

- **Today's engine writes no hamlet page.**
  - The generation cache owes a hamlet only `.driver.svg` and `.driver.json`, and owes a `.html` only to the other kinds (observed 2026-12-01, method: `owed` in `rust/gate/crates/pool/src/cache/draw.rs` read whole).
  - Feature 444's open T42 records the gap: "the Rust driver writes a hamlet's `.driver.svg` and `.driver.json` and no `<map>.png` or `<map>.html` ... so a hamlet has no picture and no interactive page in main or any clone" (observed 2026-12-01, method: `specs/444-work-budget-program/tasks.md` T42 read).
  - Feature 449 left the gap with 444: "S7 ports what `page.py` writes today, the Mode A sheets' pages; the hamlet pages' gap is feature 444's" (`specs/449-rust-codebase/spec.md`).
- **The page the spec names is the deleted Python's last page.**
  - `pool/hamlets/inashiro/inashiro.html` and `inashiro.png` were last written 2026-11-07. They are gitignored (`.gitignore` line 91, `pool/*/*/*.html`), and the pool index stopped linking them because they are stale (`rust/gate/crates/pool/src/index.rs`, `owns`). Observed 2026-12-01, method: `ls -la` of the folder, `git check-ignore -v`, `owns` read.
  - So the 2026-12-01 figures in the spec's Summary were measured on this file and not on today's engine. That is the round-1 reviewer's measurement, as the spec labels it.
- **Today's driver draws no footbridge and no washing place on Inashiro.**
  - Its record's `ink_classes` are `weir` 1, `stream` 2, `irrigation ditch` 41, `drainage ditch` 2 (and the field's and the pond's classes). Its stages are `water_frame`, `field`, `sink`, `seat` and `hem` (observed 2026-12-01, method: `jq '.ink_classes, .stages'` on `pool/hamlets/inashiro/inashiro.driver.json`, written 2026-11-28).
  - No Rust code draws either class: a grep of `footbridge|washing place` over `rust/phases/src` and `rust/parked/src` finds nothing (observed 2026-12-01). Both are unported, in no live stage and in no parked one.
  - The driver's SVG carries no class tags (0 `data-k` or `data-kind`, observed 2026-12-01, method: grep of `inashiro.driver.svg`), so nothing yet hands a page writer its (string, class) pairs for a hamlet.
  - On today's engine the one crossing Inashiro draws is its weir over the stream.
- **The mechanism is in today's page assets, unchanged.** This is evidence about the mechanism, not FR-001's record.
  - `l7r/diagram/interactive/assets/page.css` hides every leaf outside the lit group in raster mode with one rule (`svg#map[data-mode="raster"] :is(path, ...):not(g.f.on *)...{ display: none; }`). The lit group is drawn as vector above the picture, so a lit stroke lands over every leaf the picture drew after it.
  - `page.css` and `page.js` are unchanged since 2026-10-07. Their last commit, 5be123073c, is a pure rename (observed 2026-12-01, method: `git log` of both files).
  - The stale page carries that same rule (observed 2026-12-01, method: a fixed-string grep of `inashiro.html`, 1 match).
  - So the defect's cause stands in the code that will write tomorrow's hamlet page. Today's drawing, and today's crossings, are what is unmeasured.
- **No page today's engine writes has a stroked watercourse.** The six Mode A sheet pages carry no `ditch`, `stream`, `channel`, `canal` or `brook` class. Hayakawa's `river` is a filled `rect`, which is a filled class and in FR-004's scope, not this one (observed 2026-12-01, method: the `data-k` values of every non-hamlet pool page grepped, and `hayakawa-magistracy.svg` lines 66-75 read).

### The precondition, and step 1

**Precondition P1:** today's engine writes Inashiro's page. That is feature 444 T42: the driver's strings tagged by class and handed to `rust/mode_a/src/page/`'s `render_page`, with `.html` and `.png` added to a hamlet's owed artifacts.

**Precondition P2:** the class lists FR-001 names are drawn.
- Today's engine draws the weir, the stream, the irrigation ditch and the drainage ditch.
- The footbridge and the washing place are unported. They come back only when some feature ports or rebuilds what draws them; this plan does not.
- Until then, FR-001's runs measure what today's engine draws. FR-001's own wording covers that: "every class the report shows repainted", and "naming each crossing class that has no pixels on screen in the view".

**Step 1, once P1 holds (FR-001, SC-001).** Run the three invocations FR-001 names on the page today's engine wrote, and record them in `research.md` R1 with the date, the commit and the page's mtime:

```
make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS="irrigation ditch"
make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS="stream"
make page-lit MAP=pool/hamlets/inashiro/inashiro.html CLASS="drainage ditch"
```

- The record holds every repainted class's changed-pixel share, and each crossing class with no pixels on screen in the view.
- **The exception:** if every share of a class with pixels on screen is at or under SC-002's `2%`, the feature records that and closes, building nothing (FR-001's exception, for `spec-fidelity` to rule on).
- **If P2 does not hold when P1 does**, the runs are still taken and recorded. Two outcomes follow:
  - If some crossing class with pixels on screen in the view (the weir, say) shows a share above the bound, FR-002 is built against it.
  - Otherwise nothing is settled: the footbridge and the washing place are not drawn, and an undrawn class or a class with no pixels on screen settles nothing (FR-001). The feature neither closes under the exception nor builds. The record goes back to the session with the finding.
- The plan does not wait on P2 beyond P1 (a choice). FR-002's rule is general, and the spec's requirements name what is drawn, not which stage draws it.

**Nothing in Phases 1 to 3 starts before step 1's record is committed.**

### What the session rules on (NOT SETTLED)

The spec's measuring page does not exist on today's engine. Three routes are open, and the plan takes the first because it is the literal reading of the request ("re-measured on today's engine before anything is built against them"):

- (a) Wait on 444 T42 (P1), then run step 1.
- (b) Amend the spec to measure on another page.
- (c) Accept the 2026-11-07 page as FR-001's record.

Route (b) has no candidate today: no page today's engine writes has a stroked watercourse. Choosing (b) or (c) is a spec amendment, the session's or the GM's.

Also open: the spec's Decisions Recorded table does not list the `over_lit` watercourse list (Phase 1), and the plan cannot add it.

## Technical Context

**Language/Version**: Rust (the workspace's pinned toolchain, `rust/Cargo.toml`); the page's own script and stylesheet, `l7r/diagram/interactive/assets/page.js` and `page.css`, inlined at write time. No Python (feature 449 deleted it).

**Primary Dependencies**:
- The `l7r_mode_a` crate's page writer: `rust/mode_a/src/page/` (`render.rs`'s `render_page`, `merge.rs`'s `Extent`, `extent`, `hits` and `BoxGrid`, `hits.rs`'s `wrap`) and `rust/mode_a/src/raster.rs`.
- The `geo` crate, already pinned in the workspace, for the exact stroke-to-box test.
- The measurement tools: `make page-lit` (`rust/mode_a/src/diagnostics/page_lit.rs`, its browser half `rust/browser/src/lit.rs`, `l7r-browser lit`) and `make picture-diff` (`diagnostics/picture_diff.rs`).

**Storage**: N/A. The page is one written file beside the map (`<map>.html`, gitignored).

**Testing**:
- `make rust-test CRATE=rust/mode_a` for the writer's overlap record, red first.
- `make page-check` (the `page` and `browser` stamps) for the asset edit.
- `make page-lit` and `make picture-diff` as the reviewer's measurements, never as gated tests.
- The hover cost in Chrome by hand (feature 201's R2 method). Page speed is never a gated test (the GM's 2026-09-07 ruling recorded in spec 201).

**Target Platform**: the page in Chromium (the pin `scripts/container/chromium.pin` for the tools; Chrome for the hand timing, as feature 201 did).

**Project Type**: the map engine's HTML target (one crate's library, two page assets).

**Performance Goals**:
- SC-003: the hover cost of lighting each watercourse grows by at most `20 ms`, and a wheel turn with nothing lit by at most `5 ms`. Both are the spec's knobs, GUESS.
- The write-time overlap is one index built once a page (constitution X clause 15).

**Constraints**:
- FR-005: the SVG and the PNG unchanged.
- FR-006: vector mode unchanged.
- FR-004: the 0.45 wash unchanged.
- The overlap test is never a walk of every leaf per candidate.

**Scale/Scope**: one page writer, shared by every Mode A sheet's page and, once 444 T42 lands, every hamlet's. On the stale page, Inashiro's `irrigation ditch` is 83 class groups, the `footbridge` 7, the `washing place` 2 and the `weir` 1 (observed 2026-12-01, method: `data-k` counts in the stale `inashiro.html`). Those are the Python's figures, to be re-taken on today's page at step 1.

**Single-artifact target** (constitution VI):
- The reference artifact is Inashiro's page, `pool/hamlets/inashiro/inashiro.html` as today's engine writes it once P1 holds, drawn by `make map MAP=pool/hamlets/inashiro`. Its rebuild time is measured at step 1, since no hamlet page is written today to time.
- The pool half is every other page the writer writes: the six Mode A sheets' pages (`make map MAP=--all`), and every hamlet's page once 444 T42 writes them.
- The feature adds one knob, the watercourse list (below). Its one value is the reference.

**Every step is two steps.** Each phase below separates the reference page from the pool's pages.

## Performance bookends (constitution VI)

| | counted work | notes |
|---|---|---|
| before | `make work-budget` (the hamlet driver's stages); `make budget-sheets` for the sheet stage that counts the page writer, if one does | taken on unmodified code before the first edit, after step 1 |
| after | the same commands | taken before the push |

- The page writer is not a budgeted hamlet stage: the stages counted are the driver's. The sheet stages are `compound`, `pipeline` and `placer` (observed 2026-12-01, method: `jq '.sheet_stages | keys' dev/work-budget.json`).
- The first build task reads whether `pipeline`'s counters cover `render_page`. If they do, that stage is the bookend. If they do not, the bookend is a count the writer reports: the over-leaves a lit class carries and the index's candidate tests per page, recorded before and after, never gated.
- A timing is recorded as evidence, never as a gate (feature 427 T03).

## Constitution Check

*Before Phase 0, and re-checked after the Phase 1 design below.*

- **I, II**: N/A - no UI governed by them in this repository (constitution 2.0.0). The page's look is the map's, reviewed under VI.
- **III**: N/A - no pool content of a recurring kind is added.
- **IV, V**: N/A - no SOURCE block is added, moved or edited.
- **VI**: PASS.
  - Each task lists its checks: `make rust-test CRATE=rust/mode_a` and `make done` for the crate, `make page-check` for the assets, and the review checks a map's delta owes (`make verify`).
  - Each step has its two halves: Inashiro's page, then the pool's pages.
  - SC-006's `settlement-review` pass of Inashiro's page is the closing review.
- **VII, VIII, IX**: N/A - no in-world content.
- **X**: PASS.
  - The overlap record is new non-trivial behavior, red first. Its test is a synthetic sheet: a stroked stream, a footbridge drawn after it across it, one drawn before it, and a later leaf near it but clear of the stroke. The record must name the first footbridge alone.
  - Coverage 100% over `rust/mode_a` (`make static`'s `rust cover`).
  - The overlap is answered by one index built once a page (clause 15): each watercourse leaf's stroke filed by segment in a `BoxGrid` (`merge.rs`, feature 278), each segment's box padded by half its stroke width. A later leaf is tested by its own subpaths, each subpath's box asking `near` for candidates, then an exact test with `geo`: does that subpath come within half the stroke's width (plus its own half stroke width) of a candidate segment?
  - A box test alone is refused on either side. A long diagonal ditch's box covers most of the map, and so does a scatter written as one many-subpath `<path>`. Either would hand back feature 201's whole-class restacking, and a leaf shown whole would repaint what the picture drew after it away from the water.
  - The watercourse list is configuration, not code: a key in `assets/page-text.json`, as `plain_cursor` is.
  - No function past 100 lines. The record goes in a new module, `rust/mode_a/src/page/over.rs`, so that `merge.rs` (561 lines) and `render.rs` (392 lines) are not grown toward 1,000.
- **XII**: N/A for the bookends - the feature changes what the page SHOWS when lit, not what a generator asserts about the world.
  - The decisions are classified in the spec's table: crossings above the lit water, accurate to the sheet; the wash unchanged.
  - The watercourse list is a CONVENTION of the page, labeled at its key.
  - No research question is owed (the spec's Decisions Recorded, the research rules).
- **XIII**: PASS.
  - The baseline is taken after step 1 on unmodified code in a detached worktree (`git worktree add --detach`): `make rust-test CRATE=rust/mode_a`, `make page-check`, `make picture-diff` of each pool sheet's PNG and SVG, and `make page-lit` on Hayakawa's page lighting `river`, `road` and `river landing`. That page has raster mode (its payload's `"r": 2.0`, observed 2026-12-01, method: grep of `hayakawa-magistracy.html`), so it is a control for the unchanged wash and vector page (SC-005) on a page the engine writes today.
  - `rust/mode_a/src/page/held/cases.rs` pins `render_page`'s and `hit_layer`'s answers, and some cases tag strings `stream` (lines 512-544, observed 2026-12-01, method: grep). A pin the record moves is changed to say what moved and why, never held to the old bytes (constitution XIII, v2.35.0).
  - Zero new failures at merge. A differing page that keeps every check and claim is not a regression.
- **XIV**: PASS - the defect is this feature's. Anything found on the way is fixed or filed with its visible effect.
- **XVI**: PASS - the plan builds FR-002's general rule and nothing past it. Waiting on P1 is named above as the drafter's choice, not the GM's.
- **XIX**: N/A - nothing is placed on a map. The page shows leaves the sheet already draws.

No gate is DEFERRED; Complexity Tracking is empty.

## Phase 1: design (for the day P1 holds)

### The record at page-write time (FR-002)

- **Where:** `rust/mode_a/src/page/over.rs`, called from `render_page` on the classed strings BEFORE they are wrapped. `wrap` runs `merge_primitives` per string (`page/hits.rs`, line 202), so the record must run before the merge. Its input is the page's own serialization, never the SVG or the PNG (FR-005).
- **Over-leaves stay out of merged paths.** The merge gathers only same-styled `line`, `circle` and `ellipse` elements, and its style key is every attribute but the coordinates (`merge.rs`, `style_key`). A primitive that carries `data-over` therefore never shares a bucket with one that does not, so a merged path is never shown whole for one member's sake.
- **A many-subpath leaf is split on the page.** Where only some of a `<path>`'s subpaths meet the stroke, the page writes them as two adjacent elements, the subpaths that meet it (carrying `data-over`) and the rest, in their order. The merge's own rule (feature 153) holds: a translucent or outlined path whose subpaths overlap each other is not split, and is shown whole.
- **Which classes:** the watercourse classes, read from a new `page-text.json` key, `over_lit`: `stream`, `irrigation ditch`, `drainage ditch`, and the stroked water classes the glossary names (`delivery ditch`, `field channel`).
  - This is a choice: FR-002 names "any other stroked water class the page lights", and a list is the simpler rule. A class on the list but not on the page costs nothing.
  - It is a new rendering decision (a CONVENTION of the page, labeled at its key). The spec's Decisions Recorded table does not list it yet, and this plan does not edit the spec.
- **Which leaves:** for each listed class present on the page, every leaf of another class that comes AFTER the overlapped watercourse leaf in document order and whose extent meets its stroke, by the index above.
  - A leaf earlier in the order is under the water on the sheet and stays hidden.
  - The class's own leaves and the invisible hit copies (`class="hit"`) are excluded.
  - The placard (`g.f-place`) and the scale bar (`g.scale`) are already never hidden.
- **What is written:** each such leaf carries `data-over="<key>|<key>"`, the keys of the watercourses it lies over, as `data-in` is written for parts (feature 264).
  - The raster picture is drawn from the same wrapped strings (`picture_doc`). An attribute paints no pixel, so the picture is unchanged. This is checked by SC-004's `picture-diff`, which compares the PNG and SVG, and by the picture's own pixels before and after.

### The page (FR-002, FR-006, FR-004)

- **`page.js`:** index the `[data-over]` leaves once at load, filed by key, as the class groups are indexed (`groups`). In `highlight`, the lit key's over-leaves gain the class `up`, and the previous key's lose it.
- **`page.css`:** the raster hide rule gains `:not(.up)`.
- **Why that is enough:** an `up` leaf is shown in raster mode, outside the lit group, in its own unlit colors. Its place in the document is after the lit stroke's, so it draws above it in the sheet's order.
- **Vector mode** does not use the hide rule, so `up` changes nothing there (FR-006).
- **The wash rule and the beads' rule are untouched** (FR-004).
- **The comment above the new selector** names this feature, the reason, and that the order comes from the writer's record.

### Pricing (FR-003, SC-003) - before FR-002 is built

1. On the reference page as today's engine writes it, time the hover cost of lighting each watercourse, and a wheel turn with nothing lit, by hand in Chrome (feature 201's R2 method: milliseconds per hover action). Record them in `research.md` R2.
2. Prototype the candidate by hand-editing a scratch copy of that page: the `data-over` attributes from a first run of the record, and the two asset lines. Time the same actions and record them side by side, with each class's over-leaf count. Run the FR-001 `make page-lit` invocations on the scratch copy as well, so the prototype's shares and its repainted classes are known before anything is built.
3. If the growth is within SC-003's knobs, build it. If not, the plan is amended with the measured figures before anything ships. The spec leaves the mechanism to the plan, held to SC-003.

The SC-003 knobs are then replaced by the measured figures, as the spec says.

### Verification (each step two steps)

1. **Reference page.** After the change:
   - `make page-lit` for each FR-001 class: every class step 1 showed repainted where it crosses is at or under `2%` (SC-002), and a lit `OUT=` screenshot is saved for the record.
   - The same reports name no class repainted above `2%` that step 1's report did not. SC-002's set is step 1's classes, so it cannot see a class the fix newly repaints by showing a leaf; this check does (a choice: the bound reused, the spec names none for it).
   - `make page-lit ... VECTOR=1` for each watercourse, and `make page-lit` lighting the paddy: the shares equal the baseline within the knob (SC-005).
   - `make picture-diff` of Inashiro's PNG and SVG before and after: no differing share attributable to this feature (SC-004).
   - The hover times again (SC-003).
2. **Pool pages.**
   - Every Mode A sheet's page rewritten (`make map MAP=--all`): each sheet's `picture-diff` clean, and Hayakawa's `page-lit` controls equal to the baseline.
   - Every hamlet page today's engine writes, checked by the gate rather than re-measured one by one (the spec's Assumptions).
   - `make page-check`, `make done`, and SC-006's `settlement-review` pass of Inashiro's page.

## Project Structure

### Documentation (this feature)

```text
specs/346-lighting-watercourse-paints-over-things-cross/
├── request.md     # the GM's words (never edited)
├── spec.md        # FAITHFUL, round 2
├── plan.md        # this file
├── research.md    # R1 FR-001's record (step 1), R2 the FR-003 pricing - written by those tasks, not now
└── tasks.md       # /speckit-tasks, after this plan's review is FAITHFUL
```

`data-model.md`, `contracts/` and `quickstart.md` are not written (a choice). The one data shape is the `data-over` attribute and the `over_lit` key, both specified above. The page has no outside interface. The quickstart is the Verification list.

The root `CLAUDE.md`'s SPECKIT marker is not updated: it lies outside `specs/346-*`, and another spec-cycle works this clone.

### Source Code (repository root)

```text
rust/mode_a/src/page/
├── over.rs                # NEW: the overlap record (index by segment, exact test per subpath, data-over written, a path split)
├── over/tests.rs          # NEW: red first, the synthetic stream and its crossings
├── render.rs              # render_page calls over.rs before wrap (and so before the merge)
└── held/cases.rs          # a pin the record moves, changed to say so
l7r/diagram/interactive/
├── assets/page.js         # the [data-over] index; `up` set and cleared in highlight
├── assets/page.css        # :not(.up) on the raster hide rule, with its comment
├── assets/page-text.json  # over_lit, the watercourse list (a CONVENTION, labeled)
└── CLAUDE.md              # the raster row: one clause on the over-leaves
dev/interactive-page.md    # the two-modes section: the over-leaves, one bullet
```

**Structure Decision**: the record goes in the one page writer every page shares (`rust/mode_a/src/page/`), so a hamlet's page takes it the day 444 T42 writes one, and the sheets' pages take it at once (with no watercourse on them today, the record is empty there).

## Complexity Tracking

Empty - no Constitution Check gate is violated.

## Review history
