# Feature 490 - request

The GM's words this feature comes from.

## 2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks

On 477's 600+ tasks (99 open) and 485's 179 (87 open), and files of megabytes some tools read whole (477 plan-review.json 1.6 MB, archive/ 2.6 MB):

> If something gets read in full by tools and it's multiple megabytes, that seems like a really big freaking deal. And if round histories are growing too, then frankly, it sounds like we might want to close out this feature just as a precaution, and then hand this general question off to the process reviewer for later. And then, I don't know, like maybe in the short run, until the process reviewer is able to take a systematic look at this, we could limit ourselves to, I don't know, like no feature growing beyond 100 tasks or something. Like, once it hits its 99th task, then by the time it files the 100th task, it does so in a new feature, either by closing out that feature and moving things over or by filing a new one and leaving the old one. I think that we should close out the feature entirely as a preference, but I guess if the remaining tasks are in progress in the sense of all either being worked or still being, like, scheduled, where all, every task is either currently being worked or is scheduled to be worked, then there's no need to preemptively close it out and move the tasks because we can instead just let the feature close on its own. But this feels like something that is worth being a little paranoid about until we have a chance to have a lot more confidence and assurances about it than we have right now. And also for that matter, um, I'm not sure that it's okay for tasks.md to even be 40 kilobytes, frankly, because doesn't that get loaded, like, constantly? I mean, I understand that that's, like, a sensible size for a single markdown file to be, but for something that is getting loaded just, like, so constantly, assuming that it is, which I might be wrong about, then that's probably the type of file that we want to keep really small. Although, I guess maybe that just gets handled for us if tasks go into their own individual files, because then we don't have a single tasks.md file at all, and then this concern is moot. And then presumably, we would have, like, a directory for completed tasks, and then moving a task file from open to completed would be part of what happens when we tick it off, I guess, I would assume. Does that sound right to you?

> I mean, I do understand what you're saying about trying to make a more systemic fix, but I'm just concerned that, like, if we end up splitting up the large files or archiving things off, but it's still part of the feature that our sub-agents might end up loading in, then it's just kind of a rake to step on or a pit to fall in, or whatever. You know? It's, it's a foot gun, potentially. That's my concern. What do you think?

(the GM, 2026-12-16 ~16:5xZ)

## 2026-12-18: the GM approves the move's further successors

> I see - yes I approve the creation of these new features.

(the GM, 2026-12-18, answering 489#0: approve features 492, 493, 494 and 495, the further successors 489 T07's move claimed)
