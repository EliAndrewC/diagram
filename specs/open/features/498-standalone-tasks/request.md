# Request: standalone tasks, and specs/ split into open and closed

The GM's words of 2026-12-19, copied whole from 497's `request.md`, then his go-ahead.

## 2026-12-19: one backlog for general improvements, a file a task

> So with re- regards to tasks and features','for the last several days?

(the GM, 2026-12-19, at about 16:07Z)

The session proposed: features kept for work with a real goal and an end; general improvements in one standing backlog, labeled by topic, a file a task, no spec and no task cap; nothing reorganized until the types of work are settled.

> My question about the general improvements in one labeled backlog is that, as a sanity check, is the idea that, like, we would have something like a backlog folder with maybe like an open subdirectory and then like a closed subdirectory, and then each task is just an individual file within that folder? Like, is that the general shape of the kind of thing you're describing? And therefore, because each task is only a single file, then there's no overhead and it doesn't matter how large the backlog gets or whatever? Does that sound right?  I just want to make sure I understand kind of the general shape of what you're proposing.

(at about 16:28Z)

> I think that for the tasks, it seems like we would probably want to have some kind of, like, rules around how backlog tasks are structured so that the first few lines maybe are, like machine parsable because they're in some kind of, uh, predefined format that has, like, the name of the task or whatever. And, uh, I don't know, maybe the name of the task is also in the file name, but... Then again, maybe it's not because then it becomes complicated. Actually, it probably should not be in the name of the file name because I think what would happen is that if we ever had to change a task name, then we would run into issues because then the file name has to change. Whereas if the task file name is just the unchanging ID, then we never have to worry about an entire class of problems that's like old stale references to file names that don't exist anymore, you know? I mean, we can solve all of that with symlinks, and we can solve it with automated updates, but that's just like a whole lot of work for something that we could eliminate completely by just having file names be only the ID.
> 
> I don't have an exact idea in mind for what this format would be, but it seems like it would cover the things you're talking about, like what type of task this is, so that our automated tooling could automatically extract that. So, like, this might be what you already had in mind when you talked about reading the first few lines, but I was thinking we could go a step further and then have some kind of separator, like if there's a line that just contains `---` Below the lines that contain the task metadata, then our parsers could check for that up to some max amount or whatever. Because that is the kind of thing that detecting malformed files is something that all parsers and kind of tooling already has to deal with. And then that allows us to kind of annotate and tag things, and then like we can also essentially add arbitrary key value pairs, or labels, or just things in general, even that don't have use yet. And then any tool that doesn't consider those things just ignores them, which I feel like is a generally good design for how to handle stuff like this. Does that make sense to you, and are you able to incorporate that into the proposal and the move?

