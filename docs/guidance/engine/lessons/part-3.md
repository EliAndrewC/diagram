# Method lessons from the diagram work - things not to repeat - part 3 of 3

Part 3 of [lessons.md](../lessons.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Four lessons from the scripted-hamlet experiment that outlived their bugs (2026-08)

- **A probe must measure the thing that will be DRAWN.** The connector track was routed by testing the straight chord
  to its endpoint and then drawn as a wandering polyline bowing ~40 px either side of it - so a track whose chord
  cleared the crop was drawn straight through it. Three checks failed on five maps for that one reason. The same rule
  for label probes is in `docs/guidance/engine/placement.md`; it applies to routing identically.
- **A fallback that ignores the constraints is worse than no fallback.** When no bearing was clear, the connector fell
  back to a fixed ray away from the field, which consulted nothing - so exactly on the maps where routing was hard,
  the track was drawn through everything. Scoring every candidate and keeping the LEAST-BAD one means a hard map
  degrades by one crossing instead of by all of them, and the failure is visible rather than disguised.
- **A filter that rejects EVERYTHING decides nothing, and looks identical to one that works.** The fan disqualifier
  asked whether a supply canal ends outside the ground it waters - and tested both ends, when a canal's upstream end
  is the head sluice and is outside the plots by construction. It answered "illegal" for every candidate, so the
  search fell through to picking on acreage alone while appearing to enforce a rule, and paid for five aspect searches
  per map to do it. "A check that never runs looks exactly like a check that passes", one step along: a check that
  ALWAYS fires is just as blind, and neither shows up as an error. When you add a filter, assert that it accepts
  something.
- **The number that is wrong is rarely the one that fails.** A cluster band sized at 56 px per household instead of
  ~92 does not fail as a shortfall - the caller keeps seeding until the count is met - it fails as a cluster packed so
  solid that no wellhead can be seated anywhere in it, and the gate reports `settlement_has_wells`. When a check fails
  for a reason that makes no sense, suspect a sizing constant upstream of it.
