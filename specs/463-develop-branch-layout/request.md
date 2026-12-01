# The request - the GM's words, 2026-11-28

## His question (2026-11-28, afternoon)

<!-- SOURCE: GM NOTES -->
> Where did we end up on the things like the name of the clone and such? Are we still naming our clones for the name of the session, or did we move away from that and are using like a more standard thing like develop as the name of the develop branch before things go back into main or whatnot?
<!-- END SOURCE -->

## What he meant by it (2026-11-28, afternoon)

<!-- SOURCE: GM NOTES -->
> It wasn't that it was a decision that was made, but it was something that I had asked a while back in the session, which may well have fallen out of your context window. And what I had basically said was that having many different clones is no longer really necessary because the presumption is that we only run one session at a time in this container. And so the question was kind of whether we needed to still have the convention of needing the session to be named something in particular and then having the clone name match that, or whether it made sense to basically just take the exact process that we are using, which would not change. Either way, because it's fundamentally the same process whether we're talking about branches or clones or what those clones are named, and then kind of do a slightly more standardized thing. So that more standardized thing, because we're using a different work tree for every builder, might be that we still have a clone, and that the clone is just named develop and is on the develop branch. Or it could be that maybe we don't even need a clone, because conceptually what we're doing is using a clone, which could just be the main checkout, and then using work trees off of that main checkout, and then having builders land their work into the develop branch, and then have the develop branch perform the second tier of landing to go into main. To be clear, this was not a decision that I was making, but rather more of a question about whether this would be a more standard way to implement what we're talking about, just to make it a little bit less weird, because the idea of a named clone whose name is based on the name of the session is kind of just a weird historical artifact of how we got here as like a legacy thing. And so I don't particularly object to it. Like, I don't think it's a thing that is going to hurt us or whatever, but to the extent that I might point other people at this repository, or even point one of my day job Claude Code sessions at this repository in order to mine it for ideas for how we might improve our processes in my workplace, then it is somewhat helpful to be doing things in a more standardized and idiomatic way, rather than doing them in a one-off way that kind of doesn't even really serve a purpose in this repo any longer. So that was the context for my question, which I think I threw out at some point yesterday, but then never really followed up on. So it might be that this was already answered, and then I didn't notice the answer, and then it fell out of your context window. But tell me what you think about this.
<!-- END SOURCE -->

## His go-ahead to file it (2026-11-28, afternoon)

<!-- SOURCE: GM NOTES -->
> Okay, that sounds good. I agree that it should not happen in the middle of today's fixes. So can you file a completely separate feature for it? And then when we are in a good spot to start doing new features, then I can maybe have you work on that perhaps after you're done with the orchestration, and then while we talk about the process reviewer? I mean, don't actually start on it until I tell you to, but just like file the feature now, and then it will be there for whenever it is appropriate. And then you can continue focusing on the orchestrator feature as your highest priority, and then once that is in a good spot, we will talk about next steps. Thanks.
<!-- END SOURCE -->

## What the session had answered between the second and third (its words, not his)

The session-named clone is a leftover of the September ruling for several sessions at once. A rename alone is cosmetic. A `develop`
branch as the integration point is worth more: a builder hands in by merging into `develop` after its own crate checks and meets a
conflict there, while it still has the context; the full gate checks the tip of `develop` periodically; a red gate is fixed forward
with one fix-up and `main` fast-forwards - his "6 tasks landed, so let's fix all the coverage issues all at once" (461's request,
2026-11-28). Its costs: a bad change on `develop` blocks what is behind it until fixed, and the guards and scripts that assume
today's shape migrate. The layout it preferred: `/diagram` stays the clean `main` checkout (the host reads rendered maps from it),
one worktree named `develop` on the `develop` branch is the coordinator's workspace, builder worktrees come off `develop` with
ordinary task branches in place of the private done refs. It proposed measuring first, as a trial against the fixed lane, before
461 T120 (the batch fix-up) is built: throughput (changes reaching `main` an hour), recovery time from a red gate, conflicts met by
a builder at hand-in against those returned by the lane as repairs, and tokens a landed change - `develop` winning where it does at
least as well on throughput and tokens and clearly better on recovery and conflicts, without a stuck tip holding work longer than
the lane's ejections do.

## His question on the builders' base (2026-11-28, later that afternoon)

<!-- SOURCE: GM NOTES -->
> Actually, I do have one more process question, which I have just realized relates to this. What exactly are our builder work trees branching off of? Are they branching off of main, or are they branching off of the staging branch, which we will eventually call develop, but which currently I think is just named for the Claude Code session that we are in? because that affects how much it even matters that the landing takes a while to land on main. And I can see arguments for and against branching off of main, which I imagine is probably the best practice, and that's why we are probably doing it, but this is the kind of thing that I didn't want happen without us thinking about whether we are following the idiomatic best practices and choosing something deliberately. And this is the kind of decision that is able to be measured by metrics, but which itself is not an actual metric itself. And therefore, I would still want the process reviewer to be able to review and consider and maybe even tweak and measure if we ever found ourselves in a situation where that made sense.
<!-- END SOURCE -->

What the session answered (its words): off `origin/main` since feature 461's phase 2 (`HAND_IN_BASE`, a knob; phase 1 used the
clone's HEAD, which held the staged work), a hand-in re-applied onto `origin/main` as it then stands; chosen for the merge queue's
rule of testing "the tip of the branch exactly as it is going to be merged", the lane's tip priced and rejected because "a hand-in
would build on work the lane may yet eject" (461 plan D3). Its cost, unweighed there: work finished and not landed is invisible to
other builders - 461 T124 could not be briefed until T122 landed, and six conflicts that day met only at the lane.

## The GM, 2026-11-28 (evening): do all of it now - the layout with the three branches

<!-- SOURCE: GM NOTES -->
> I also have one other question about the design. which is basically whether we are now even going to be working out of a clone of our main checkout, or if we are simply just going to be working out of our main checkout, and that all of the work trees are created off of that. I assume that that is what we will be doing, just since that sounds more standard, but I wanted to sanity check my understanding.
<!-- END SOURCE -->

(The second paragraph of his message, whole; its first paragraph asked how long each of the three tiers takes.)

<!-- SOURCE: GM NOTES -->
> Yeah, I think that having all of that happen as part of this build rather than later makes sense. I had asked for it as a separate feature back when we weren't going to be doing any of this. But since we're doing it now, we might as well just do all of it now, right?
<!-- END SOURCE -->

What the session had said between them (its words): under the design as then written (461 T126, D16) `staging` and `develop` were
local branches of the session's clone, not on GitHub, and the layout was feature 463's, not started; an outside reader would not
see the branches. It first offered to fold that in, withdrew the offer on the escalation check's ruling (his "don't actually start
on it until I tell you to" stood), and he then said the words above.

## The GM's request (2026-12-01)

The GM, 2026-12-01, choosing the shakedown's next work (verbatim):

> Yeah, let's definitely do the develop branch layout, with the ten open bug fixes interleaved beside it.

And, the same day, on its priority and on feature size:

> So for example, I would expect that you might need to give priority to the develop branch refactor just because there might be challenges to having literally anything else worked while that is in progress. And I do think that that one is a higher priority than the rest

> I worry that that is too many tasks for a single feature. because I think that we can run into issues when features grow too large.
