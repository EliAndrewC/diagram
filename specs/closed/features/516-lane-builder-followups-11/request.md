# Request: lane and builder follow-ups, eleventh feature - 511's overflow

511 reached 99 task ids by 2026-12-23, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for this feature, and none are copied here. Those it rests on stand where they were recorded:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, his words of 2026-12-18 as
  `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` quotes them;
- on the work itself, `specs/511-lane-builder-followups-10/request.md` and the requests it names.

That 516 is the feature taking 511's overflow is the session's choice (its dispatch of 2026-12-23), not his words.

<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->

Load this file when: you need feature 516's request - the GM's words verbatim, the request and every amendment - or are sent to one of its sections. Past the md-size bar (20000 bytes) its dated sections moved, whole and in order, to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his writing: never edit one.

- `request/01-2026-12-23-a-hand-in-confirms-it-does.md` (17909 bytes)
  - 2026-12-23: a hand-in confirms, it does not test or compile again (T01)
  - 2026-12-23: a step added to every builder for a fault seen once; the checklist it must pass (RN-242)
  - 2026-12-23: are plan reviews in builders worth it, and blocking against parallel time in every report and checklist (RN-243)
  - 2026-12-23: the plan review beside the work
  - 2026-12-23: replaying the changes a bug slipped through, to try a review's prompts (RN-244)
  - 2026-12-23: small fixes must be quick enough to make, and small representative tasks test that (RN-245)
- `request/02-2026-12-23-filed-against-closed-is-not.md` (2933 bytes)
  - 2026-12-23: filed against closed is not the measure; follow-up work per task worked is (RN-246)

<!-- the index ends here: a section below it was added since the last split and follows every part -->

## 2026-12-23: small, easy fixes are expedited, by size and never by what they affect; whether that becomes a documented procedure (RN-248)

> Okay. And I really want to fix the critical stuff like this that is blocking us from moving forward on everything as quickly as
> possible. So which of these things are we able to, I don't know, push directly to staging or even push directly to develop in order
> to get rid of these, like, dumb bugs that are literally adding hours onto how long it is taking us to do anything?

> I don't understand why changing how promotion runs its tests is a reason to not rush something. I understand why it's a reason to
> carefully watch the next promotion after we make the change, but I would think that the reason to not expedite something is because
> it's such a big change in terms of, like, lines of code and things of that nature that, like, it just requires a builder in order to
> do all of the testing in order to make sure we didn't break something. But the fact that something changes how promotion runs its
> tests doesn't seem like a good enough reason to not do it in an expedited way. Now, the same thing is true for 5.11 task 22, which,
> if you're saying the reason to not expedite is because it touches these three things all at once, and therefore is enough changes
> that we would be highly at risk of something breaking if we don't do it through a builder, that's fine. But if you're just saying
> that it's a small tweak with a big impact, then that is a reason to expedite, not a reason to hold off expediting. Now, the slow
> test tasks in 4.91 is a great example of something that definitely needs a builder, because you have to rewrite dozens of tests.

> Awesome. Thank you for that. And I guess this means that you have correctly intuited that at least for the rest of today, I do want
> you to continue to expedite fixes like this that are small and easy. And obviously, in the long run, we want to make our builders so
> efficient that there's no reason to expedite a fix because the builders are already just kind of doing the correct thing. But I
> don't know, maybe there would be reasons to have that as a documented process or something. So, maybe you could pass this off to the
> process reviewer notes. Thank you.
