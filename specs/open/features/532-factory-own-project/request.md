# Request: the software factory becomes a project of its own, and the maps stay here

The GM's words as they typed or dictated them, copied whole from the session's transcript. The headings and the paragraphs outside the quotations
are the session's.

## 2026-12-28, 9:42 AM ET: the split proposed

> Something I'd like to prioitize this week, ideally starting today: I'd like to pull the software factory stuff we're working on now out into its own separate project and keep the map stuff here.  What do you think about that?  Has our design and implementation stabilized to thepoint where that's more doable than when we were still in the middle of all of the reorgs and cleanups and process decision rewrites?

The session answered yes, with what it had counted on `staging` that morning: of 98 Rust packages 96 are tooling and 2 map code, none of the 96
built on the map code, `building_maps` built on 8 of the shared tooling ones; about 670 of 4,700 tooling source files (by a search for some fifteen
words) and 61 of 297 process decisions name maps, research or the setting; many tools hold this project's folder names; at least 515 of the 632 open
standalone tasks are tooling's; the maps and research are about 19,000 of 45,000 files. New process decision folders: 81 on 12-25, 53 on 12-26, none
since. It proposed:

1. **Draw the line**: sort every file, rule and task into factory, map project or project settings, mostly by a program.
2. **Stop new ties**: a check that refuses new factory code that names the map project.
3. **Remove the existing ties**: names and folders move into each project's settings.
4. **Prove it**: the factory run on a small, unrelated sample project, the real test of whether it is separate.
5. **Move it** to a repository of its own with its history; the map project then uses a fixed version of the factory and upgrades when we choose.

Builders work on through steps 1 to 4 and are paused for the move alone. Steps 1 and 2 could start that day; step 3 is the unknown, not to be
estimated before step 1 is done. The research tools stay with the maps, since they serve the research record. It offered to file this as a feature
and begin on step 1.

## 2026-12-28, about 10 AM ET: the approval

> yes please

## 2026-12-28, about 9:52 AM ET: its name

The GM asked for ten Rokugan names and was given them, `Karo` among them as "the steward who runs the household so the daimyo doesn't have to".

> I like `karo` a lot so let's go with that.  Depending on the kanji it can mean either the assistant or a furnace / boiler which also seems appropriate.

The session answered with three readings: 家老 (*karō*), a chief retainer, who runs the household for their lord; 火炉 (*karo*), a furnace or firebox;
過労 (*karō*), overwork, as in 過労死 (*karōshi*), death by overwork. The first and third have a long *ō* and the second does not, though all three are
written alike in plain letters.

> True, we should add this subtlety and the third meaning to our notes and whatnot which explain the project name.

So the project's own page on its name holds all three with their kanji, and says which vowel is long.

## 2026-12-28, about 10:25 AM ET: its repository

> https://github.com/EliAndrewC/karo/ now exists as the eventual destination of the karo software factory and your PAT has access to push to it..

## 2026-12-28, about 11:20 AM ET: the decisions split, other projects, Python, one container a project

> are we, I guess, splitting up our process decisions so that the ones that are about the software factory go into the karo project, and then the ones that are about maps stay in the diagram repo? Does that sound correct to you and like something we're already doing?

> one reason why I want to move the software factory out into the karo project is that I would like to be able to have the maps stuff just in its own repo, and maybe even have some of my other projects make use of the karo project to see whether the project can be made to work on something a bit simpler with fewer issues, you know?

> Th-this project is optimized for the diagram repository, but I want to be able to essentially do what we're doing, but for a Python code base as well, which probably will require some work, I realize.

> I should keep one container per project, or like, should the gm-assistant project, or really just should every project that uses karo just run within the same container, and then at that point, the karo orchestrator is orchestrating tasks between the different projects or whatever. That, my instinct is that my guess is that that is not something that we want to do right away, because it would just be simpler for any individual karo- ... setup to be running for a single project, because then we can tweak all of the settings for that project, and we can... We don't have to worry about cross-project prioritization and stuff like that.

He is thinking aloud here, not ordering ("that's just kind of what I'm thinking through and what I would like to puzzle through over the next few days"). For the amendment that plans stages 3 to 5, with RN-221's third sort of decision (optional, pulled in by a project that wants it), which the spec's three sides do not hold.

## 2026-12-28, about 6:20 PM ET: where Karo is worked on, how a project uses it, how a fault gets back (thinking aloud, nothing decided)