(at about 17:00Z; all copied from the session's transcript)

> As I think about it, though, um, naming things is hard, and we probably do want to distinguish, like, a feature backlog from a, like, unaffiliated task backlog. Like, I'm honestly not sure what to call this. So, can you pitch for me some possible, like, short terms that we could use for, like, what do we call this kind of task? You know, is this a standalone task? That might be best, but there might be other terms, especially if there are things like this that, uh are used more widely out in the world, then kind of being able to reuse an existing term is always nice.

(at about 17:02Z)

> Let's go with `standalone task` because `ticket` feels like it could refer to either a feature or a task.
> 
> So I think I want something like this directory structure:
> specs/
> ├── open/
>     ├── features/
>     ├── standalone-tasks/
> ├── closed/
>     ├── features/
>     ├── standalone-tasks/
> 
> Does that seem reasonable? I mean, one concern that I have is that if we are referring to tasks and feature files by file path, then that would cause a problem when they move from open to closed. But I think in general, we probably shouldn't be doing that, right? Like, actually, I haven't checked to verify this, but I think that even in our, um, process decision references, that we specifically exclude our specs directory from things that we track references to, because that's mechanically assembled and that's something that was easy to do, right? So does that seem like something that we can/should do?  What do you think?

(at about 17:12Z; both copied from the session's transcript)

## 2026-12-19: the go-ahead, the reference files first

> and yes, I do want you to file that feature, but I think that before we work that feature, we should fix our reference assembly code and reference checks for our process decisions to exclude the specs directory, because I don't think that those should be included. And then, um, I believe that it is mechanically possible to just go back and then fix all of our open ones that have all of our existing converted process decisions that are already in the new format with just a simple mechanical pass, so we could fix that at the same time, right?

(the GM, 2026-12-19, at about 17:25Z, answering 497#0: "Shall I open a feature for this?")

## 2026-12-19: the closed folder stays flat

> And for what it's worth, I'm not that worried about the closed standalone tasks folder, simply because I believe that on modern Linux file systems, we can get up to like tens of thousands of files without it being a problem. I mean, scanning the directory is still a linear thing, but I believe that looking up a file when you already know its file name is a fast operation, even in a directory with tens of thousands of files on a modern Linux file system. Is that correct?

(the GM, 2026-12-19, at about 17:20Z; so no subfolders, against the proposal below)

## 2026-12-19: tasks stay in git, fast-changing status does not

> And then I have a separate question that I want to talk about before we actually start that feature, and that is essentially the question of whether you think this still belongs in our repository or not. So we are still in the process, I believe, of migrating away from SpecKit. And even before we did SpecKit, we did have kind of plan files with checklists of tasks that we checked off. And one reason why we started using SpecKit was because that offered us a way to kind of implement that pattern in a manner that someone else had already figured out, which was great. Um, but there are both advantages and disadvantages to tracking these tasks and features within the repository, essentially making them Git data rather than putting them just in literal GitHub issues, which we have tooling for and which many projects do. So, I kind of feel like it's worth having a discussion in which we consider the pros and cons of continuing to do things in the way that we have been doing them, right? Like, tasks are files that exist within the repo rather than being, like, a GitHub issue. So, I'm aware that there is no single best practice for this per se, especially with software factories such as the one that we are building, and obviously there is Steve Yegge's Gastown, and I know that there are some other similar projects that kind of do what we are doing and then have a merge queue with tool-based git bisect and whatnot. So I'm curious what the commonly accepted best practice is, if one exists, for the kind of software factory that we are building, and what the pros and cons are, or whether there even is a best practice. Basically, I just don't want to keep doing something out of inertia. I want to, like, really think about why we are doing it this way and not a different way. So tell me what you think about that.

(the GM, 2026-12-19, at about 17:24Z)

The session's answer, summarized: no agreed best practice was found (OpenAI's Symphony keeps tasks in Linear, its harness team keeps plans in the repository under active/ and completed/, Beads moved from files in git to a database beside the code and lost that a task closes with its code). It advised: what a task IS (its description, plan, review, result) stays in git, so it closes, and reopens, with its code; what changes fast (who works it, what is held, the order of the queue) stays out of git, as much of it does already; GitHub Issues at most as an inbox. Measured: 53% of the commits on develop from 2026-12-13 to 12-18 touched specs/ alone, and at least 7 of the last 40 hand-in conflicts needed a hand only for a shared plan file. To be weighed again if builders run on several machines, others join, or conflicts stay common.

> Now, when you say we should keep fast-changing status out of Git, like who's working on it, what's on hold, and the queue order, uh, you say much of this already lives outside of Git, so I agree we should keep that outside of Git. Uh, and it does also sound like there might be additional things we would further move outside of Git. I think that some of the downsides that you are listing for keeping it in the repo doesn't necessarily apply to us because tasks sharing a plan file goes away for standalone tasks, so I'm not really worried about that. And then I don't think that will be as much of a problem for our, like, actual features, though I guess we'll see. But you're right that feature 498 can make a rule about keeping fast-changing status out of Git. And... Yeah, I think I am happy with this direction, so go ahead and file its tasks, because I am comfortable with keeping things in Git for now. And like you say, we can reevaluate if it ever makes sense to do so.

(the GM, 2026-12-19, at about 17:40Z; both copied from the session's transcript)

## 2026-12-19: an id says what it names

> I just noticed: w.r.t. your task metadata proposal, this:
> > waits-on: 118
> should be something like
> > waits-on: S118
> or
> > waits-on: F123.T118
> or something, to disambiguate.

(the GM, 2026-12-19, at about 17:45Z)

The session's reading: in a header a bare number is refused as malformed; `S118` is a standalone task, `F123.T118` a feature's task, `F123` a whole feature, in every field that names one, `id` too. "495 T45" in prose goes on being understood.

## The session's proposal he answered

What he was shown, in the session's words, so not his: a file opens with `---`, then `key: value` lines (id, title, type, waits-on, touches), then `---`, then the rest; a field no tool knows is ignored, while a malformed file is reported and never dropped from a list, and the filing tool warns of a likely misspelled field; tasks and features are referred to by id, never by path, since a path changes at closing; a standalone task has a prefix of its own (`S123`), apart from feature 123 and a feature's T123; `closed/standalone-tasks/` may be split into subfolders later. The order: the tools find a feature or a task by its number wherever it stands; a check refuses a new path reference; new general work is filed as standalone tasks; the open tasks of the follow-up and procedure features move over, those of a real feature left behind, labeled by the types of work once he has reviewed them (495 T43); everything moves once, by a script, at a quiet moment, references in living documents and code rewritten and historical records left as written; closing moves a file by itself. Measured 2026-12-19 on the coordinator's tree: 413 features, 39 open; about 18,500 mentions of a feature's path outside specs/ (10,817 in docs/records) and 13,145 inside; about 170 Rust files look spec folders up; 189 non-test Rust files name tasks.md, 308 to 311 open tasks to move.

## 2026-12-19: a feature's task is a file of its own too

> I know we've gone back and forth on new tasks going to staging vs going to develop.  I believe we changed them to go through staging to prevent merge conflicts, but now that all new tasks each get their own separate file, both for feature tasks and standalone tasks (if I remember correctly), I don't think that's an issue any longer.
>
> Updating an existing feature in some way other than adding a new task probably does need to go through staging, but I would expect that
> -> new feature
> -> new standalone task
> -> new task on an existing feature which doesn't update the rest of the feature
>
> could all get merged directly onto the develop branch without any merge conflicts, since those cases are all entirely about new files.  Does that sound right to you?  If so, can we make that as a high-priority change, while also passing this off to the process reviewer?

(the GM, 2026-12-19, at about 22:15 EST)

The session's finding: a feature's tasks are lines of shared files today, and this spec gave a file of its own to standalone tasks alone; their words take both kinds as one file each.

## 2026-12-19: each feature's tasks in its tasks/ subdirectory; the directory's name

> And yeah, tasks within a feature should also have their own files, e.g. within a specs/501-example-feature/tasks/ subdirectory since each feature should get a tasks/ subdirectory.
>
> I'm ambivalent about whether feature directory names should just be numbers or if they should keep their short textual description of the feature.  What do you think?

(the GM, 2026-12-19, at about 22:25 EST) The session's answer: keep the short description, as FR-008 already has it; a tool finds a feature by its number alone, so the words are for whoever reads a listing or a diff.

## 2026-12-22: the move's hold is lifted, and its four gaps are settled first

(the GM, 2026-12-22, about 12:15Z, signing off 495's question lists, whose page suggested settling the four gaps before the move)

> For 495, my only remaining piece of feedback is that I would like to rename "When work resists" which I find to be unclear.  We should call it "Repeated failure to achieve a goal".  With that rename I approve it to move forward.

The move (T13) was held until he had reviewed the types of work (495 T43); he has. The four gaps the Changeover questions showed
(specs/495-task-procedures-by-kind-3/question-lists/changeover.md) are settled by a task of their own before it.

## 2026-12-25: a filing does not kick off tests at the promotion

> Oh, yeah. Also what does it mean filings promoting since 11:57 in my status line? Like, it says testing. Does that mean that when we file new tasks, that that kicks off the compiler to run tests as part of the promotion? Surely that shouldn't be a thing that we do. We should add that to the promotion cleanup feature as a really high priority thing to fix, like maybe the first thing that we fix.

(the GM, 2026-12-25, at about 12:00 PM ET; copied from feature 525's request, whose first item this is; built as standalone task S1524)

## 2026-12-25: closed features may stay in the old format

12:57 PM ET, on the old task lists still standing in features:

> I actually don't care that much about the the old closed features or anything like that. The closed ones if those stay in the old format, I don't care. I mean, whatever, whatever's easier is fine, 'cause legacy stuff doesn't... honestly probably shouldn't be updated every time we make a change, 'cause that's a little crazy. And if that means that we can't use all of our tools for all time to look at all features, that's okay, 'cause we can look at old features by hand in the cases where we absolutely need to. And whatever. I don't think that that'll be a big deal either way.

## 2026-12-25, 9:27 PM Eastern: close these features out first

> Ok, looking at open features:
> 459 looks invalid - should that still even exist? I don't think we want more than one orchestrator, ever
> 496 looks done - we got rid of spec kit, didn't we?  What's even left?
> same for 498 and 503 - I thought those were done or close to it.
>
> I'd like to prioritize closing out those features, since every open feature represents some amount of cognitive overhead for me to keep track of.  Any reason we can't finish their work soon?  Like witin the next hour or two?

## 2026-12-25, 9:27 PM Eastern: close these features out first

> Ok, looking at open features:
> 459 looks invalid - should that still even exist? I don't think we want more than one orchestrator, ever
> 496 looks done - we got rid of spec kit, didn't we?  What's even left?
> same for 498 and 503 - I thought those were done or close to it.
>
> I'd like to prioritize closing out those features, since every open feature represents some amount of cognitive overhead for me to keep track of.  Any reason we can't finish their work soon?  Like witin the next hour or two?
