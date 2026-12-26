# The GM's request (verbatim)

2026-11-26, in the session "Diagram backlog":

> Also, as for the first tier and the amount of parallelization, what we are doing seems very good for now, where we have only one session running. But I do want to be able to run multiple sessions in the future. I don't currently have any plans to do that right now or even probably today, but it is something that I want to be able to do. So I think our parallelization, whatever is optimal, is probably something that needs to have a system in place for handling multiple concurrent sessions, so that if the optimal number of simultaneous builders was 4, then the two sessions could coordinate about that in some kind of automated tooling-based way or whatever. This is something that probably can be its own spec kit feature that we don't worry about right now, because I think that we should be more focused on just kind of getting everything working to start with and then resuming our port eventually, since I don't have any need for multiple sessions between now and then. But I want to make sure that this is something that we are thinking about.

2026-11-26, later, on whether two sessions filing tasks in one feature would conflict:

> It sounds like this would only be a problem for multiple sessions if multiple sessions were working the same feature. And to be honest, I'm just not concerned about that because that is not an actual use case. every circumstance under which I would have multiple sessions running is one in which they would be working different features.

2026-11-27, after the orchestrator design (feature 461), on whether several sessions are still a core requirement:

<!-- SOURCE: GM NOTES -->
> Here's a related question for you then, which I guess is that I had previously identified being able to have multiple concurrent Claude Code sessions as like a core requirement for me. But as we move to this model, then should that even be a thing that I'm doing? Like, it is beginning to sound to me as if that's something that the industry is largely moving away from. And that if I wanted to do something in the diagram repo, that I would just do all of it a single Claude Code session. Does that sound right to you? I mean, obviously I will have the option of spinning up multiple Claude Code sessions, and I should understand the consequences of doing that. But as we design this, it does occur to me that there is a lot of benefit in just following whatever the best practices in the industry seem to be converging on. And if those best practices seem to largely suggest that I should just do everything out of one Claude Code session, because that session itself will be managing the workload between the background short-lived workers, then I am actually pretty happy to align on that. And this seems like an important thing to communicate, given that I had previously identified multiple sessions as a core requirement, whereas now I'm basically saying that I don't think it has to be.
<!-- END SOURCE -->

## 2026-12-25, 9:27 PM Eastern: close these features out first

> Ok, looking at open features:
> 459 looks invalid - should that still even exist? I don't think we want more than one orchestrator, ever
> 496 looks done - we got rid of spec kit, didn't we?  What's even left?
> same for 498 and 503 - I thought those were done or close to it.
>
> I'd like to prioritize closing out those features, since every open feature represents some amount of cognitive overhead for me to keep track of.  Any reason we can't finish their work soon?  Like witin the next hour or two?
