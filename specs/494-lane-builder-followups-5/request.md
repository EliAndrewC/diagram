# Feature 489 - request

The GM's words this feature comes from.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 489's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-16-close-out-a-long-lived.md` (18293 bytes)
  - 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks
  - 2026-12-16: moving the open tasks while they are being worked
  - 2026-12-16: measurement tasks rank right after showstoppers
  - 2026-12-16: the map code switched off while the process work runs
  - 2026-12-16: map code kept apart from the process tooling; the extraction later
  - 2026-12-16: Rust build suggestions from another system (not the GM's directives)
  - 2026-12-16: how fast a test should be
  - 2026-12-16: test speed the primary focus, stopped by measurement
  - 2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work
  - 2026-12-16: mechanical methods before reading, by default
  - 2026-12-16: big savings for little effort first, on principle
- `request/02-2026-12-17-validation-off-promotion-and.md` (2054 bytes)
  - 2026-12-17: validation off, promotion and builders on

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-17: a hook never compiles the gate (489 T01)

> skip the hook if it's not compiled while then checking to see if a compile is in process, and then if it's not, then we can kick one off ... it's okay if we skip a few hooks at the very beginning of a session in a new container

(the GM, 2026-12-17, as 489 T01's task line quotes him - a hook-time gate query skips where no gate is built and starts one detached build where none runs)

## 2026-12-18: validation back on

> Sounds good, thanks.  This is probably as good a time as any to turn the validation queue back on then.  There's less stuff competing for RAM and CPU and disk usage and such, and the extra validation will shake out any required followup tasks overnight.

(the GM, 2026-12-18 ~03:4xZ)

## 2026-12-18: the GM approves the move's further successors

> I see - yes I approve the creation of these new features.

(the GM, 2026-12-18, answering 489#0: approve features 492, 493, 494 and 495, the further successors 489 T07's move claimed)

## 2026-12-17: why a crate is split only in half (494 T16)

> Any reason why only splitting it in half?  I mean, you say "along its natural seams" so is that because 2 pieces is natural given the design?  I ask because that's still >40k lines of code each, which seems like a lot!

(the GM, 2026-12-17 14:04Z, on the two-way splits 477 T703 and T704 were filed with; T704 is now 494 T16. Copied from the session's transcript, where the task line holds it shortened)

## 2026-12-19: the prompt hook times out on a GitHub fetch (494 T45)

His words, whole (T45's line of tasks.md shortens the first):

> Mostly unrelated: I keep seeing this:
> ```
> UserPromptSubmit hook ["$CLAUDE_PROJECT_DIR"/scripts/hooks/l7r-hook UserPromptSubmit] timed out after 1m
> Its output was discarded. Raise the hook's "timeout" to allow more time.
> ```

> Why are we doing a git fetch on a user prompt submit? That seems inefficient

## 2026-12-19: filings put off that need no wait (494 T51)

> I keep seeing you say you need to wait to file things, but I still don't understand why.  I thought you could submit things to get bisected into the staging branch just like the builders do, which shouldn't require waiting.

> Since that keeps happening even though this has been in place for some time, do we need some enforcement for this?

(the GM, 2026-12-19, at 02:00Z and 02:01Z. Copied from the session's transcript; the task line joins the two with an ellipsis)

## 2026-12-17: a builder slot reserved for the promotion queue (494 T58)

> Can we reserve a builder slot for the promotion queue?

(the GM, 2026-12-17 ~01:4xZ. Copied from specs/477-lane-builder-followups/request.md, line 95, for 494 T58's task line)

## 2026-12-19: a change is queued for one stage at a time (494 T47)

> I don't understand.  If something has not reached develop yet then it shouldn't be counted as queued for validation, and if it's queued for validation then surely it's already reached develop and thus isn't queued for promotion, right?

(the GM, 2026-12-19, at 01:21Z. Copied from the session's transcript)

## 2026-12-19: a check moves earlier only where what slips through breaks develop, not because validation found it

> And sorry, when you say that neither filing nor promotion ran the check that would have caught the bad line, so it first failed at validation, and so you're adding a check there, then can you tell me what you're talking about? Because I am concerned that we do have a recurring pattern here, which I want the process reviewer to eventually handle, but which I keep having to catch, which is that our project documentation and our documentation of what runs at what stage should make it very clear that it is not inherently a problem if things don't get caught until validation, and that doing more checks earlier in the process in a way that slows down every builder is not an acceptable trade-off in order to have a faster validation process. If validation is slow because it's finding things for the first time, then that's fine as long as most of the things that it's finding are not catastrophic to have slipped through as far as they got. So, for example, if changes to our tooling and hooks are constantly reaching develop in ways that, like, break everything, that cause you, the orchestrator, to need to constantly fix things, and thus our entire process is slowed down, then that is a good sign that we need more checks at the promotion stage. On the other hand, it is not inherently a problem if validating things takes a long time because of finding lots of little issues like linting and whatever else, because that may be the appropriate time for those things to be found and fixed. So, I want to make really sure that you're not falling back into old patterns and then making our builders and promotion slower for no good reason, simply because bugs were found at the validation stage.

(the GM, 2026-12-19, at about 13:15Z. Copied from the session's transcript)

## 2026-12-19: a builder starts from develop alone, never waiting on main (494)

> I don't understand why the main branch is blocking our ability to start new builders. Because again, main is not the important branch. So, do we have some kind of dependency on main that we're not supposed to have, or what's going on here?

(the GM, 2026-12-19, at about 13:45Z. Copied from the session's transcript)

## 2026-12-19: the weekly usage percentage logged as tasks finish, with whose account it is (494)

> I probably would like to have a percentage history kept. Like, not anything serious, and certainly only things that we would be tracking mechanically. [...] it would be nice if when each task logged its final numbers, if it logged the current percentage of weekly usage and the account that was currently logged in. [...] And I'm not saying you need to create the capability to do those graphs right now, just, uh, recording the information that could be used to make such a graph in the future, you know?

(the GM, 2026-12-19, at about 13:55Z; personal details left out. Copied from the session's transcript)

## 2026-12-19: time, turns and tokens logged for each task (494 T86)

> Oh, wow. Yeah, we should definitely have them save their token usage. Do they save their turns? I think that time, turns, and tokens should all be things that get logged at the task level, if that is something that we can mechanically do, so that we can reconstruct where our time went, what our turns were used for, and what generated our token spend. This will be quite important for the process reviewer eventually as well.

(the GM, 2026-12-19, at about 14:00Z. Copied from the session's transcript)

## 2026-12-19: a breakdown of time, turns and tokens beside the task time breakdown (494 T84)

> Yeah, I guess in retrospect, when I requested that the action be referred to as the task time breakdown, that probably did make it sound like I was only interested in time. Whereas actually what I care about is time, turns, and tokens. All of that. Which means that I suppose the task time breakdown, while still useful as its own thing, because sometimes I really do only care about time, probably needs to be supplemented with a new action or a new breakdown or something that includes this other stuff as well. Turns and tokens. Like, I don't know if that's a new make file action or whatever that is a sibling to the task time breakdown action, but we probably do need something like `Task time, turns, and tokens` which might be `make task-time-turns-and-tokens` or something equivalent to mechanically provide this kind of breakdown. Though again, I don't know if that would actually be a makefile target or just its own script. And by script, I probably mean Rust command, or if it's a makefile target that uses a Rust command, I don't know. But does all of that make sense as something that we want as part of the kinds of metrics that we're assembling? Because all of this is stuff that I would want the process reviewer to consider, where time is the most important factor, with token usage being secondary, and turns being important insofar as they affect both time and token usage.

(the GM, 2026-12-19, at about 14:04Z. Copied from the session's transcript)

## 2026-12-19: the coordinator restarts itself onto an update when nothing is disrupted (494)

> Are you able to schedule respawns yourself? Like, is that something that we can build into the project where you as the orchestrator are able to tell when a respawn would apply an update and when it is safe to do without disrupting anything?

(the GM, 2026-12-19, at about 14:29Z. Copied from the session's transcript)

## 2026-12-19: the go-ahead on the coordinator's own restart, the first one watched (494 T91)

> Okay. So how about you go ahead and build that, and then when we're ready to do the restart, like kind of for the, for the first time, you can let me know, and then I will pay attention to whether or not things restarted properly. Like, I can prompt you and ask you after the restart. Though I would think that your startup hooks could just, like, ensure that the correct thing happens, I would think. But I can still be here to check the first time it happens. Does that sound like a plan?

(the GM, 2026-12-19, at about 14:51Z. Copied from the session's transcript)

## 2026-12-19: whether running the failing tests before the code earns its compile

> And then, I guess I understand why we are trying to run the failing tests first, but I guess because our compiles are so expensive, then what do you think about not doing the test-driven development thing and, like, not running the failing tests first? Like, we could write them, but then not actually try running them until we've written the code. I guess the way to figure out whether that makes sense as a time savings is probably to think about how often we have benefited from ensuring that the tests actually fail. So, for example, if we looked at the last 12 hours and then saw that every time we wrote the failing tests, we wrote the failing tests, compiled them, ran them once, and then we always just proceeded with the implementation, then that probably means it's not worth the time, turns, and tokens to compile and run the failing tests before doing the implementation. On the other hand, if we find that some non-trivial percentage of the time, we ran the failing tests and then they didn't fail, and then that alerted us that there was a problem with our design, then that would demonstrate that we are reaping the benefits of a test-driven development approach. So, can you check and see which it is? And then if it turns out that we are not actually really, in this particular case for this particular project, benefiting from a test-driven design approach or a test-driven development approach, then we can stop doing TDD and still maintain, of course, our 100% code coverage. But it's just we can skip that initial compiling and running the tests, thus reducing our number of builds by at least one for every builder. And then this is a decision that we should hand off to our process reviewer notes so that later on we can turn that into, like, a first-class thing that gets looked at and reviewed periodically and all of that good stuff. Sound good?

(the GM, 2026-12-19, at about 15:02Z. Copied from the session's transcript)

## 2026-12-19: the prompt's tree sync goes (494 T93)

> I think that the tree syncing is no longer necessary, isn't it? Because doesn't that date back to when we were doing clones, where like every session got its own clone based on what was the session name? So, can't we just completely get rid of the sync that happens on user prompts now, right? And then for that four seconds of setup and about a dozen small lookups, can you break that down for me? And then also just tell me what things outside the sync actually exist, even if they are not currently being logged such that you can't break them down exactly by time.

(the GM, 2026-12-19, at about 15:15Z. Copied from the session's transcript)

## 2026-12-19: a task built inside another is ticked with no session step (494 T79)

> [...] our tooling should kind of already know and be built around the idea that develop is what matters for things getting ticked [...]

(the GM, 2026-12-19. Copied from T79's line of tasks.md, which quotes this much of it; the rest is not recorded there)

## 2026-12-19: small savings compound; ask first whether a hook is needed (494 T93, T94)

> Okay, that sounds good. I mean, I understand that just eliminating the one extra build won't be that big of a difference, but again, if we can save 3% here and 3% there, it really does add up over time, and this is the kind of thing that, uh, we should hand off to our process reviewer notes if you haven't already, because that is the kind of thing where those, uh, savings do compound over time. And then, it does seem weird that we're making 10 different small GET calls on these hooks, and I feel like that could probably be made to be more efficient, especially for checking, like, are we checking my name and email every time? That doesn't seem like something we should need a hook for. Same with merge settings and the GitHub address. I don't understand why those would be done at the hook level.
>
> More generally, this is probably another good thing for the process reviewer notes, because when evaluating hooks, sometimes there can be a tendency to hyper-optimize a hook when, in fact, the correct thing to do is to realize that the hook is not necessary and then cut it out completely. This segues into a larger discussion that I would like to have, but I want to make sure that we kind of address this stuff at least by filing tasks and prioritizing them appropriately before we move on to that larger discussion. And it feels like this is the kind of thing we can hand off to the process reviewer notes in the first place.

(the GM, 2026-12-19, at about 15:22Z. Copied from the session's transcript; his closing lines on the order of the talk are left out)

## 2026-12-19: a feature at its task cap is left open, not closed

On the session's plan to close 490 at its cap of 100 tasks and move its open tasks to 495:

> Hold on. When we reach a 100 task limit, I didn't think that we had to close the previous task. I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there. But it sounds like we actually close out the existing task. That seems unnecessarily complicated.

(the GM, 2026-12-19, at about 16:10Z)

> We did have a step where we manually closed out one very large feature that had over 700 tasks in it, but that was meant to be a one-time thing, not the general process going forward.

(the GM, 2026-12-19, minutes later)

Read by the session as: a full feature takes no more tasks, its successor takes the new ones, and it closes when its own tasks are done; nothing is moved. This takes the second of the two routes of his words of 2026-12-16 ("or by filing a new one and leaving the old one") as the ordinary one, in place of the close-out he then preferred.

## 2026-12-19: the build cache drops what nothing can use any more

> when we do something like split up a crate, then that is leaving behind a bunch of old files in our builder trees, which are eating up a lot of space. And at one point, we were down to less than 10% of available space on our partition, largely as a result of this.

(the GM, 2026-12-19, at about 16:03Z)

> For the cache cleanup, yes please go ahead, while I consider the general improvements question.

(the GM, 2026-12-19, at about 16:25Z, on the session's proposal: an exact rule, each tree judged by its own code, run in the background when a tree takes code that changes its crates or their dependencies and again when the disk is low; a one-time removal of about 106 GB by the same rule; the age rule kept for what cannot be proven dead, with last-read times recorded on the disk again; incremental builds stay on)

The last-read times were then declined: the host session relayed at about 16:30Z that the GM keeps the disk noatime, because recording access times slows the builds (his words not seen here).

## 2026-12-19: the builds that timed out and were rerun (494 T95)

> Though I suppose I should also clarify that before talking about the future work, I want to make sure that the thing that you talked about where we were doing multiple builds in order to build multiple crates, that, like, that is already being handled such that we have tasks for doing that more efficiently, including and especially the thing where some of our builds were timing out and then having to be rerun, because that is, like, super inefficient. And it seems like between that and the issue where we were waiting for a build slot when we shouldn't have had to be, uh, that will address most of the time that we are spending on our tasks. [...]

(the GM, 2026-12-19, at about 15:24Z. Copied from the session's transcript; the rest of the message, on the day's time figures, is left out)
