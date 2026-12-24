# Request: lane and builder follow-ups, seventh feature - 497's overflow

497 reached 99 of its 100 tasks on 2026-12-20; this feature takes what it can no longer file. The GM's words below are copied from
497's `request.md`, where the session's earlier words of the GM's on the cap stand too.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 501's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-19-a-feature-at-its-task-cap-is.md` (18639 bytes)
  - 2026-12-19: a feature at its task cap is left open, not closed
  - 2026-12-20: at the weekly soft cap, running work finishes and no new task starts (499 T10)
  - 2026-12-20: the Stop hooks under the soft cap's pause (499 T23)
  - 2026-12-20: process decisions sorted for the factory's extraction, per-repository settings, and tags (RN-221)
  - 2026-12-20: what splitting l7r-gate into one program per area would save (499 T31)
  - 2026-12-20: the l7r-gate split approved, high priority (499#0)
  - 2026-12-20: lane-628 bisecting a red no change holds, at splitting run 14 after two hours (499 T34)
  - 2026-12-20: builders started on a named account, an API key with a budget guard (499 T26)
  - 2026-12-20: the status line's builders without the word active, its format a settings file (499 T44)
  - 2026-12-20: the finished-run Stop block over the stand-in dispatcher's builder-briefs (499 T64)
  - The GM's words 499 T57's trial keeps, carried from 477, 489 and 494 (499 T57)
  - 2026-12-21: a count or toggle is a setting the orchestrator changes, never a task (RN-222)
  - 2026-12-20: builders dispatched whatever validation's batch is doing (499 T39)
  - 2026-12-21: research and map work on hold while the work is tooling and process
  - 2026-12-21: why the hook suites are slow in a builder (501 T06)
  - 2026-12-21: the default order of the builders' work
  - 2026-12-21: a builder's memory logged, then a cap set from it (501 T12)
- `request/02-2026-12-21-main-s-validation-left-to.md` (3308 bytes)
  - 2026-12-21: main's validation left to degrade for now, never by slowing builders (RN-232)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-21: the watchdog missed a stuck lane (501 T34)

"I thought that we had some kind of watchdog in place to see whether or not things were stuck. So why didn't that catch this?"

## 2026-12-19: a task that waits on the GM, and the orchestrator lets him know when it is ready (501 T17)

(the GM, 2026-12-19, at about 22:27 EST, as `specs/495-task-procedures-by-kind-3/request.md` quotes him; the part 501 T17 builds on)

> ... So maybe it's like multiple tasks where one of the tasks is making the lists, and then there's a task that, like, waits on me where you as the orchestrator would let me know when that is ready, and then I can look and then tell you whether to proceed. ...

## 2026-12-21: long-running calls keep the orchestrator from answering (501 T30)

(the GM, 2026-12-21, 17:27Z, from the coordinating session's transcript)

> ... I see it says, "Reading one file, running 11 shell commands," which as of this exact moment that I'm saying this, has been running for seven minutes and 70-- and 45 seconds. So, um, I thought that part of what we were trying to do with the orchestrator session was to keep it clear so that my questions can be quickly answered, and that long-running things like that would get either run by the orchestrator but backgrounded or dispatched to sub-agents. So, um, I guess, is there some kind of setting we can tweak that makes it so that long-running tasks that have run for longer than, I don't know, like even, frankly, even longer than, like, five seconds probably, kind of get automatically backgrounded or something? I mean, I don't know if that's even, like, a thing that you can do or not. But is there a way to background a task that you run after the task has been started, or does that require canceling the task and then rerunning it?
>
> This is clearly the kind of thing that needs to be enforced by tooling rather than just something that you remember to do, which is why I'm asking about the semantics and limitations of that.

## 2026-12-22: the other crates split, and when a crate is too big (RN-233)

(the GM, 2026-12-22, about 12:35Z; asked whether to rank and split rustc, reviews, session and plan, over 20k lines and on no list)

> Yes please file the tasks for the other splits as per your recommendation, thanks.  However, we should leave map_a alone and not file for that ne sine we're not touching the map engine at this point.  And then please pass along to our process reviewer notes the question of what kinbd of automated "is a crate too big" checks we should add for the future and when it's good to split, not only based on dize butalso usage, frequency of being modified, etc - this question probably gets its own checklist.

Dictation: map_a is the crate rust/mode_a.

## 2026-12-22: several research sessions at once, the archive search one at a time

(the GM, 2026-12-22, about 14:31Z; told that the plans run one research queue at a time for memory)

> So yeah, um... If you can figure out what it would take to run multiple research tasks at a time, that would be really good, 'cause I want to be able to do that. And if the archive search is a thing that takes a lot of RAM, then we could throttle archive searching in the same way that we, like, throttle container builds. Uh, or sorry, not container builds, but like, uh, Rust compiles, where, like, you can have more builders running than you can have compilers running, and that's fine. That's, like, by design. And so similarly, we could have, like, several research tasks running, but only one of them can be doing an archive search at any given time, if that is the thing that needs to be throttled for memory reasons. And I would like you to do that as a very high priority, kind of figuring that out, because again, that will massively increase our research throughput, and I really want to do a bunch of research today, actually. So, having to do it one research task at a time is gonna slow things down considerably. So, thank you.

> Why would we not have research sessions just use, like, their own, uh, work tree or whatever basically, uh the same way that, like, documentation tasks do?

## 2026-12-22: a quiet researcher is the watchdog's to notice, not the status line's

(the GM, 2026-12-22, about 14:05Z)

> Also, uh, I think we can just eliminate the researcher quiet from the status line. Because if there is a problem, then I want the watchdog or whatever to detect it. And if there's not a problem, then I don't need to see that it's quiet.

## 2026-12-22: the status line's promotion says testing, not checking

(the GM, 2026-12-22, about 14:20Z)

> Also, on our status line, do you think we should say testing and test instead of checking and check for promotion? 'Cause that's what checking is, right? It's just like basically doing our tests and stuff.

(the GM, the same day, about 14:25Z, told it would be a small code change)

> Yeah, that's fine. I'm not worried about the internal names, just the status line. But I thought that we had made it so that that kind of thing could be changed without us needing a new task. It sounds like our configurability still leaves something to be desired. Um, can you not just hard code it, but like, uh, I don't know, just make it a little bit more flexible so that this kind of change is doable in the future? I mean, I think it would be nice if things like if statements and math could be done in the, like, kind of templating level so that we don't need new tasks in order to experiment with the status line, you know?  I do agree that, uh, this is a, uh, lower priority wording change. Although I would probably call it moderate priority rather than low priority. I mean, definitely, uh, behind empty trees fixes, but I would not put it at the back of the queue. I would like it done, um, I guess after our high priority, like, throughput fixes. But then kind of before other stuff, I guess.

## 2026-12-22: the cleanup works beside active builders, and speed comes before space (501 T89)

(the GM, 2026-12-22, in the coordinating session, at 12:20Z and 12:21Z)

> Sounds good, yeah - by design we expect all builders to be active pretty much all the time, so we need our cleanup to work for active builders.

> And for the disk space, remember that performance is most important, so freeing up more spacethan we have to is bad is it makes compiles take longer

(The second as T89's line reads it, its two typing slips mended: "performance is most important, so freeing up more space than we have to is
bad if it makes compiles take longer".)

## 2026-12-22: a finished builder's work unsaved in its tree (501 T91)

(the GM, 2026-12-22, as T91's task line quotes him, the ellipsis its own)

> Surely there's a better way to protect unsaved work, right? ... why would a builder be finished but then have unsaved work that we need to protect?

## 2026-12-23: a crate is split by who uses its parts, not by its lines (RN-251)

"And also, when it comes to crate splitting, I do hope that we are doing the splitting in a somewhat intelligible way. For example, let's say that we have crate number zero.

So crate zero is currently used by crates one through 20. But then if it turned out that half of the functions and data types and whatnot in crate zero were actually used by crates one through 10, and the other half were used by crates 11 through 20, then it makes so much sense to split those up into two crates, right? And then similarly, if you have a version where crate zero is used by crates one through 20, and like, most of it is used by crates one through 17, but then a few functions are only used by crates 18 through 20, then it might make sense to split it up there as well, right? I mean, basically, like, we've been looking at lines of code, and I understand that splitting up a crate based on lines of code does not necessarily help, even though there probably will be some kind of best practices around this or whatever. But like, really if you have a crate that is where like every single thing in it is being used by the same other dependent crates, then splitting it up doesn't really do that much for you. I mean, it actually can do a little bit, but that's what you're talking about with the savings being small. But when you have kind of disjoint dependencies, then it can make sense to split it up even if it's already small and even if, like, the number of dependencies won't change, you know? Because then you are saving some amount of time there, right?

So I haven't looked at the code, so I don't actually know what's true, but this is the kind of thing that I think we should hand off to our process reviewer notes for a start, and then think about a little ourselves in order to see whether we actually do want to do any more crate splitting. Because it sounds like, as of now, the answer is that we don't think that we do, but I just wanna make sure that we're asking the right questions."

(Copied whole from 519's request.md: 501 T56's plan cites these words.)
