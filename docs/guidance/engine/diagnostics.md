# Looking at a drawn map

**Load this file when:** you are about to look at regions of a drawn map.

What is here joins `docs/process/TOOL_CALLS_BATCHED/` once that decision is converted, and stays here until then.

<!-- PROCESS: TOOL_CALLS_BATCHED.regions_together -->
## Batch the rendered-map inspection

Reading a map means: render -> crop the region(s) of interest -> Read the PNG. The turn-latency
killer is doing this serially, one crop per turn (`crop -> Read -> crop -> Read ...`). ~78% of
wall time is model-turn latency (root CLAUDE.md, 2026-07-20 profile), so each extra round-trip is
pure cost. Instead: in ONE Bash call, crop EVERY region you want to look at (all four viewports of
a defect, before/after of several maps, the toe + the top + a control), then Read them together in
the next turn. A footbridge review that touched 3 maps should be ~2 turns of imagery, not ~10.
There is no crop tool (`tools/crop_map.py` retired with feature 193, unused); a crop is the viewBox's world-to-page
arithmetic.
