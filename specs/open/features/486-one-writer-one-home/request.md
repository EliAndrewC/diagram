# 486 - one writer, one home, one flow test

<!-- SOURCE: GM NOTES -->

Filed 2026-12-13 from the root-cause analysis of 477's follow-up defects (477#4, 477#5). **Not to be worked yet**: the GM wants to
talk more before it starts.

## The proposal the GM approved (477#5)

1. All state - ticks, archive moves, ledger rows, gm-review rows - is a commit filed onto staging through the normal hand-in
   route; a task's tick travels inside its own hand-in, so an eject reverts work and tick together; promotion and landing write
   nothing of their own.
2. The rules behind the fan-out (who dispatches, whether a task is done, which tree a builder owns) each get one code home every
   caller uses, cited by its ident, so its refs.json lists its readers.
3. A builder's plan names the components that read what it changes and adds one test through a real caller; a lane-simulation
   fixture (a scratch repository with staging, develop and main) that any lane change extends.

The measurements behind it (2026-12-13): 112 tooling tasks filed since 2026-12-12 - 34 missing test, 31 seam, 19 other, 10
pre-existing, 8 shared state, 5 hand intervention, 5 duplicate; median 1 follow-up per parent, 477 T416 alone 10 direct and 25
transitive; TASK_TICK_BRANCH cited by 6 code files while 216 non-test gate source files carry tick code.

## The GM's words, 2026-12-13

> I mean, wouldn't that kind of pause just leave a bunch of known bugs in place?
>
> The only reason to pause would be to do a RCA on why we're filing 3-6 defects after many of these tasks.  Which does seem good, so let's do that.  Stop assigning new tasks to builders and let's talk about why this is happening while the in-progress stuff promotes and validates its way to main.

> Why is the same rule written in so many places?  I thought the whole point of our process decision system was to put that stuff in a single canoncal location with indexing to make this kind of problem no longer an issue.  Do we need to do the process decision writeup rollout prior to doing more work just to make this category of problem go away?
>
> And as for conflicts, it sounds like the act of ticking a box should go into the same landing queue onto the staging branch that everything else gets.  Not that it gets a builder, but that `make tick` puts something onto staging through the normal tooling that handles merges. Does that sound reasonable? And that seems like it should apply to **all** of the state.  This also seems like it would eliminate most of the hand surgery you're doing.  What other hand surgery are you doing aside from that?
>
> I understand that builders don't run all tests (they shouldn't!) but shouldn't their plan include some amount of "make sure this works with other pieces"?  Like, are the builders literally making changes and then saying "unit tests passed, so literally zero integration testing is **ever** required for me to call this done"?!?!

> Oh that's a great point.  A builder's commit that lands its work should include landing the tick that indicates the work was done.
>
> Yes please file that feature but don't work it yet, since I want to talk more before we kick that off.

> Our process decision rewriting involves creating a **lot** of new rule names though, doesn't it?  And then indexing the places where things are referenced?  Doesn't that speak to the "who dispatches a builder has no rule name" question?  Because it has no name today because we were describing rules within process decision writeups without giving those rules idents.  But soon they will all have them.  You're correct that the rollout doesn't currently have "find all of the places where a process decision is referenced and add rule references as well" but we could make it so that it does, since that should arguably be part of this.  And we can do a trial of that by going back and running that for the trial process decisions we've already rewritten.  And that does sound like what "name and cite the remaining rules" **actually** consists of, rather than a separate step or process.
>
> The main thing we might not have right now is deduplication across process decisions, i.e. we probably will end up with rules recorded across multiple process decisions which are actually just the same, and we need to decide what to do about that.  But that feels like part of our deduplication process we're on the hook for anyway.
>
> Of course, a few of our fixes sound absolutely crucial to make before starting **any** of this, since things like "changes land on staging along with the ticks saying that they were done" need to be fixed before our other work, since otherwise we'll keep getting stuck.

> Okay, please start on those crucial fixes now.

(2026-12-13. "Those crucial fixes", as the session listed them just before: (1) a task's tick and its archive move ride inside the
work's own hand-in, and promotion and landing write no task state of their own; (2) every other state write - ledger rows,
gm-review rows - goes through staging too; (3) a minimal flow test built alongside, its cases tonight's failures: hand-in,
promotion, landing, main merged back, eject; (4) a dead runner restarts itself.)

> I agree that tests and specs should be excluded.  What are "guides" in this context?

> Why do we have both the docs/process/ directory and the guard/guide/ directory?  That sounds redundant.  I mean, if there's an entire class of documentation where we're saying "This is what explains the implementation of our rules, but it never mentions the rule idents by name" then... what the heck is it even for?!?!

(2026-12-13. The session's answer, for the conversion phase: the `rust/*/guide/` file tables - 55 KB in rust/guard alone, 36 of
~170 rows naming an ident - are a third hand-written copy of each rule beside the decision and the module header; they retire as
each cluster converts, replaced by each decision's generated site list and a file index built from module headers;
`04-writing-a-guard.md` is instructions, so it moves to the procedures (485). Conversion runs one cluster at a time - serial within
a cluster, parallel across clusters sharing no code or rules - from a first-pass duplicate map; descriptive docs are excluded from
a rule's sites, while instructing docs (agent files, builder rules, skills) count as sites.)

> Okay, so it sounds like the next steps are:
> -> land the fixes we've identified as being needed before we proceed with any part of this roll-out
> -> apply fixes (by "fixes" I mean adding rule references where appropriate) of the first of the 5 converted items
> -> see whether that process worked as expected and make any adjustments before trying it on the next one
> -> repeat, continuing to add the rule references to the code and making sure the process is time and token efficient
> -> after we get through all 5 and/or are satisfied, proceed with the rest of the rule writeup
> -> eliminate the rust guard guides along the way and/or after this, whatever is appropriate
>
> Does that sound right?

> Sounds good.  The triage of the 45 paused run-list tasks seems good, since as you say many of them can be closed but then a few of them might be things we want to do before all of this.

(2026-12-13. The session's refinements he accepted: triage the paused run-list tasks against 486; GATE_PREFLIGHT_FIRST first,
PLAN_REVIEWED_BEFORE_TICK after 486 lands, NO_POLLING before COORDINATOR_KEPT_AWAKE; the citation step written into the
conversion procedure itself, each run recording minutes, tokens, missed sites and duplicates; a duplicate whose owner is unconverted
cited to the owner's ident and noted there; guide rows retired per cluster, the module-header file index built first.)

> Okay well definitely don't start the full rollout until I've had a chance to review the results of the first few trials on the first 1-5 reference process decisions we've already converted, since I want to make sure there are no gross inefficiencies before we proceed.

(2026-12-13. A GATE: the citation trials on the five converted decisions run; their results - minutes, tokens, missed sites,
duplicates, the procedure changes made - go to the GM; the rollout to the other decisions starts only on his go.)
