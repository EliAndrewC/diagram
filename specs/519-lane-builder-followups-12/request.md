# Request: lane and builder follow-ups, twelfth feature - 516's overflow

516 reached 99 task ids by 2026-12-23, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for opening it; the section of his below is for one task filed in it. Those its opening rests on stand where they were
recorded, uncopied:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, 489's part
  `specs/489-lane-builder-followups-2/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-18: overflow features need no new
  approval", the words `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` applies;
- on the work itself, `specs/516-lane-builder-followups-11/request.md` and the requests it names.

That 519 is the feature taking 516's overflow is the session's choice (its dispatch of 2026-12-23), not his words.

## 2026-12-23: something must notice resources taken by a process nobody watches

> Silly question, or maybe not so silly question. If there was some stuff just kind of running in the background that was eating up cores and that, like, wasn't attached to any of our builders or whatever, then is that something that our watchdog should check for? I mean, I think something needs to check for it, because essentially there was, like, something broken, right? I mean, there were resources that we needed that were not available for our use because there was something that no one was watching, and I guess the point of the watchdog is to watch for that kind of thing. So I don't know. I mean, I don't know exactly what the design of that would look like, but I feel confident that there is some sort of check that should be done. I mean, not, like, specifically for tail processes in particular, but just for stuff in that general category.

## 2026-12-23: the size of a task's change stands beside its time (RN-249)

(the GM, 2026-12-23, about 5:07 PM Eastern, on the audit of the builders' tasks since the performance fixes)

> I suppose number of lines of code modified including both test and non-test lines seems significant to put this in context, too.  And across how many test and non-test files, across how many crates.  That should probably be a standard thing to consider and maybe even to record in our metrics and have the process reviewer look at - please passthis note along to our process reviewer notes.

## 2026-12-23: how often a builder asks for a compile, beside how many compiler runs that made (RN-250)

(the GM, 2026-12-23, about 5:46 PM Eastern, dictated, on the first table of the builders' tasks; his words on other matters left out where marked)

> So, like, let's take a look at 516 task 19. We've got 31 compiles for 301 lines of non-test code. So that is more than one compile for every 10 lines of code that we've written, and that just seems like a lot. Why was it 31? [...] Now, are you counting compiles as, like, if we changed five crates, then that is five compiles? Because if so, then that does clarify things for me. And then I think that in that case, though, what I really want to see are two numbers. I want to see the overall number of compiles that we're seeing now, but also, like, I guess if this makes sense, the number of compilations or the number of times that we say, "Hey, I'm ready to compile. Please compile everything that isn't already compiled." Does that make sense? Because that number is also meaningful, and honestly should probably be a thing that the process reviewer cares about, so maybe pass this along to the process reviewer notes, and then maybe it should be part of our standard, like, kind of reporting. I don't know if the table that you gave me is something that our tools inherently already put together, but maybe it should be. And then if so, maybe that compiles column should be, like a compound column that shows two numbers instead of one, as some of our other columns already do. One for the one figure and one for the other.

> Now, more crates being compiled than expected does indeed seem like a real problem, and I would like to look at that next, because a big reason for splitting up the crates is to make crate rebuilds faster. [...] So now that I think about it, you've actually given me the better s- metric than the one that I actually asked for.

The last sentence is on crates rebuilt beside crates expected, which he prefers to a count of files changed.

## 2026-12-23: a crate is split by who uses its parts, not by its lines (RN-251)

"And also, when it comes to crate splitting, I do hope that we are doing the splitting in a somewhat intelligible way. For example, let's say that we have crate number zero.

So crate zero is currently used by crates one through 20. But then if it turned out that half of the functions and data types and whatnot in crate zero were actually used by crates one through 10, and the other half were used by crates 11 through 20, then it makes so much sense to split those up into two crates, right? And then similarly, if you have a version where crate zero is used by crates one through 20, and like, most of it is used by crates one through 17, but then a few functions are only used by crates 18 through 20, then it might make sense to split it up there as well, right? I mean, basically, like, we've been looking at lines of code, and I understand that splitting up a crate based on lines of code does not necessarily help, even though there probably will be some kind of best practices around this or whatever. But like, really if you have a crate that is where like every single thing in it is being used by the same other dependent crates, then splitting it up doesn't really do that much for you. I mean, it actually can do a little bit, but that's what you're talking about with the savings being small. But when you have kind of disjoint dependencies, then it can make sense to split it up even if it's already small and even if, like, the number of dependencies won't change, you know? Because then you are saving some amount of time there, right?

So I haven't looked at the code, so I don't actually know what's true, but this is the kind of thing that I think we should hand off to our process reviewer notes for a start, and then think about a little ourselves in order to see whether we actually do want to do any more crate splitting. Because it sounds like, as of now, the answer is that we don't think that we do, but I just wanna make sure that we're asking the right questions."

## 2026-12-23: more builders than compiler places, so that waiting for one costs little (RN-252)

"Okay, but the thing that's pegging the processor is the number of simultaneous compiles, right? So shouldn't increasing the number of builders still be potentially okay, because that will allow us to do the non-compiling work while any builder that needs a compile is then able to kind of wait on one? I understand that increasing the number of builders may increase the average amount of time that we spend waiting for a compiler, but if the overall throughput increases, then that's not necessarily a bad thing, is it? I would like to pass off this bit of queuing doctrine to our process reviewer notes while you think about whether or not I'm right, and we should just increase the builder count now."
