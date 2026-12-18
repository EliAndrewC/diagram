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

## 2026-12-18: overflow features need no new approval

> Okay so it also occurs to me that while my explicit approval should be required for opening new features, that should not apply to "overflow" features, i.e. when we exceed 99 tasks in a feature and a new one is filed.

(the GM, 2026-12-18, after approving 492-495 - the further successors 489 T07's move claimed - by hand, 489#0)

## 2026-12-18: the queuing talk - an express lane and shortest-first for compiles

> I think that idle builders sound like the biggest bottleneck right now, and so the reason why I have framed this as a queuing talk is that an earlier analysis pointed at, but I don't think that we gathered enough numbers to conclusively say whether this is true, that the main thing that was happening is that we have some compiles that take a really long time, and we have some compiles that are relatively short. And then anytime you have a single queue in which there are some compiles that take a really long time and some that are very quick, then the quick ones will end up waiting in line behind the slow ones, and then the wait time of your queue will be dominated by the slow items. And this is why there are express lanes at the grocery store, but more generally, this is just something that in queuing theory is one of the most frequently discovered and rediscovered and well-studied things about queuing, and then the solution is pretty similar to what they do in grocery stores, which is to have a separate queue for quick items. So I think what I am most interested in doing is figuring out whether or not the builders that are doing quick compiles would be able to use a separate queue or have a different pool of reserved compilers or something along those lines, such that things that fall under a given threshold use the quick queue. Now, obviously, there are more complicated versions than this, so you can also do priority queuing, where someone who is sufficiently quick maybe uses the separate pool, but then also maybe within one of the queues, maybe the slower queue, then the amount of time that you wait to get your turn, or I guess your place in the queue more specifically, is it self-dependent on how long it is expected that you will take? So, for example, if someone only has to recompile one crate, and then someone else has to recompile four crates, and someone else has to recompile five crates, then maybe the one-crate recompile gets the quick queue, and the four-crate recompile goes in front of the five-crate recompile in the slow queue, even if the five-crate recompile landed first. Now, I'm saying number of crates to be recompiled, but actually that's maybe not the measure that we should use. There's probably something that we could look at very quickly and cheaply in, like, a millisecond or so, I would guess, that would tell us whether or not, or whether or not things are gonna be fast or slow, and then separately whether or not, uh, a slow compile is gonna be faster or slower than another, like number of files that were changed or something, you know? There's, there is probably some metric that would correlate very strongly with recompile times, allowing us to do smart queuing. So before we move forward on any of this, I'd just like to hear what you think about this and what measurements we should take in order to confirm whether or not this is even something that would address our throughput problems, and then what kind of approach we think would do this based on the particular measurements that we have taken. And we can take more measurements as needed.

> That does seem good, and also, we should measure whether or not the express lane should have only one builder reserved or more than one builder reserved. Like, I think that based on our historical data that we've already gathered just from the period of time after our latest, like, major rounds of changes, then we should be able to calculate how often we would have benefited from having more than one thing in the express lane. So, I would like that question to also be considered, and if nothing else, then we certainly should not hard code one as the number of things in the express lane. That should be like a setting, because this is the kind of setting that I would expect the process reviewer to later be able to tweak. And then also, we should be submitting this exchange of ours to our process reviewer notes for later, because if this is not already a documented process decision, then we are going to want to make it one when we pick the process reviewer back up later. So, I'm glad that you are already performing some measurements, and I would like for you to let me know when it is that those measurements have been completed, and then you can tell me whether or not your proposal is still what you think we should do based on those measurements, or if your proposal has changed based on the numbers. And then I can give you the go-ahead on whether or not to proceed with your proposal or if we need to talk more. Thank you.

(the GM, 2026-12-18, the queuing talk held for 489's follow-ups; measurement dispatched to /home/agent/.claude/jobs/dee7e504/tmp/queuing-slots.md; implementation waits on his go-ahead)

## 2026-12-18: the go-ahead on the revised queuing plan

> yes please proceed with that, since it sounds like it will help, and you can measure builder idle time at the same time to figure out how to address that

(the GM, 2026-12-18, answering 489#2: measure why trees sit idle and the build-length predictor, set the express lane to 2, then shortest-first and predicted-length admission only if the predictor earns it)
