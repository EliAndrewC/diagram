# The GM's standing rulings that no spec records, part 12 of 12

The head, with what this file is for and which part holds each entry: [../gm-rulings.md](../gm-rulings.md).

## RN-095: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-095 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> I think that we're probably going to need some convention in our code that is similar to something that we already have with the implementation of our map, which is that our maps and the map generation code already has this notion that implementation details must be tied to research, and that is annotated in the code in ways that is checked and checkable. [...] the tooling all has documentation around how we made the decision and why and when and what measurements we took and such [...] and then the implementation cites those sections in a way that uses some kind of ident or ID or whatever, which allows the tooling itself to do static checks of the code to make sure that things are doing that or that things are up to date, or we could even have this be one of the ways in which we see whether or not something has gone an amount of time that needs it to be measured again [...] in some cases it might be time, and in other cases it might be number of tasks landed or whatever [...] I think that this might be one of the first things that we need to add to the project guidelines, maybe, so that as we implement the process reviewer itself, we are also implementing the means by which the process reviewer will do its job from the very beginning. [...] as we do things like write checklists, then we want each checklist that we write to itself be tagged in a certain way. Like, the checklist has an ident, and the checklist also Uses that ident to refer to the documentation for the process which that checklist encapsulates, and then other things which were implemented using that checklist reference that ident as the thing that implemented them, as well as having other idents that are relevant to their particular process or procedure or implementation, just as many of our map implementation features refer to multiple bits of research and so forth.
>
> I do like your idea for reusing the existing machinery. [...] the thing being cited is not the specific result of the decision, but rather what the decision even is. [...] it would not be good for us to have a process item like `The max number of builders is 5.` Because that is a specific outcome. Which will likely change over time based on measurements, and thus would not be stably citable. However, what is certainly stably citable is something like `Max builder count is set based on measured capacity and throughput.` [...] we would probably create some kind of ident for this process decision, like `MEASURED_MAX_BUILDERS` [...] even when the actual outcome of that decision changes, like if the numbers change or the ways that we measure it change or whatever, then that ident is stable [...] we may even have a specific directory that is named for that ident, whose files are themselves standard and have predictable file names based on the kinds of things that always exist for a process decision, which includes things like measurements and history and motivation and so on and so forth.
<!-- END SOURCE -->

## RN-096: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-096 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> one of the things that the process reviewer will itself need to figure out is when a decision itself is found to be so involved and involve so many settings or options or aspects of the system that it itself needs to be split up, and then what that involves. So, I guess we can add that to the list of requirements, even if the answer for starters is that we just don't have a process for that yet [...] deciding when something falls under an existing process decision, when it needs its own, and when an existing process decision must be split up is, I guess, a set of considerations around this whole thing.
>
> One of the things that I want to make sure of is that there is some review process that we end up doing, even if it is not formal per se, in which we go through all of our process reviewer notes over time, and then make sure that literally everything that is captured in them has been translated into one of these process decisions or something equivalent [...] And then we could even have some informal adversarial sub-agent review process that goes back later and then looks at the original process reviewer notes, and then for each annotation, checks and sees whether or not it seems like we actually have captured and fully spoken to the concerns that were raised. [...] one of my big concerns is that having spent literal weeks of time capturing many dozens of messages with detailed findings [...] much of it will simply be forgotten. And so I want some kind of rigorous procedure by which we are able to later audit this and make sure that that didn't happen
<!-- END SOURCE -->

