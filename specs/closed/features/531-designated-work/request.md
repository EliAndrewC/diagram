<!-- SOURCE: GM NOTES -->
# 531: the scheduler works only what the GM designates, and what comes of it

## 2026-12-27, about 9:25 AM Eastern: the question

"Okay, are you able to schedule things without turning the scheduler back on?

More generally, when our usage is limited (it resets tonight but I'd rather not run out prematurely) I'd like to be able to designate a set of tasks/features to do, along with whatever fixes and followup tasks get automatically filed.  But currently thatwould mean putting everything ELSE on hold, I think.  What's the best way to do this?  This isn't a one-off since I expect this to come up a lot.  Isthis sa different mode for the scheduler?  Where we maybe run it in "only designated tasks" mode, and any promotion repair or validation fix-up is automatically "designated" as is any followup task from a "designated" task?

Maybe this could be done with simple priority numbers instead of a binary, like the scheduler can get some minimum priority threshhold where any task which doesn't meet that threshold doesn't get scheduled, and then I can set the threshold and bump up the tasks I want ot designate?  And it could be transitive so it would make follow-up tasks automatically meet the threshold? What do youthink?"

## 2026-12-27: what the session answered

- Designated or not, in place of a threshold: priority says what goes first, designation what tokens may be spent on. With one number for both,
  a task ranked high for an ordinary reason would pass the threshold, and about 600 queued tasks would need numbers.
- "Anything a designated task needs, breaks or leads to is designated too. Priorities still set the order within the set."
- "One command that takes tasks or whole features, follows those links, and ends at the reset or when you say. The status line would show it, for
  example `only: 530, S2118`." It extends the run list (`make pool-run`), which today takes single tasks and no feature, does not pull in what
  they wait on, takes only the follow-ups a listed task's own builder files, takes every tooling fault the session files, related or not, and
  does not end at the usage reset.

Q7, as it was put: "May I file that small feature: designate tasks or whole features, and the scheduler works only those, plus what they wait on
and the repairs and follow-ups they lead to? It would run until your usage resets or you say stop."

## 2026-12-27, about 9:35 AM Eastern: the GM's answer

"Okay, because I'd prefer to raise my soft cap and designate a bunch of tasks and then have you turn the scheduler back on to have it schedule.  So yes, please build that and only that.  Then once it's built, turn it on and turn the watchdog back on too (which I assume will just work as intended when running in this mode) and designate the following tasks/features:
-> please do S2117
-> please figure out whether/why our needless rebuilds are still happening and fix whatever is still needlessly happening
-> please close out features 503 along with whatever standalone tasks are needed to close it out, dropping whatever tasks you now find are irrelevant
-> please close out features 529 and 530

Sound good?"

## 2026-12-27, about 9:45 AM Eastern: showstoppers and what the goal needs

"Thanks, and presumably you understand that any new critical showstopper bugs or anything else you later realize is necessary to reach this goal should also be automatically designated to be worked too, right?"

## 2026-12-27, about 10:05 AM Eastern: the status line's words

"I'd also like it if the status line part that says `X queued` only said the number of designated tasks when run in this restricted "designated-only" mode"

"don't list them individually, just say e.g. `21 designated queued`"

## 2026-12-27, about 10:10 AM Eastern: some of it last

"can we prioritize within the designated queue? I'd like to add the remainder of feature 525 to the designated queue as well, but only if we end up with the usage, so putting those tasks at the end"
