An amendment is several agents' work, and each handover used to cost something: a turn of the session, a re-reading of the whole feature,
a widened ask or a stop for a ruling nobody needed. The cycle holds the handovers in one place.

- `one_agent_runs_loop`: the loop's turns stay out of the context the GM talks to; its runner reads each verdict and aligns the task line.
  - A new feature's first spec is in it because the session's own write of any spec or plan is refused, so a first one needs the same
    drafter. A first plan is written by that drafter too; no source says whether it owes a cycle.
- `request_frozen`: frozen at the cycle's start, drafter and reviewer read one text, and only committed words count.
  - The diff leaves the request out only where the prompt carries the key: a round sent by hand still shows the request's changes.
  - What the freeze alone saves is not known: the drafter was first kept across rounds in the same days.
- `one_drafter_kept`: a fresh drafter reads the request, the spec and the plan again. Its later round took a median 4.1 minutes over 45
  rounds, and of the 27 that edited with the edit tools about half the time passed before the first edit.
  - The 45 minutes is the cycle's one ceiling for any reply, a GUESS set past the longest check a reviewer runs and not for a drafter,
    whose later round is far shorter. The wait prints how many minutes the agent's transcript has stood unchanged; at 45 the agent is
    taken to have ended with no reply.
  - A draft the session wrote has no drafter to resume: in the cycles where that happened, its first verdict went to a fresh one.
  - The reviewer is not resumed because the guard sends a later round to another agent.
- `earlier_reply_skipped`: the resumed agent's transcript still ends in its last reply until the message lands, up to 19.3 s after it is
  sent, and that old reply would be saved as the new one. The figure is the longest of 130 resumes, median 0.2 s
  (`docs/process/audits/review-cycle-agents.md`).
  - It is safe for the drafter, whose every report names a new commit. An agent that truly answers the same words twice would be waited on
    for good; a task is open on it.
- `open_items_ruled_in_round`: a stop costs a fresh dispatch, and a ruling that only restates the record needs no session. What the GM's
  words leave open is not a reviewer's to decide. A hook's notice is no open item: the drafter acts on it.
- `plan_review_inside`: FAITHFUL judges the amendment against the request and records nothing of the plan's blocks. The plan gate refuses
  a batch whose changed blocks have no CLEAR.
  - The lint's findings are of wording, which the drafter can mend with its context still at hand; a stop for one costs a fresh dispatch.
    Once, because a refusal that outlives its mending is not one of wording.
- `draft_sized_to_ask`: a long draft is slow because of what is read for it, not because of its writing: one first spec took 11.6 minutes,
  10.5 of them before a word was written. What was traced through the code is traced again by the task's builder, who opens the spec in
  about one run of four and their own plan section in nearly all.
  - The size is the sign the drafter can see of having gone too far. A cap in tooling would invite a cut to the byte, as the general bar
    for a document did: the slow feature's two files both stood within 100 bytes of it.
- `plan_drafted_beside_review`: a review seldom changes what the plan rests on, so the drafter need not stand idle through it.
  - The scratch file is there because a later round's reviewer is given every change in the feature's directory, and would read the plan
    as part of the spec's change.
  - The verdict waits until the draft is reported, so that one agent is never told two things at once.
