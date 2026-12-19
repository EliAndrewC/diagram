# Placement: draw order, footprints, and the keep-clear contract - part 3 of 3

Part 3 of [placement.md](../placement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## ROUTING A WAY THROUGH GROUND THAT IS ALREADY FULL

Feature 123's lane web needed paths from outlying steadings to the network, and got there by three
successive answers, only the last of which works. Recorded because the first two look reasonable.

**A straight run, then a straight run plus fixed dog-legs.** Fails in both directions and for the
same reason - a fixed offset is not a length that means anything. 40/80/130 ft is a gentle correction
on a 300 ft path and a switchback on an 80 ft one, and a review caught the switchback: 271 ft of path
to join two points 77 ft apart, folded back through a windbreak. Scale the bend to the CHORD if you
try this, and bound directness (a path may not exceed ~2x its own straight line; every honest way on
these maps measures 1.00-1.34).

**A lattice router, string-pulled.** This is the one that works, and two details are load-bearing:

- **A diagonal may not cut a blocked corner.** Two cell centers can both be clear while the step
  between them clips the corner of a steading standing between them. Require both orthogonal
  neighbors on a diagonal move, or the planner "finds" routes that are not walkable and they fail
  their own acceptance test a moment later - which reads as a mysterious rejection, not as a
  planning bug.
- **String-pull at the clearance the lattice PLANNED with.** Validating shortcuts more strictly than
  the route was planned refuses every shortcut and leaves the raw lattice chain, whose diagonals then
  clip the corners the cell centers had cleared. One number, used by both.

**The lattice is an INDEX, not a decision** - the standing rule in this file's performance section
applies verbatim. Every shortcut is re-tested against the real geometry before it is taken, so the
drawn path is exactly as legal as one drawn by hand; the grid only proposes.

**And prefilter.** The clearance predicate gets called once per lattice cell per candidate per
target, and unprefiltered it scans every polygon in the settlement's fabric each time. That took a
hamlet from 15 s to 45 s and killed a cohort worker outright. A bounding-box test against the
polyline's own bounds prunes it; it never decides.

## PLACED RIGHT, NEVER REPAIRED

**Every rule a map keeps is ONE predicate. The placer that could break it asks it of each candidate before the
candidate is placed, and places only what it admits.** Nothing is placed and then moved, cut, thinned or dropped to
make it lawful. A check of the finished map calls the same predicate, runs in the cohort and the tests only - never
inside the generator's run - and its firing is an engine defect. Where no candidate is admitted, the answer is more room
(the GM, 2026-10-12, "room before packing"), never a relaxed rule, a dropped feature or a refused map. A rule coded in two
places is a defect of this principle.

The GM, 2026-10-24: *"a general rule that 'place then check' is not something we want **anywhere** in the codebase"*; and on
2026-10-25, approving the text above: *"I also approve the new principle for the constitution."* (`specs/417-all-seeds-pass/research.md`,
R4; its R2 lists what the Python engine then held against it.)

No check holds it: a guard that told a repair from a placement by reading code would fire on correct work. Where the finished
map's check stands and who calls it: [`gate.md`](../gate.md), "One predicate per rule, in the engine". What to do when things
will not fit: the research doctrine's [part 4](../../research/research-doctrine/part-4.md), "Room before packing".

## RESERVE BEFORE THE HOUSES, FILL AFTER THEM: the order a stage runs in

Two ordering bugs of one feature of the Python engine (deleted 2026-11-07), the same shape, both silent:

1. **The lane web ran before the houses.** It reserved ground from a cluster that had not been packed
   yet, so it competed with the very houses it existed to serve - the four pool clusters' long axes
   grew 15-97%. No check measures sprawl, so nothing said a word.
2. **The web ran before the appurtenances.** Its corridor reserved courtyard ground ahead of the byre
   placer and exiled byres up to 210 ft, erasing a previous feature's borrow-coverage fix.

**The rule.** A stage that places is one of two kinds, and its kind says when it runs:

- **RESERVES ground** (a no-build corridor the houses pack around) - runs BEFORE placement.
- **FILLS ground left over** (the lane web, ground cover) - runs AFTER placement, reading the drawn
  features as obstacles.

**There is no third kind that REPAIRS what the others produced.** That engine had one (joining orphans, closing breaks,
trimming stubs), and its own ordering failed the same way: on cohort seed 39 the orphan-join ran before the bridges and the
footpaths, saw four of the map's twelve lanes, found nothing to join, and left twelve houses on a network of their own. A repair
must run after everything that can break what it mends, and whatever comes after it is unmended. A lane that could end
as an orphan is refused, or routed to the network, by the placer that lays it.

**Why a wrong order stays silent.** The map draws fine and passes every check except the one rule that happens to measure the
consequence, where there is one. The sign is a check firing on a map whose ink looks correct: that is usually an ordering
problem, not a geometry one.
