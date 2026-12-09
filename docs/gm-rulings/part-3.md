# The GM's standing rulings that no spec records, part 3 of 3

The head, with what this file is for and which part holds each entry: [../gm-rulings.md](../gm-rulings.md).

## Record a decision to ACCEPT a limitation, and the alternatives that were declined (2026-08-17)

The GM, 2026-08-17 (moved here by 484 T06 from `docs/guidance/research/research-doctrine.md`, "Record a decision to ACCEPT a limitation, and the alternatives that were declined (REQUIRED)", which applies it): *"we should always document this kind of decision... that way if we look it up later, we'll know it was a deliberate decision"*

## Do not put a question to the GM that our documentation or history already answers (2026-08-24)

The GM, 2026-08-24 (moved here by 484 T06 from `docs/guidance/research/research-doctrine/part-1.md`, "Do not put a question to the GM that our documentation or history already answers", which applies it): *"you should do things the way that our documentation says you should do them unless there is a specific reason not to."*

## Room before packing (2026-10-12)

The GM, 2026-10-12 (moved here by 484 T06 from `docs/guidance/research/research-doctrine/part-4.md`, "Room before packing", which applies it): *"the far easier thing is to make the homesteads slightly bigger. Things were pretty spread out in premodern times!"*

## Its heading is the question a reader might ask from the map (2026-09-07)

The GM, 2026-09-07 (moved here by 484 T06 from `docs/guidance/research/research-record-rules/part-1.md`, "Its heading is the question a reader might ask from the map", which applies it): *"A parenthetical footnote is not useful to a human. If it is useful to you for your future efforts, then you should save it as an HTML comment"*

## A reference QUOTES the passage it rests on, and the quote is checked (2026-09-06)

The GM, 2026-09-06 (moved here by 484 T06 from `docs/guidance/research/research-record-rules/part-2.md`, "A reference QUOTES the passage it rests on, and the quote is checked", which applies it): *"The house style should not normalize british spellings or em-dashes inside things we are quoting, because that requires us to edit other people's quotes"*

## A page the container cannot fetch is not thereby unreadable (2026-09-07)

The GM, 2026-09-07 (moved here by 484 T06 from `docs/guidance/research/research-record-rules/part-2.md`, "A page the container cannot fetch is not thereby unreadable", which applies it): *"I can try to download them myself as a human and then save them somewhere that you can see them"*

## A question has a size (2026-09-26)

The GM, 2026-09-26 (moved here by 484 T06 from `docs/guidance/research/research-record-rules/part-4.md`, "A question has a size", which applies it): *"we have control over whether our page is longer or shorter and whether it gets split up. In fact, I could have sworn that we already had rules in place to require that research findings be split up for precisely this reason."*

## A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS, BY SOMEONE ELSE (2026-09-12)

The GM, 2026-09-12 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-1.md`, "A SPEC IS REVIEWED AGAINST THE GM'S OWN WORDS, BY SOMEONE ELSE", which applies it): *"we should probably clarify the five round cap on reviews. That is intended for the initial creation of the spec ... it is completely fine to go past five rounds because what you're really doing is you're resetting the counter every time you make a change ... once the spec is accepted, then we set the counter to zero the next time that any changes are made mid implementation or later"*

## NO KNOWN REGRESSIONS - and nothing merges to main carrying one (2026-08-17)

The GM, 2026-08-17 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-2.md`, "NO KNOWN REGRESSIONS - and nothing merges to main carrying one", which applies it): *"never count our work as being done when there are known regressions. Nothing should EVER be merged back into main if even one single new regression was added."*

## Pre-existing failures are NOT regressions (2026-10-01)

