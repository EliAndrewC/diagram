# Request: lane and builder follow-ups, sixth feature - 494's overflow

494 reached its task cap on 2026-12-19; this feature takes what it can no longer file. The GM's words below are copied from 494's
`request.md`, where the session's earlier words of his on the cap stand too.

## 2026-12-19: a feature at its task cap is left open, not closed

On the session's plan to close 490 at its cap of 100 tasks and move its open tasks to 495:

> Hold on. When we reach a 100 task limit, I didn't think that we had to close the previous task. I thought that we just had to stop adding tasks to it and then open a new task in order to file the overflow features there. But it sounds like we actually close out the existing task. That seems unnecessarily complicated.

(the GM, 2026-12-19, at about 16:10Z)

> We did have a step where we manually closed out one very large feature that had over 700 tasks in it, but that was meant to be a one-time thing, not the general process going forward.

(the GM, 2026-12-19, minutes later)

Read by the session as: a full feature takes no more tasks, its successor takes the new ones, and it closes when its own tasks are done; nothing is moved. This takes the second of the two routes of his words of 2026-12-16 ("or by filing a new one and leaving the old one") as the ordinary one, in place of the close-out he then preferred.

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

## 2026-12-19: builders set aside that cannot compile

> I also have another question about ways of possibly increasing our throughput. And in the same way that we have, like, lanes set aside for quick compiles, I wonder whether it also makes sense to have, like, builders set aside that do not have, uh, like Rust cache, like Rust build caches, because they do not and in fact cannot compile anything. Because I know that that's like a type of task that exists, including, I think, our process decision rewrites, which do modify Rust code, but only in the comments and where we do not want to recompile them in the builders, right? And so I feel like if we had a couple of builders set aside that were for that category of task, then that would allow us to have higher throughput on tasks, because we are mostly right now, today, limiting our builders because of concerns about RAM and CPU that are almost entirely concerns driven by our Rust tooling, right? So tasks like our process decision trials and then the eventual process decision rewrites probably could use a separate pool of builders. I mean, it's probably not a huge pool. It's probably not like an extra six builders or whatever, but it might be more than one. So what do you think about that general idea? Because I think that some of what we are talking about with this new standalone task system would fall into that category, and some of it would not, because some of it actually does require updates to our tooling. But I expect that some of the tasks in that feature would be of this type, and it would be useful for those to not have to use the same pool of builders that our Rust work is using.
> 
>   I would also like for you to hand this off to our process reviewer notes, because I expect that the process reviewer will itself want to evaluate this kind of decision and the specific numbers involved.  But in the meantime, this seems like a relatively straightforward change that we could make that would have the potential to significantly increase our task throughput. What do you think?

