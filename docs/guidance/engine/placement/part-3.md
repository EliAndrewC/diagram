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

## A REPAIR PASS MUST RUN AFTER THE THINGS IT REPAIRS

Three ordering bugs in one feature, all the same shape, all silent. Writing the shape down because
fixing it three times separately is what a session does when it has not noticed the pattern.

1. **The lane web ran before the houses.** It reserved ground from a cluster that had not been packed
   yet, so it competed with the very houses it existed to serve - the four pool clusters' long axes
   grew 15-97%. No check measures sprawl, so nothing said a word.
2. **The web ran before the appurtenances.** Its corridor reserved courtyard ground ahead of the byre
   placer and exiled byres up to 210 ft, erasing a previous feature's borrow-coverage fix.
3. **The orphan-join ran before the bridges and the footpaths.** On cohort seed 39 it saw FOUR of the
   twelve lanes the map finishes with, found nothing to join, and the eight lanes added after it
   formed a second network of their own. Every house on that map is within 86 ft of a lane and twelve
   of them still counted as unreached, because the lane serving them was not on the connector's
   network.

**The rule.** Sort every stage into one of three kinds and place it accordingly:

- **RESERVES ground** (a no-build corridor the houses pack around) - runs BEFORE placement.
- **FILLS ground left over** (the lane web, ground cover) - runs AFTER placement, reading the drawn
  features as obstacles.
- **REPAIRS what the others produced** (joining orphans, closing breaks, trimming stubs) - runs LAST,
  after every pass that can create the thing it repairs. If a repair pass can be invalidated by a
  later stage, it either moves after that stage or runs twice.

**Why it stays silent.** Each of these produces a map that draws fine and gates green on everything
except the one rule that happens to measure the consequence - and two of the three had no rule at all
until this feature added one. The failure signature is a check firing on a map whose ink looks
correct: that is usually an ordering problem, not a geometry one.