The GM, 2026-10-01 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-2.md`, "Pre-existing failures are NOT regressions", which applies it): *"I didn't think that we had a rule about not fixing someone else's pre-existing failure under your feature ... We should strike that as a rule ... We should definitely fix the pre-existing failure"*

## FIX DEFECTS WHERE YOU FIND THEM - bugs before new code (2026-08-17)

The GM, 2026-08-17 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-2.md`, "FIX DEFECTS WHERE YOU FIND THEM - bugs before new code", which applies it): *"anytime we are working on the diagram skill and you in the course of implementing a feature come across some new defect - even if it is a defect that did not have anything to do with what you were working on - I would like you to fix it as part of that work ... in general, we should fix bugs before writing new code."*

## Every subagent check runs on the tier its file pins (2026-09-07)

The GM, 2026-09-07 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-2.md`, "Every subagent check runs on the TIER its file pins - a model and an effort - whatever the session runs on", which applies it): *"our subagent checks should all specifically use the Opus model, regardless of what the main claude code session uses"*

## A bundle of small tasks pays the fixed cost once (2026-11-25)

The GM, 2026-11-25 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-3.md`, "A bundle of small tasks pays the fixed cost once", which applies it): *"if our plan review takes, let's say, 4 minutes, then we could probably just do the first 4 minutes of implementation ... and then we can adjust"*

## A decision is recorded where it is made (2026-11-26)

The GM, 2026-11-26 (moved here by 484 T06 from `docs/process/spec-kit-and-reviews/part-3.md`, "A decision is recorded where it is made", which applies it): *"the stuff that we have decided not to do ... is getting captured somewhere that we are able to look it up later, right? ... I want to make sure it's actually happening"*

## Several sessions at once rely on make done finishing fast (2026-09-07)

The GM, 2026-09-07 (moved here by 484 T06 from `docs/process/efficiency-tooling.md`, "And several sessions at once", which applies it): *"I would like to get our tooling back to the point where multiple sessions can simply be doing their work and rely on make done running in a reasonably short period of time and without consuming so many resources that it will overload the available RAM and CPU and other shared resources."*

## Invoking a review agent: launch it EARLY, in the background, and never wait on it (2026-08-26)

The GM, 2026-08-26 (moved here by 484 T06 from `docs/process/reviews/part-1.md`, "Invoking a review agent: launch it EARLY, in the background, and never wait on it", which applies it): *"iterating in a way that allows me to look at something more quickly will probably be more productive than having a built in independent reviewer, which runs multiple times on every pass."*

## WHAT GOES TO THE GM, AND WHAT DOES NOT (2026-09-12)

The GM, 2026-09-12 (moved here by 484 T06 from `docs/process/reviews/part-1.md`, "WHAT GOES TO THE GM, AND WHAT DOES NOT", which applies it): *"I'm trying to figure out why you keep escalating things to me that when I look at them don't seem like problems because it might be that I simply do not understand why they are problems. And, thus, I'm concerned that I will be ignoring something bad."*

## Built the same day, off the shelf (T28) (2026-08-26)

The GM, 2026-08-26 (moved here by 484 T06 from `docs/process/iteration-loop/part-1.md`, "Built the same day, off the shelf (T28)", which applies it): *"based on what code changed, we would be able to detect ... in an automated way"*

## The quick tests in their own folder (2026-08-26)

The GM, 2026-08-26 (moved here by 484 T06 from `docs/process/iteration-loop/part-1.md`, "The "collection" floor is not collection", which applies it): *"could we not move the quick tests into their own folder, and then the pytest command which invokes the quick tests searches only that folder? ... save us, like, five seconds."*

## A task clock is read, never estimated - second incident (2026-08-27)

The GM, 2026-08-27 (moved here by 484 T06 from `docs/process/iteration-loop/part-2.md`, "A task clock is read, never estimated - second incident", which applies it): *"forty five minutes is obviously a lot longer than the six minutes ... I would like another detailed breakdown"*

## An inner function that is hard to test gets lifted out (2026-08-28)

The GM, 2026-08-28 (moved here by 484 T06 from `docs/process/efficiency-tooling/part-3.md`, "AN INNER FUNCTION THAT IS HARD TO TEST GETS LIFTED OUT (GM 2026-08-28)", which applies it): *"If something is only available as an inner function in a closure, then you can move it out into its own function to make it more unit testable. That is a common unit testing paradigm ... you can generally have your unit tests be much simpler if you're just calling functions that take simple inputs and outputs without needing to create a lot of very complicated setup."*