> I guess the idea is that I would maybe check out the karo project and then launch a container from it with a different project checked out in its what project are we working on in this checkout folder, or what? I mean, I think that we should generally assume that I am not doing karo work, like work on the actual karo project itself, in any place other than in the diagram project. But I might use karo in other projects, and then I guess those projects could file bugs or whatever. Does that sound right to you? Like, as a way of keeping the projects separate and in separate containers, but still being able to identify problems and then file tasks as such? I'm honestly not sure myself. And to be honest, I'm not entirely convinced that I even have a sense of what the best approach is, you know? But that's why I'm asking.

The session's answer, a proposal and not the GM's ruling: a project's container holds that project's checkout and one fixed version of Karo, installed and not edited there; Karo's own work has one home, the diagram's container until the move and a checkout and container of its own after it; a project files a fault of Karo's as an issue on Karo's repository, with the version, the command and the log's lines; the project goes back to its earlier version meanwhile.

## 2026-12-28, evening ET: one Karo container that holds several projects (the GM's leaning, asked as a question)

> if we build our tooling, then we probably want tooling changes to not have to be rebuilt for every container, like every different project. So this, to be honest, kind of increasingly makes me feel like the karo project should just be the thing that we run, and that we probably should just have multiple different other projects inside the karo container, where the karo scheduler can decide which ones it's working on. Because I just, the more I think about it, feel like any other approach doesn't really work. And this is complicated in the sense that it means that we do have to juggle different tasks from different projects, but I don't think that any other approach, the more I think about it, is really going to work. Because the complication of having multiple karo projects running in multiple different containers and then having to contend for resources with one another and everything just seems kind of nuts to me. Like, I mean, that's the kind of thing that you would do if you already wanted multi-host coordination and orchestration, but that's a huge jump in complexity relative to the jump in complexity of having two different projects having their tasks worked from within the same container, right? What do you think?

The session's answer: agreed, and it takes back its proposal of a container for each project (the section before this one). One scheduler, one set of compile slots and one token budget; each project keeps its own repository, branches, queue and promotion; Karo is itself one of the projects, and the running Karo is its last good build; a fault of Karo's is filed as a task of Karo's. First step: one project worked at a time, the choice a setting; both at once later.

## 2026-12-28, about 7 PM ET: one Karo container approved, with Karo and one other project worked at a time

To the session's answer in the section before this one, and its offer to write that direction into the spec:

> Yeah, that sounds good. And I'm okay with only working on one project at a time, unless we are counting karo itself as a project, because I do think that we probably want to be able to be making karo fixes while we are also working on one other project. You know what I mean?

So the first step is Karo and one other project at once, the other one chosen by a setting; two or more other projects at once come later.

## 2026-12-28, later that evening ET: each project at its own path in the container, and the second drive (the GM's leaning, asked as a question)

> we will probably want to destroy and recreate our container, where we will kind of assume that maybe /karo is how things are. Or maybe we want to volume things in separately. Like, actually, we could make it so that when karo works with a different project, then the diagram project is volumed in at /diagram, and karo is volumed in at /karo or something. I don't know. I mean, that just seems sensible to me. Right? And that means that all of our mapping stuff can just continue to assume /diagram. And our other projects, which have already been implemented to assume their own paths, will be easier to convert because gm-assistant will still be /gm-assistant etc. So does that feel like a good solution to you?

The session's answer: yes, with every project mounted from the start, since a mount cannot be added to a container that runs, and the setting choosing which one is worked. The factory's own code still names no project's path; the maps' code may go on naming /diagram. The GM has a second drive, just arrived; how it is used is to be planned with Host.

## 2026-12-28, night ET: a project added to a container that runs (the GM's idea, asked as a question)

> let's say we want to add a new project to a running container. We can create that project at /newproject within the running container, which will not be visible on the host until the next time we happen to restart the container. And we can have the configuration for the container be updated so that the next time it does start, it will volume in the additional volume. But then there just is that period of time where we're working within the container rather than working on a volumed directory, even though the path is the same. So we don't even have to restart the container to add a new project to it, right?

The session's answer: right. The one hazard: the mount comes only with a container made anew, and making it anew deletes what stood in the old one, so the project is pushed or copied to the host first, and that is a check of the tooling's and nobody's memory.

## 2026-12-28, night ET: a new project is a link to the shared folder until the container is made anew (the GM's answer to the hazard above)

> everything that I would create would be under /host-l7r-repo anyway, so maybe the solution is that on an existing container we make /newproject a symlink to /host-l7r-project/newproject and when the container is rebuilt that just becomes volumed in. That seems elegant.

(The folder is /host-l7r-repo.) The session's answer: yes, better than its own; the files are on the host from the first minute, so no copy and no check before a remake is needed. While it is a link, git gives the real path (/host-l7r-repo/newproject) where the link was named, so Karo resolves a project's path before it compares any two; and the rule that nothing under /host-l7r-repo is edited from the diagram's container gives way for the projects Karo is told to work on.