## RN-097: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-097 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-14.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> this is a good thing to hand off to the process reviewer, to be honest, because my intuition is that either approach is fine but that the current behavior of fixing everything before changes can land is probably the better one. Though it is a trade-off, as you say. But fixing any issues that are already in main and requiring those issues to be fixed so that things which are red Go green before changes land is a nice policy to have, because it kind of makes it so that anything that slips through to main gets fixed on the next landing where it gets noticed. But then, as you say, that does hold up some landings for longer.
>
> Now, overall, where I think I probably disagree with you in my intuition, though the process reviewer might be able to measure how much this is actually a problem in practice, is that I don't actually think it's that big of a problem if the bypassing of our normal procedures to get something on main quickly ends up causing something to be red, because we know that it will be fixed on the next landing. So, that's why my intuition is that making sure that everything is green every time we validate is good, because it actually allows us to more cheaply land things on main when we need to bypass, because we know that it will soon be fixed on the next validation if anything like that slips through. And frankly, when we need to do a bypass, it's usually because that is the thing that needs to be happening quickly. So, I don't think I agree with you that the real failure is that the direct route lets changes onto main without the coverage check. I think it's perfectly okay for that to happen, because our bypasses are meant to be quick, and slowing them down adds time to the thing we most want to be quick in order to speed up a thing that is not generally a bottleneck for us, which is validations.
<!-- END SOURCE -->

## RN-101: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

The GM's words for the process reviewer, item RN-101 of the reviewer notes ([../process/reviewer-notes.md](../process/reviewer-notes.md)), moved here by 484 T53 from `docs/process/reviewer-notes/part-15.md`, "His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid (continued)", which points here.

<!-- SOURCE: GM NOTES -->
> Also, do we think guards and hooks should use main?  Or develop?  Most of the project uses develop, so my intuition is we should use develop as well for guards and hooks. Obviously the process reviewer can eventually judge this as a process decision called something like `HOOK_AND_GUARD_BRANCH` but does it make sense to switch it over for now until it gets reviewed later?
<!-- END SOURCE -->

## A homestead is given all it has before the next is placed (2026-09-12)

The GM, 2026-09-12, reading the generated hamlet-placement page (moved here by 484 T61 from `docs/generated/placement-stages-frozen/hamlet-placement.html`, the two `farmstead_fixtures` steps, which point here; first recorded in the `farmstead_fixtures` docstring by a8ecffe161, its last two sentences kept there by c63282f351, the docstring deleted with the Python engine in ea5638968e): *"this farmstead fixtures placement is happening as part of the hinterlands stage, which does not make any sense to me. Our entire approach to homesteads is to place them and then determine what they have and then move on and place more homesteads. So why would we move on to the next homestead that we are placing if we have not placed all of the features on the previous homestead?"* Applied: feature 287's homes rule H32 (`specs/287-placer-guarantees/plan-rules.md`), the farmstead fixtures laid as parts of each household's homestead bundle.

## The tooling's overall size is not a concern; it will be extracted as its own project (2026-12-09)

The GM, 2026-12-09, `specs/477-lane-builder-followups/request.md`, "The GM, 2026-12-09 ~10:3Z (after asking what the overnight 7.5 hours of 477 work consisted of)" (recorded by 477 T268): *"I do understand that the tooling has grown bigger than the project itself but that's fine - I do plan to eventually extract the tooling itself into its own separate project - we've basically built our own "Gastown" adapted to this environment, which is fine.  So the tooling being "too big" isn't a concern I have."* Applied: the tooling's total size against the engine's is not raised as a concern. It does not touch RN-011's file, function and document size limits ([part-6.md](part-6.md)), which stay in force.

## THE GM STARTS WORK AND LEAVES (2026-08-23)

The GM, 2026-08-23 (carried here by 496 T11 from a document feature 496 retired): *"it is bad for me to come back and find that you could have kept going but decided to just stop and ask what to do next. And if one of the options is actually, yes, go ahead and fix it and make it work, then that is always the option that I want."* Applied: `docs/process/feature-work/part-1.md`, "THE GM STARTS WORK AND LEAVES"; `docs/process/GM_ESCALATIONS_FILTERED/`.

## A README is written by a human, for a human (2026-08-24)