## The status line segment that disappears for a few seconds (2026-12-06)

The GM, 2026-12-06 (moved here by 484 T06 from `docs/process/audits/status-segment-kept.md`, "its opening", which applies it): *"our job status ... will disappear temporarily, and then I will only see ... the cap and the percentage ... after, like, a few seconds, they will come back"*

## The builder agent exists to control what each subagent loads (2026-12-04)

The GM, 2026-12-04 (moved here by 484 T06 from `docs/process/audits/builder-agent.md`, "its opening", which applies it): *"I thought we were setting it for this specific reason, so we could tightly control how much got loaded into each subagent"*

## Fixing lint after green tests does not rerun the tests (2026-12-01)

The GM, 2026-12-01 (moved here by 484 T06 from `docs/process/audits/fixup-kept-results.md`, "its opening", which applies it): *"if all of our unit tests have passed, but there were linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests, because the risk of a test failing because of a lint error is very small, and even in the worst case where it happens, and then a failing test ends up on main, that will be caught during the next landing."*

## The cores are not the same speed (2026-08-31)

The GM, 2026-08-31 (moved here by 484 T06 from `docs/guidance/engine/test-cost.md`, "The cores are not the same speed", which applies it): *"I thought that our parallelization was actually letting us use different CPUs ... xdist dispatches to workers, which are actually different processes so that the global interpreter lock isn't an issue."*

## Asking whether two test hamlets can be one

The GM, undated (moved here by 484 T06 from `docs/guidance/engine/test-cost.md`, "Asking whether two rolls can be one", which applies it): *"do there exist two or more hamlets ... which could be combined into a single hamlet while exercising all of the branches that all of the tests need."*

## New rules land in the scripted path first (2026-08-13)

The GM, 2026-08-13 (moved here by 484 T06 from `docs/guidance/engine/pool.md`, "MIGRATION: new rules land in the SCRIPTED path first, and legacy maps inherit them on conversion", which applies it): *"rather than try to fix our existing maps manually, we'll document the decision to NOT fix this specific map feature on our manually generated maps, but we'll fix this kind of thing in our generation scripts and thus ensure it will be fixed as we convert our existing maps to be generated by the new scripted process."*

## The homesteads come first because that is how lanes were trodden (2026-10-02)

The GM, 2026-10-02 (moved here by 484 T06 from `docs/guidance/engine/placement/part-1.md`, "THE HOMESTEADS COME FIRST BECAUSE THAT IS HOW LANES WERE TRODDEN", which applies it): *"Village lanes are footpaths that are worn by people walking between houses. But in real life, when these farming communities were set up, people built their homesteads, and then the village lanes came after. So it is inauthentic and unrealistic for us to place the lanes first."* The GM, 2026-10-02 (moved here by 484 T06 from `docs/guidance/engine/placement/part-1.md`, "THE HOMESTEADS COME FIRST BECAUSE THAT IS HOW LANES WERE TRODDEN", which applies it): *"planned government projects, which then people build things around"*

## CENTER vs FOOTPRINT: the three ways placement and the checks disagree (2026-07-26)

The GM, 2026-07-26 (moved here by 484 T06 from `docs/guidance/engine/placement/part-1.md`, "CENTER vs FOOTPRINT: the three ways placement and the checks disagree", which applies it): *"if placement is only testing the house's center while the matrix tests its footprint, then maybe the placement test is wrong? Are there other placement checks which are only checking the center? That could explain a lot of overlap issues as well as a lot of inefficiencies."*

## Centers, footprints, and aggregates: which one a rule is allowed to use (2026-07-27)

The GM, 2026-07-27 (moved here by 484 T06 from `docs/guidance/engine/placement/part-2.md`, "Centers, footprints, and aggregates: which one a rule is allowed to use", which applies it): *"I'm not sure it EVER makes sense to use a center instead of a footprint... we've had a lot of bugs slip through because of using centers, which makes me wonder whether we should just ban them."*

