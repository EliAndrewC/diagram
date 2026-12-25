# The GM's words behind the reviewer's notes, 2026-12-05, part 2 of 2

His words of that day that no `request.md` holds, each under its item's id; the note of that id points here (503 T25). An entry
with no id was copied whole from the part of `docs/gm-rulings/` it names (503 T43, 516 T82).

## RN-086: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-086, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> Okay, that sounds good. And one thing that we can pass along as part of this set of notes, to the process reviewer notes, is that this is exactly the kind of thing that I would hope a checklist-based approach to creating new hooks would help with. Because what we're describing as having missed is the kind of thing that if there was an actual checkbox that had to be checked that always got created anytime we made a hook, then that means that whether or not we did a good job, we would not just forget to check that kind of thing, you know?
<!-- END SOURCE -->

## RN-087: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-087, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> I agree that the fix would be mostly a brief change in that case, but I do think that this is something that our tooling could probably help and even enforce. Like, if we found that this was enough of a problem to be worth it, and this is the kind of thing I would hope that a process reviewer would be able to measure and compare costs and benefits on, but, like, if we run coverage and then there are let's say 20 uncovered lines, and then we try to begin another coverage run, but we find that there were files with uncovered lines that have not changed since the last run, we could just immediately fail. We don't have to actually do the coverage run. We could just immediately exit and say, "No, the coverage is still bad because you have not even attempted to fix all of the missing coverage. So please try to fix all of the missing coverage, and then we will actually do this." And that seems like the kind of thing that could be executed relatively quickly, such that if the brief fails to direct the fix-up agent to do things correctly, then the tooling can further enforce it. I don't know that we need to make that change now. Like, we could start by just changing the brief and then pass this idea along to the process reviewer. But then if we do change the brief and find that this is an ongoing issue, even in advance of us making the process reviewer, then maybe that means that we will do it.
<!-- END SOURCE -->

## RN-088: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

Item RN-088, `docs/process/reviewer-notes/part-13.md`; copied from `docs/gm-rulings/part-11.md`.

<!-- SOURCE: GM NOTES -->
> Okay. Well, for what it's worth, none of the other containers are active. So, we could probably just begin raising back up now instead of waiting. And I agree that the process reviewer should take a look at these times and thresholds, so we can pass that along. I mean, to be honest, it's probably already in the, like, 60-something notes that we've already left for it, but we might as well pass this along here, because even just having duplicates can be useful data to let it know what we were thinking about when designing it.
<!-- END SOURCE -->

## How a shakedown run is measured (2026-12-05)

Copied from `docs/gm-rulings/part-12.md`.

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "How a shakedown run is measured", which applies it): *"every time in the past that we have attempted to Run through a dozen tasks or so at a time, it has resulted in us finding just really ... basic issues where things were not able to land, or they had to be rescued and fixed by hand, or they got stuck"*

## Validation skips the hook tests when no hook changed (2026-12-05)

Copied from `docs/gm-rulings/part-12.md`.

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "Validation skips the hook tests when no hook changed", which applies it): *"we want to run all hook tests if any hook has changed since the last time we ran the full hook tests in a validation. However, if no hook has changed, then I think it is a waste of time and CPU and everything to be rerunning them. ... our hook tests are essentially, in a lot of ways, just a different project ... I am not concerned about map generation code breaking our hook tests. ... Even though it is run side by side, I think that just the effect on CPU and memory alone is enough for us to want to skip it in that case."*

## One repair builder for promotion's ejected commits (2026-12-05)

Copied from `docs/gm-rulings/part-12.md`.

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "One repair builder for promotion's ejected commits", which applies it): *"I actually would like you to make this change now before we move forward"*

## The two stages are PROMOTION and VALIDATION; 'land' stays generic (2026-12-05)

Copied from `docs/gm-rulings/part-12.md`.

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The two stages are PROMOTION and VALIDATION; "land" stays generic", which applies it): *"we say that things land on any branch. So something can land from a builder onto staging, it can land on develop from staging, and it can land on main from develop, and that's all fine. However, something is promoted from staging to develop, and it is validated from develop to main. I think that promotion and validation more closely match what we are talking about in terms of what those steps are doing, and then that allows us to use words like landing or land more generically."*

## The tooling run before the process reviewer and the Rust port, under stop rules (2026-12-05)

Copied from `docs/gm-rulings/part-12.md`.

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The tooling run before the process reviewer and the Rust port, under stop rules", which applies it): *"we can delete the old clone and old trees as soon as the new layout is confirmed to work and we know they have no unsaved work we want to keep. We don't need to wait a day."*

## The host's io is reported, not deciding; its owed steps given back (2026-12-05)

Copied from `docs/gm-rulings/part-2.md`.

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-10.md`, "The host's io is reported, not deciding; its owed steps given back", which applies it): *"see if there's a way to raise builders back up by making sure your disk threshold is a real and important number and not something misleading or mistaken"*