## 2026-12-28, about 7:45 PM ET: when it is wanted

The GM wants the `karo` repository far enough along by the start of next week (2027-01-04) that Claude Code sessions elsewhere, on another machine and with none of this project's files, can be pointed at the public repository; and wants progress early this week, to know that it will be in good shape. They raised the week's soft cap to 60% for it.

## 2026-12-28, about 7:50 PM ET: a smaller split agreed, and what the public repository is for

To the session's proposal (what runs is freed of the maps' names, about 1,750 lines, mostly by a script whose method is reviewed once and shown on one example; the made-up examples in tests and the comments stay as they are; the renaming by a script; about 30 to 45 tasks, a GUESS, in place of 90 to 125), the GM: "Yes, please do that."

What next week is for, told in the session's words since this file is public. It takes the place of "when it is wanted" above where they differ: the GM's sessions elsewhere will READ the public repository, its process decisions and its documents on where a task's time goes, on saving tokens and the like, and carry the findings over to projects of other kinds. They will not run `karo` there, so nothing here sets it up on another machine. They are glad for the documents to say, in a sentence or two, that some of this is particular to this project and laptop while other parts are general practice, found by experiment, for Claude Code projects that work this way.

## 2026-12-28, about 7:50 PM ET: the move tonight, before Python

> I am not actually champing at the bit to use this on other projects. I'm more interested in splitting it out than I am in having it work on Python stuff. Though I will definitely want to do the Python stuff soon-ish, but that honestly can be like a tomorrow thing. I think that if we could get all of the stuff with the external drive done tonight and also get the stuff with karo being its own separate repo done tonight, then I'm okay with doing the Python stuff tomorrow and then setting up a couple of Python projects with it.

So the order changes from the one approved earlier: the ties are cut, the repository moves (stage 5), and the Python sample and its proof (stage 4) come after.

## 2026-12-28, about 8 PM ET: no example shown to the GM; when to stop; the history as is easiest

> what is the reason why you need my review on the first of the finished examples of the scripted cleanup? ... I don't really feel like I need to review the results beyond that. I mean, what I really care about is just that the projects get split. ... It sounds like you're basically kind of having them both be kind of forks from the same common parent, which is fine. ... I don't really care one way or the other whether it's that or you know, a clean start for the karo project, or for that matter, for Diagram. ... Whatever is easiest and best is fine, because I care about the result, not the implementation details in this case. ... if you do some mechanical scripted transformation and find that it works, then great, keep doing it. And if you do it and then find that it causes a bunch of problems that is going to complicate our plan, then certainly we should stop and talk about it. But similarly, if it looks like the token spend is gonna be a lot higher than what we were thinking, then we should also stop and talk about it. But beyond that, I'm not sure exactly what you feel like you're going to want my input on.

So: nothing waits on the GM's look at an example, and the history goes along as planned. Work stops for a talk with them in two cases alone: the script or the move meets trouble that changes the plan, or the price runs far past what was told (3 to 5% of a week for what is left before the move).

## 2026-12-28, 10:35 PM ET: the container's remake, tonight or later

Asked whether to remake the container now and not after the move (Q14): "I'll be up for a while longer, so either now or later is fine for the container restart, whatever you think is best."

## 2026-12-29, about 8:45 AM ET: the repositories are split first, the names come out after, and fewer of them

Told that the script leaves some 1,500 names for hand work, the GM: "What map names does the script not handle?  Why do they need to be fixed by hand?  We said we were okay with map names in documentation, unit tests, etc as examples.  It's okay for the karo project to explain that it used to do a lot of map stuff."

The session's answer: names of functions and variables (275) stay as they are; a message (213) is changed only where it would mislead someone on another project; 278 are rows to add to the script's list; what acts on a map folder or name, and the lookups of a task by its number alone, are mended before the Python project; none of it holds up the split. Q15, split the repositories first and make this smaller cleanup afterwards: "yes."

## 2026-12-29, 12 PM ET: go on past 68% (Q17)

Asked whether to go on with the split at 68% of the week, 1 to 1.5 points more, to ask again at 71%. The GM: "And yes, please proceed with the karo work while we do this as well, in the manner you suggested. Thank you."

## 2026-12-29, 1 PM ET: the speed-up tasks beside the split, and the cap at 80% (Q18)

Asked whether to pull in seven tasks that make a builder's checks, make decide and test picking faster (1 to 3 points, a guess), and to raise the soft cap from 75% to 80%. The GM: "I do want to do both, although I think my question for you is whether we should get started on that now, or if you think that we should wait until the karo split happens. ... if we're just about to start it, then we should do it first. But if it's gonna be a while longer, then yeah, let's just do that now."
