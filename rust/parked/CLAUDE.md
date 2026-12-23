# `rust/parked/` - hamlet stages set aside

`homesteads`, `track` and `appurtenances`, the stages after `waterward`, with `law` and `ways`, which only they use. No crate holds
them: nothing here is compiled, tested, counted or checked. They were set aside because homesteads ran far over its work budget:
13.2 million operations to seat about 40 farmhouses (`specs/444-work-budget-program/spec.md`).

**No work on a stage here starts without the GM's word** (`specs/449-rust-codebase/request.md`, "2026-11-21, stop before the parked hamlet stages (T244)"). To
resume one, move its files back under `rust/phases/src/` and declare it in that crate's `lib.rs`.

## For whoever takes a stage up

The order these ran in, after the seat and a polder's reeds, in the Python engine. **It is the old order, not the one to build**: a homestead
is now laid whole, its yards, sheds and fixtures with its house (`docs/process/HOMESTEAD_PLACED_WHOLE/`), where stages 8, 14 and 19 came
back to it. Those from the pond stock on have never been written in Rust. Why houses come before lanes:
`docs/process/HOMESTEADS_PLACED_BEFORE_LANES/`.

| # | stage | what it puts on the map, and why there |
|---|---|---|
| 6 | homesteads | the farmhouses, with no lane anywhere yet |
| 7 | track | the connector, drawn from the houses that landed; before the wells, so that a well is sunk where people already walk |
| 8 | appurtenances | yards, gardens, byres, wells, sheds |
| 9 | pond stock | a dike-pond hamlet's pig sties, on the banks nearest the houses |
| 10 | burial | the hamlet's burial ground, or none; before the lanes, which go round it |
| 11 | web | the lanes, last of what is built, because they fill the ground left over |
| 12 | lane wells | the shared wells that stand at a lane's edge, then any well not yet seated |
| 13 | pond bank | the trees round a tail pond, or a bare bank |
| 14 | hinterland | marsh, coppice, the farmsteads' small fixtures, bamboo, the shelter belt; then the frame of the map is decided, then scrub |
| 15 | woodland | the commons |
| 16 | windbreak | the copse among the homes |
| 17 | bamboo | the stands, on seats the hinterland found |
| 18 | crossings | planks and decks over every way that crosses water |
| 19 | sties | a paddy hamlet's pig sties, against a wall of the household's own; earlier, they moved the houses |
| 20 | washing | washing places where water passes the houses, clear of every way |
| 21 | frame | the crop, the title, the scale bar |
| 22 | notice | the notice board, the last thing on the map (`research/questions/0190-notice-boards-kosatsuba.drawing.html`) |
| 23 | labels | every caption, against the finished sheet |

**Routing a way through full ground.** Fixed bends fail: 40 ft is a gentle turn on a 300 ft path and a switchback on an 80 ft one. A grid
router pulled taut works, on these terms:

- a diagonal step needs both squares beside it clear, or it cuts a corner;
- the path is pulled taut at the clearance the grid was planned with, one number for both;
- the grid only proposes: each shortcut is asked of the real shapes;
- the router really asks for more than the clearance it is given, half a cell's diagonal more: 4 ft with a 6 ft cell asks 8.26 ft. Before
  you believe there is no way, look at that figure, or use a smaller cell;
- aim at points all along a way, not at its nearest point alone, which may be the one walled off;
- a path is no more than about twice its own straight line.

**What putting houses first taught.**

- A stage that both chooses the seat and draws has to be split before it can move.
- Laid last, a track is stopped by nothing, so it is routed round the standing farmsteads and cut to them.
- A route that starts inside the houses cannot be led out of them: start it at the edge of the houses as they were placed.
- The connector's bearing is chosen with the houses in view - wet ground weighs most, then farmsteads, then crops - because cutting a run
  only shortens it.

**Speeding it up: tried, and given up.** Each stranded a house, ran slower or broke a rule; the figures are in the spec named.

- A* in the router, a coarser grid, the carve's rows in arrays, a 24 px grid for the notice board (`specs/284-fourth-hotspot-pass`).
- The full-pitch grid offered first in the last pass over the seats: another form, not a faster one (`specs/287-placer-guarantees`).
- Each obstacle widened before a region is painted; a region of what is in line of sight (`specs/297-placement-by-construction`).
- The access tree's targets from a ring; the last pass pruned by regions, painted homesteads or a straight corridor
  (`specs/304-homesteads-at-scale`).
- Room foretold by packing boxes; seats beside the tree, grown from the houses, or along planned lanes; a wider corridor search alone; the
  shared sheds at the rim; the canvas grown with the houses' band (`specs/306-seat-by-packing`).
- Straight paths only; an exact seat with no worked-out move (`specs/308-grow-the-cluster`).
- The route kept off the household's own beds; the map's grid for the route; house and yard asked before the layout; a heavier weight on
  the search's aim; seats with a straight run to the tree first; the check before settling at the first place alone
  (`specs/314-seat-before-settle`).

**A rate is not rolled from a place.** A hash of where a thing stands suits its look, such as a wall's color. Along an even row it repeats:
one storehouse in twelve households where three in ten were meant. A rate wants a count.
