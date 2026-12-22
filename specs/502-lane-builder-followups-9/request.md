# Request: lane and builder follow-ups, ninth feature - 500's and 501's overflow

500 and 501 each reached 99 task ids by 2026-12-22, the most the cap allows; this feature takes what either can no longer file. The
GM's earlier words are not copied here. They stand in `specs/500-task-procedures-by-kind-4/request.md` and
`specs/501-lane-builder-followups-8/request.md`, with the parts each lists under its `request/` directory; his words on a feature at
its task cap are in 501's part `request/01-2026-12-19-a-feature-at-its-task-cap-is.md`. The sections below, which the first tasks
here rest on, are copied whole from 501's `request.md`.

## 2026-12-22: a quiet researcher is the watchdog's to notice, not the status line's

(the GM, 2026-12-22, about 14:05Z)

> Also, uh, I think we can just eliminate the researcher quiet from the status line. Because if there is a problem, then I want the watchdog or whatever to detect it. And if there's not a problem, then I don't need to see that it's quiet.

## 2026-12-22: the status line's promotion says testing, not checking

(the GM, 2026-12-22, about 14:20Z)

> Also, on our status line, do you think we should say testing and test instead of checking and check for promotion? 'Cause that's what checking is, right? It's just like basically doing our tests and stuff.

(the GM, the same day, about 14:25Z, told it would be a small code change)

> Yeah, that's fine. I'm not worried about the internal names, just the status line. But I thought that we had made it so that that kind of thing could be changed without us needing a new task. It sounds like our configurability still leaves something to be desired. Um, can you not just hard code it, but like, uh, I don't know, just make it a little bit more flexible so that this kind of change is doable in the future? I mean, I think it would be nice if things like if statements and math could be done in the, like, kind of templating level so that we don't need new tasks in order to experiment with the status line, you know?  I do agree that, uh, this is a, uh, lower priority wording change. Although I would probably call it moderate priority rather than low priority. I mean, definitely, uh, behind empty trees fixes, but I would not put it at the back of the queue. I would like it done, um, I guess after our high priority, like, throughput fixes. But then kind of before other stuff, I guess.

## 2026-12-22: the project's CLAUDE.md files reviewed by a reader who did not write them (RN-234)

Said of the root CLAUDE.md's first sentence, which called the project "building plans (Mode A) and settlement maps (Mode B), deliberately
one package"; the sweep itself is feature 503's, the standing process the reviewer's.

"So two things. Number one, I don't think that calling things mode A or mode B is ever a good idea, because then you just have to remember, and by you I mean me, but also you, like which mode is which. So, like, we should just have, like, settlement maps and building plans. Although building plans isn't quite right either, because a plan file implies a certain type of map. So it's really, like, misdescribed, you know? Our building maps are not just maps of individual buildings, they are maps of buildings and compounds. And then our settlement maps are maps of settlements. But then more than that, this says deliberately one package, but I'm pretty sure that that's, like, a reference to the old Python code, which, like, implies that the very first sentence of our CLAUDE.md is just wrong. Now, I have not thoroughly reviewed our CLAUDE.md, but my inclination is to think that we probably have kind of assembled it over time, and that it has drifted, and that it really needs, like, a thorough review to see whether it is accurately describing in an efficient way, like, what the project is, and is it providing the information that a new Claude Code session or anything that reads it actually needs? This should definitely become part of Feature 503, and to be honest, this feels like the kind of thing where we probably need some kind of adversarial subagent check for it. Because just saying, "Eh, here's what seems right. I think we did a good job," kind of, like, doesn't work very well. Whereas having some kind of documentation reviewer to say, like, "Hey, this still doesn't look right. This still doesn't conform to our standards," seems good. Um, this is probably the kind of thing that we frankly need, like, a process decision for. But, um, maybe we could hand this, like what I'm saying here, off to our process reviewer notes, and then we can worry about that part later. But as part of Feature 503, we can at least try to clean up our CLAUDE.md, and maybe that should include any other CLAUDE.md files, and maybe that should include figuring out which directories should get a CLAUDE.md file but don't currently have one. Because if you're, like, editing files in a directory, it helps to have, like, a basic understanding of what's there and, like, when you should open one file or another in order to save tokens. And then that kind of CLAUDE.md file probably shouldn't be very large, because you don't want to load a whole lot of extra context in needlessly when you already know what you're doing, but it can save some work. You know? Uh, and again, the process reviewer can maybe figure out a more comprehensive set of, like, rules for this and how that gets checked and what, like, subagent checks should apply what standards to. But for now, if we're just doing an initial sweep, which I would like to do now, then I feel like we can make this work. Like, we can do something sensible to just put our project into a good state as part of Feature 503."

## 2026-12-22: the disk stalls, as far as measured (the coordinator and Host)

Host, 10:44:45 to 10:47:36 AM Eastern, read-only: processes fully stalled 53% of 114 s; git held about half of the blocked samples of the top 12 programs, 85% of its waits in stat or directory lookups, the largest `git ls-files --others --exclude-standard` (218 samples in 9 runs) and `git ls-files --cached --others` (118 in 3). In the clone, by the coordinator: one such scan 18.8 s when nothing was cached, then 0.65 s and 0.19 s; `git status --porcelain -unormal` right after each 0.52, 0.17 and 0.12 s (never timed first, so not a fair comparison). About 35 places in rust/ run the scan, most for themselves.

## 2026-12-22: what the timeouts should be, and whether they do more harm than good (RN-235)

"Unrelated to the cleanup, I do see you running into, like, timeouts on things a lot, like builders hitting a timeout or commands hitting timeouts and stuff. And, like, this is probably a question to pass along to our process reviewer notes, but, like, what should these timeouts be? And, like, are they doing us more harm than good? Are we able to measure that? Is that something we have measured? Are the timeouts that we've set just kind of arbitrary, or were they considered, and do we think they're actually, like, saving us stuff as opposed to just something that kind of happened that we're just working around and that's that are just rakes that we keep stepping on without thinking about it? This is unrelated to feature 503, but it's something that I wanted to ask and at least add to our process reviewer notes and see what you thought about, uh, in the meantime."