## Each new kind of thing names what it must not overlap (2026-07-25)

The GM, 2026-07-25 (moved here by 484 T06 from `docs/guidance/engine/placement/part-2.md`, "And its FEATURE CLASS (feature 150)", which applies it): *"every time we add a new type of thing, I end up looking at the map and saying 'oh, this new thing should not overlap with X'."*

## RECORD A FOOTPRINT THE EXTRACTOR CAN READ - classification is only half (2026-07-27)

The GM, 2026-07-27 (moved here by 484 T06 from `docs/guidance/engine/placement/part-2.md`, "RECORD A FOOTPRINT THE EXTRACTOR CAN READ - classification is only half", which applies it): *"in general we always want overlap checks to use full footprints."*

## Time traded for memory, deliberately - read before speeding up a render or the tests (2026-10-04)

The GM, 2026-10-04 (moved here by 484 T06 from `docs/guidance/engine/performance/part-1.md`, "Time traded for memory, deliberately - read before speeding up a render or the tests", which applies it): *"we got a huge savings in RAM. And it did add a little bit to our render time, but in this case that is fine"*

## One placer for all labels (2026-09-27)

The GM, 2026-09-27 (moved here by 484 T06 from `docs/guidance/maps/buildings/part-1.md`, "Scale", which applies it): *"adopt this standard into our project ... one placer for all labels"*

## The builders' report has a fixed format (2026-11-26)

The GM, 2026-11-26, recorded until 484 T06 only in `docs/process/process-decisions/part-1.md`, "The builders' report has a fixed format": *"The first two already have my pre-approval if the metrics we gather demonstrate their effectiveness"* Applied: `docs/process/process-decisions/part-1.md`, "The builders' report has a fixed format".

## A run record is a directory of files, never one file (2026-08-24)

The GM, 2026-08-24, recorded until 484 T49 only in `docs/records/perf-log.md`, "Why a directory and not one log file": *"I thought that the general
way to deal with this would be to have a directory rather than a file... I'm not sure if you implemented a single file
because you figured out that this will not be a problem or if my instructions simply got dropped."* Applied: `docs/records/perf-log.md` and `docs/records/run-log.md`, "Why a directory and not one log file".

## The full gate's every run is recorded, to be audited after the fact (2026-08-24)

The GM, 2026-08-24, recorded until 484 T49 only in `docs/records/run-log.md`, "Why it exists at all": *"if there exists a make done that can be run in order to run the full tests, do we
still have the ability to audit that it is only being run when we have fully completed a feature?
... not just confirming that in the moment, but also being able to audit after the fact."* Applied: `docs/records/run-log.md`, "Why it exists at all".

## The session's rust-analyzer turned off, and the hand-in that records it (2026-11-29)

The GM, 2026-11-29, recorded until 484 T49 only in `docs/records/measurements/2026-11-29/rust-analyzer-off/results.md`: *"yes please turn it off"*; then *"please fix it by a
hand-in that records the change - I authorize it"*. Applied: that record (461 T157).

## A landing that blocks everything takes the direct route (2026-11-29)

The GM, the evening of 2026-11-29, recorded until 484 T49 only in `docs/records/measurements/2026-11-30/461-t243-like-restated/results.md`, "T198: T31's after figures over 19:26Z-03:26Z": *"if this landing doesnt
work we should take more drastic action"*; then *"if there are e.g. test failures, future runs will catch them and this is
blocking EVERYTHING"*. Applied: main fast-forwarded to develop by hand that night (f844f7ffce, 08ad203da2), as that record says.

## Quote what you cite (2026-09-07)

The GM, 2026-09-07 (moved here by 484 T06 from `docs/guidance/research/research-doctrine.md`, "Quote what you cite", which applies it): *"it is correct to make L7R setting notes an exception to the citation rule, so that should indeed be a documented exception"*
