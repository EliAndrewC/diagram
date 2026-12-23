# Request: lane and builder follow-ups, eleventh feature - 511's overflow

511 reached 99 task ids by 2026-12-23, the most the cap allows; this feature takes what it can no longer file. No words of the GM's
were given for this feature, and none are copied here. Those it rests on stand where they were recorded:

- on a feature at its task cap, 501's part `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`,
  "2026-12-19: a feature at its task cap is left open, not closed";
- on an overflow feature needing no new approval of his, his words of 2026-12-18 as
  `rust/guard/shared/hooks/src/guards/feature_approval_hooks/overflow.rs` quotes them;
- on the work itself, `specs/511-lane-builder-followups-10/request.md` and the requests it names.

That 516 is the feature taking 511's overflow is the session's choice (its dispatch of 2026-12-23), not his words.

## 2026-12-23: a hand-in confirms, it does not test or compile again (T01)

Also: reusing what the builder has already compiled should CERTAINLY be the solution, right?  Like in general I thought the idea was we *never* recompile or retest our tooling unless there's a strong reason. And certainly not at builder hand-in.  I mean, I'munclear why any testing is happening at hand-in at all.  If the hand-in is being kicked off then shouldn't that mean that the testing already happened?!  So shouldn't we merely be confirming that it did and quickly rejecting the hand-in if it wasn't run, or something?
