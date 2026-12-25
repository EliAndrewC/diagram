<!-- Part 2 of specs/489-lane-builder-followups-2/request.md, the GM's words verbatim, whole dated sections (477 T294); the index there lists every part -->

## 2026-12-17: validation off, promotion and builders on

> Any reason why we're limiting to only two builders? I do think that what you should probably do is restart the promotion queue, but not the validation queue. Can you do that, like now, so that we're landing things on the develop branch, but then not on the main branch? Because we really kind of don't care about main at this exact moment. You know, like today, main doesn't matter very much, and it's probably better to save the resources until we've at least had the queuing talk, because figuring out where main's validation work falls in our queuing will be part of that talk. So at least between now and then, we want to keep the validation turned off, but we probably do want to be promoting things to develop.

(the GM, 2026-12-17 ~19:1xZ; the session: under run-dispatch=runner the lane's runner both validates and starts the run list's builders, so a lane hold would stop the builders too)

> How about you work a task that allows you to start and stop them separately? So that, like, builders can be started from the run list while promotion is turned on, even if validation is turned off. Because I think that turning off validation is something that we will want to do in the future at other times as well, quite frankly. And so I think that that is a generally useful thing, which is kind of urgently needed right now, but will continue to be useful in the fu- future. So why don't you immediately implement something that allows us to do that, then do whatever has to happen to manually promote staging to develop once that new feature has landed on develop, or rather, once it has landed on staging, then we make sure that it gets to develop, and then we make use of that in order to do this in an officially supported way. Does that sound good to you?

(the GM, 2026-12-17 ~19:2xZ; builders set to 4 on the same answer)
