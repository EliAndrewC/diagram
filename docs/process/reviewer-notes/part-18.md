# Process reviewer notes, part 18 (the GM's notes of 2026-12-20, RN-221 on)

Process decisions sorted for the factory's extraction - core, per-repository, or pulled in - with per-repository settings and tags (the GM, 2026-12-20):

<!-- item: RN-221 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-20: process decisions sorted for the factory's extraction, per-repository settings, and tags (RN-221)", from "Here's another thing I would like to talk about".

For later, at the extraction of the process tooling into its own project (`docs/gm-rulings.md`, 2026-12-09), not now: no task is owed (his words). What he expects then:
- each process decision is sorted as core to the general factory, specific to a repository (the maps ones are this repository's), or optional, pulled in by a project that wants it (as a shared library would be);
- numbers, counts and toggles now hard-coded in the decisions become settings per repository, or per user, not global;
- process decisions carry a tag or label saying what kind they are (maps-specific, for one); which tags are useful is open, and he expects they will pay for themselves in several ways.
The reviewer's look: whether a new decision or knob made before the extraction can be told core from repository-specific from what it already says, and where the tags would first earn their keep.

A count or toggle is a setting the orchestrator changes on the GM's word, never a task (the GM, 2026-12-21):

<!-- item: RN-222 -->
The GM's words: `specs/499-lane-builder-followups-7/request.md`, "2026-12-21: a count or toggle is a setting the orchestrator changes, never a task (RN-222)", from "Then this is something that I see you say a lot".

He saw a task filed each time a count changed (the doc slots, 499 T80; the builders, the compiler slots before) and calls it a red flag. What he expects:
- every integer count or toggle of how much runs at once (builders, doc slots, compiler tokens, the quick compiler lanes and the like) is a setting in a config file the orchestrator changes directly when he asks, no task filed;
- that this is a general rule for the knobs, toggles and settings of every process decision - itself a process decision, or folded into ones that exist;
- the process reviewer holds it as a general part of every review.
Filed at once, high priority: 499 T83 (the settings file and its one command), taking in 499 T80.
The reviewer's look: each knob a decision names - is it changed by a setting, recorded with who asked and why, or does changing it still take code; and whether `make builders-set` (461 T161), the one count already so, is the shape the rest should take.
