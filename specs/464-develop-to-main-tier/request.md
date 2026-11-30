# Feature 464 - the develop-to-main tier: the GM's words

## The GM, 2026-11-29: the next stage is the landing process, in a feature of its own

<!-- SOURCE: GM NOTES -->
> Okay, it sounds like there are more improvements, but we probably don't need to block on them before proceeding.  I think the next stage after T188 is the actual landing process?  Though should we move to a new feature to avoid our ever-growing files in the current feature which might eat tokens because of how large some of the files are getting?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> yes move to a new feature and then mechanically split up those large files, as we did for the previous task just in case a future session comes looking later, so we don't blow up their context windows
<!-- END SOURCE -->

The context (the session's words): feature 461 (the landing lane and its three branches) built the builder's tier and the
staging-to-develop correctness tier on 2026-11-28 and 29; the develop-to-main tier - 461 T138 (the snapshot batch), T139 (a red
under it), T140 (the staged setting's integrate repairs), T141 (make tier-counts), T142 (the switch and its documents) and T172
(the task review batched at that tier) - was not built, and the session moved staging into main by hand meanwhile. 461's files had
grown to plan-review.json 1.29 MB, plan-done.md 787 KB, plan.md 257 KB, tasks-done.md 137 KB, tasks.md 51 KB. Its decisions on what
runs at each tier are in 461's request.md, 2026-11-28 and 29 (his words there are this feature's too): lint, coverage, file length,
audit entries, the hook suites in full, the dependents' tests, the message check and the batched task review run at develop-to-main.

## The GM, 2026-11-29: build it overnight, then another dozen through the three tiers

<!-- SOURCE: GM NOTES -->
> Okay, after you finish with the new spec, are you able to proceed with implementing the landing stuff, and then tackling another dozen tasks with the new three-tiered system?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> sounds good, please proceed and I'll check on your progress in the morning
<!-- END SOURCE -->

## The GM, 2026-11-29 (afternoon): work until 461 and 464 are closed out, or the soft cap

<!-- SOURCE: GM NOTES -->
> Okay, I think we're efficient enough for you to proceed with not only doing the next dozen tasks.  Please continue working until those two features are closed out, or until you hit the soft cap, whichever comes first.
<!-- END SOURCE -->

## The GM, 2026-11-29 (evening): filing goes onto staging, the brief reads develop

<!-- SOURCE: GM NOTES -->
> Okay, so it sounds like you've designed a process where you must push to main to file a task.  Why?  Why not file tasks in develop?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> Sounds good, I agree with your proposal, so please do that.
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> please bypass the normall process for #16 - I don't want to wait so long for no good reason
<!-- END SOURCE -->

## The GM, 2026-11-29 (evening): the tools build from develop

<!-- SOURCE: GM NOTES -->
> I also think that tooling probably should come from develop - do we have a lot of examples of our tooling changes being bugged in significant ways that main would catch but develop would not?

> yes please make that change also in the way that bypasses our usual processes, i.e. expiditing it, sincethat willspeed everything else up too
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> please bypass the normall process for #16 - I don't want to wait so long for no good reason
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> I also think that tooling probably should come from develop - do we have a lot of examples of our tooling changes being bugged in significant ways that main would catch but develop would not?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> yes please make that change also in the way that bypasses our usual processes, i.e. expiditing it, sincethat willspeed everything else up too
<!-- END SOURCE -->

## The GM, 2026-11-29 (evening): the develop-to-main promotion's time, and its low-hanging fruit

<!-- SOURCE: GM NOTES -->
> Okay, can you show me some breakdowns of the time of our develop to main promotions?  I'm interested in whether there is any similar low-hanging fruit there, though I realize the develop to main promotion is still very much a work in progress,.
<!-- END SOURCE -->

The context (the session's words): the session had said it would favor landing over starting new work, because usage was at
89% (2026-11-29, about 23:58Z).

<!-- SOURCE: GM NOTES -->
> no, please DO just plow full steam ahead without worrying about usage
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> I'm still seeing a LOT of chatter in this session for stuff like
>
> > Agent "Build 462 T621: transcript one-pass scan" is waiting on its own background work · 33m 12s
>
> and also a lot of stuff about specs and such - I thought that was not a job for the main session anymore.  Is that not a change we've made yet?  Is that coming but not yet done?  Or done but not yet enforced by tooling?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> I have questions about this assertion:
>
> > Each fix tonight has uncovered more work. Since 20:00Z, 464 went from 9 open tasks to 26. Its defects are things like a runner bug, a lint error that hides others, or two fixes clashing. If that keeps up, the list shrinks slowly however fast the builders work.
>
> At what stage does this stuff get found?  Staging to develop, to develop to main?
>
> Either way, it sounds like you're saying that we're... what, filing a separate task for each issue found?  As opposed to a single builder tasked with "do everything necessary to reconcile these issues and land everything"?  Is that... good?  Like is that the best practice?  I certainly hope we're not doing something like "2 lint errors means 2 builders to fix them", and frankly if we find lint errors and then also a runner bug, then I'd expect those to all be fixed in the same task regardless, since putting up a task only for lint fixes when there are other things as well seems like a waste.  But maybe there's something I'm missing?  Like is this a best practice I'm not aware of?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> I still see a ton of chatter in this main session, even though it's supposed to be for orchestration, with most of the stuff I'm seeing happening in subagents.  Why is that?  Are there tasks which are meant to fix that which STILL haven't been worked?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> Okay, if you need me to restart the session then I can.  Though are you SURE subagent definitions are ONLY loaded then?  That implies you can't change a subagent mid-session even in situations where you edit a definition and then launch a new subagent with that definition.  That doesn't sound right to me, so please double check whether a session restart is actually necessary.
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> Hmm, so you're saying that compilation is now our bottleneck?  That's surprising since it hasn't been in the past.  And you're telling methat only 2 builders can compile at a time?  Even on a warm cache?  That's surprising to me - what is the resource limit we hit that limits us to only 2?  Are you sure we're capping it at the right number?
>
> As for filing new tasks or features, it sounds like we need a process change if it's possible to go 40 minutes with a task not being abloe to be  worked because  the develop branch is red!  Whether that's reading tasks from staging, or pushing them directly to develop or something else.
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> since linting is not normally something that builders do, why do 5 of those 6 tasks involve linting?  I understand a task might include it when it's a "fix what's blocking develop landing on main" task, but is that literally 5/6ths of our sample here?
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> wait wait, every time we do lintingin the builders itends up being a bad idea - I'm extremely skeptical of putting it back
<!-- END SOURCE -->

<!-- SOURCE: GM NOTES -->
> Okay, and if our only remaining tasks keeping one of these features open are long-running measurement tasks then I'd prefer the features to be closed and for those tasks to be moved into a new or different feature.
<!-- END SOURCE -->