(the GM, 2026-12-19, at about 17:45Z; copied from the session's transcript)

## 2026-12-19: the light builders in the status line (T07)

> For the extra builders for non-compiling tasks, can we represent it in the status line as e.g. `6 + 2doc / 6`?  That goes well with our existing conventions where we use `X <+ extra when applicable> / Y` as the convention.

(the GM, 2026-12-19, at about 18:10Z)

## 2026-12-19: the count of builders, and the light builders first (T07, T08)

> Right now I see `7 / 6 builders active` which looks wrong.  We should also prioritize these extra non-compiling builders since it sounds like it'll deliver a big speedup.

(the GM, 2026-12-19, at about 18:08Z)

## 2026-12-19: a shorter phrase in the status line (T08)

> While we're making status line changes `(finding the bad commit)` should be `(finding bad commit)` to save space

(the GM, 2026-12-19, at about 18:15Z)

## 2026-12-19: a conversion files the code work it exposes (T09)

> And should a conversion itself require real code work, or should the conversion that exposes deficiencies file that extra work as additional non-doc task(s)?

(the GM, 2026-12-19, at about 19:40Z) The session's answer: the second, as the conversion procedure's opening check already has it.

## 2026-12-19: whether a validation repair should come back to develop this way (RN-219)

> Also, just regarding that conflict, so I understand that we need to make fixes in order to have red tests and whatnot land on main during-- when we find fixes during validation. That makes sense to me. And I also understand that this has the potential to cause merge conflicts with the develop branch or with the staging branch or whatever. But does that imply that the way that we are doing this is fraught? Like, should we be submitting our change to the staging branch to be bisected onto it in the normal way at the same time that it merges onto main, and have that be the way that we move forward so that we don't block promotions? So, like, I guess promotions in that case would still be blocked for as long as the conflict exists. So would the git bisect, if we git bisected the changed code onto the staging branch and then promoted it, then would that promotion fix the merge conflict or prevent it from being a conflict any longer? Or is there a different thing that we should do? Or is what we're doing now really optimal? What is the best practice here? I ask because merge conflicts have been kind of a big deal for us, and then having our promotion be stuck seems bad, and therefore, I want to figure out whether or not the thing that we are doing is optimal. Because honestly, there's a version of this where we do make fixes onto main, or rather, we make our fixes when we find that there are failures and then rerun them on main, but then we don't merge them back into the develop branch right away, and then we submit them through the normal channels, and then they must matriculate through from our work tree to getting bisected onto staging and then promoted from staging to develop, at which point develop would no longer conflict with main. I don't know. I mean, I'm not actually proposing that. I'm just throwing out ideas, and this is the kind of thing that I would want the process reviewer to think about and even to research the best practices on. Like, what are other people doing for this kind of thing, you know? Like, what is Gas Town doing, and what is OpenAI doing, and what is kind of the emerging idiomatic approach for this kind of flow? So this would be a good thing to hand off to our process reviewer notes for later, but in the meantime, I'm just kind of curious what you think.

(the GM, 2026-12-19, at about 21:28 EST; "bisected onto staging" reads as put onto staging)

## 2026-12-19: quick checks before compiling, and a function too long is split up (T36, T37)

> When we fail on a function which is too long, then is that AFTER we compile? Shouldn't it be before, since that check is presumably very fast to run, and thus should come first?
>
> Also, you implied fixing it was a short edit.  When we have a function which is too long, shouldn't we split it up, rather than make a small edit to put it just barely under the limit?  Can we make that the new procedure?

(the GM, 2026-12-19, at about 21:45 EST)

## 2026-12-19: RN-219 looked at sooner (T42)

> For the merge conflict note you filed as RN-219 can you file something to look at that sooner, since it seems like a pretty big deal.

(the GM, 2026-12-19, at about 22:05 EST)

## 2026-12-19: new tasks straight onto develop (T45, RN-220)

> I know we've gone back and forth on new tasks going to staging vs going to develop.  I believe we changed them to go through staging to prevent merge conflicts, but now that all new tasks each get their own separate file, both for feature tasks and standalone tasks (if I remember correctly), I don't think that's an issue any longer.
>
> Updating an existing feature in some way other than adding a new task probably does need to go through staging, but I would expect that
> -> new feature
> -> new standalone task
> -> new task on an existing feature which doesn't update the rest of the feature
>
> could all get merged directly onto the develop branch without any merge conflicts, since those cases are all entirely about new files.  Does that sound right to you?  If so, can we make that as a high-priority change, while also passing this off to the process reviewer?

(the GM, 2026-12-19, at about 22:15 EST)

## 2026-12-19: short builds in the regular line, and one more build slot (T46, 494 T22)

> Yeah, figuring out why the short builds went to the regular line does seem good and like a super high-priority task.  And adding another build slot does seem good too, since these short builds also use less RAM so it should be okay to have an overall higher number of build slots, so please do that ASAP.

(the GM, 2026-12-19, at about 22:20 EST)

## 2026-12-19: why build slots at all (494 T22)

> Why fewer build slots than simultaneous compiler runs? Is that because a single build can invoke many simultaneous compiler calls?  And if that is what keeps us safe then why do build slots at all?!

(the GM, 2026-12-19, at about 22:27 EST)

## 2026-12-19: the batch's branch merged into staging at the fix (497#1, T48)

> yes please make that change you proposed to address our merge conflicts, thanks

(the GM, 2026-12-19, answering 497#1: merge a repaired batch into staging as soon as its fix is written)

## 2026-12-19: the slots evaluated against the compiler limit alone, overnight (494 T22)

> Please make sure you evaluate those questions around whether we need "build slots" at all, vs just using the compiler limits, with the ability to designate priority (short) compiles, etc.  That sounds like the key to unlock a major performance improvement, and if we run another 5 hour task overnight that should only be 50 minutes then that will be quite disappoiting.

(the GM, 2026-12-19, at about 23:06 EST)

## 2026-12-20, the morning: stop and start of each runner, tool builds, crates, quick builds (the GM)

> w.r.t. this: `I cost promotion about 23 minutes by restarting validation without checking that the same command also stops promotion.` - why does the same command that starts validation stop promotion and vice versa?!

(about 11:09Z; T86)

> Ok, so we need to make it so that tool builds can be skipped when a binary matching that code already exists.

> Okay, but it sounds like it will eliminate most tool rebuilds though, right? Because most of the time we're just rebuilding because our own workspace hasn't built the latest tooling yet.

(T90)

> We should prioritize the remaining crate splitting and the tool reuse, since those sound like really big levers.

(T92, T93, T90)

> And are we sure that our quick builds are no longer queued behind slow builds?

(T94)

> If 19% still waited longer than they ran, then do you think we need a 3rd compile reserved for quick builds?  And since quick builds use less RAM, is it possible we could add this without having to convert a general slot?  Basically increasing the max simulataneous compilers but only for quick compiles?

(T96)