The GM, 2026-08-24 (carried here by 496 T11 from a document feature 496 retired): *"you personally should literally never touch a readme file because a readme file is something that should be written by a human for a human."* Applied: `docs/process/README_WRITTEN_BY_GM/`.

## Upkeep of a governing document needs no new version (2026-09-06)

The GM, 2026-09-06 (carried here by 496 T11 from a document feature 496 retired): *"I appreciate the constitution updates but don't think it needs a new version bump just for this level of upkeep / editing."* Kept as his words alone: the document they speak of, the one that carried a version, is retired by feature 496.

## The held follow-ups: the fixes, the defects, the trial and the measurements released (2026-12-03)

The GM, 2026-12-03 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "The held follow-ups: the fixes, the defects, the trial and the measurements released", which applies it): *"yes please file and include that in (a), then do both a and b."*

## Every launch puts what never changes first and what changes last, for the prompt cache (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "Every launch puts what never changes first and what changes last, for the prompt cache", which applies it): *"we need to make sure that everything is putting as much as it can into the system prompt, where 'as much as it can' means all of the content that doesn't change. Or if anything does change it goes at the very end."*

## The 5-builder trial, judged on task throughput alone (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/process-decisions/part-8.md`, "The 5-builder trial, judged on task throughput alone", which applies it): *"we'll end up seeing a higher task completion throughput but going back down to 4 builders anyway because some other metric gets worse even if it's not the one we actually care about"*

## How a shakedown run is measured (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "How a shakedown run is measured", which applies it): *"every time in the past that we have attempted to Run through a dozen tasks or so at a time, it has resulted in us finding just really ... basic issues where things were not able to land, or they had to be rescued and fixed by hand, or they got stuck"*

## Validation skips the hook tests when no hook changed (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "Validation skips the hook tests when no hook changed", which applies it): *"we want to run all hook tests if any hook has changed since the last time we ran the full hook tests in a validation. However, if no hook has changed, then I think it is a waste of time and CPU and everything to be rerunning them. ... our hook tests are essentially, in a lot of ways, just a different project ... I am not concerned about map generation code breaking our hook tests. ... Even though it is run side by side, I think that just the effect on CPU and memory alone is enough for us to want to skip it in that case."*

## Validation re-runs only what the fix-up touched (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "Validation re-runs only what the fix-up touched", which applies it): *"I feel like the rerun gate should be partial, right? I mean, even if they rerun fast, that's not guaranteed to be the case because we will always have some tests and checks which are inherently slow. So being able to skip them probably massively speeds up the process ... go ahead and make that change to make reruns partial, unless there's some reason why we aren't doing that that I'm unaware of."*

## One repair builder for promotion's ejected commits (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "One repair builder for promotion's ejected commits", which applies it): *"I actually would like you to make this change now before we move forward"*

## The two stages are PROMOTION and VALIDATION; 'land' stays generic (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The two stages are PROMOTION and VALIDATION; "land" stays generic", which applies it): *"we say that things land on any branch. So something can land from a builder onto staging, it can land on develop from staging, and it can land on main from develop, and that's all fine. However, something is promoted from staging to develop, and it is validated from develop to main. I think that promotion and validation more closely match what we are talking about in terms of what those steps are doing, and then that allows us to use words like landing or land more generically."*

## The tooling run before the process reviewer and the Rust port, under stop rules (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The tooling run before the process reviewer and the Rust port, under stop rules", which applies it): *"Okay, please raise the soft cap to 70% and proceed with starting the run under those rules now. You are pre-approved to permanently delete the parked old clone and trees when the time comes."*

## The tooling run before the process reviewer and the Rust port, under stop rules (2026-12-05)

The GM, 2026-12-05 (moved here by 484 T06 from `docs/process/process-decisions/part-9.md`, "The tooling run before the process reviewer and the Rust port, under stop rules", which applies it): *"we can delete the old clone and old trees as soon as the new layout is confirmed to work and we know they have no unsaved work we want to keep. We don't need to wait a day."*
