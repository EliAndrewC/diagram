## The tooling rewrites a later round's dispatch (2026-09-14, 249 research R1, R3 and R4)

- **Weighed**: how a round after the first is kept to what changed, when the reviewer's contract already asked for it and the two
  rounds of one amendment read everything all the same.
- **Rejected**: a fourth copy of the instruction, since the contract had the rule and the dispatches asked for more than it; a commit as
  the diff's base, since a round's fixes may share one commit, span several or stand uncommitted; and the bare words "plan" and
  "exception" as the marks of the other two reviews, since correct prompts of a spec round use them.
- **Taken**: `later_round_rewritten`, `changes_read_alone`, `verdict_recovered`, `snapshot_base`, `mode_told_apart` and
  `full_read_escapes`, on the GM's words in 249's request of that day. The reasons are in why.md. Answers RN-187 with `changes_read_alone`.
- **Reopens**: a round given the diff that misses a contradiction the change made, in a passage no grep of its ids and terms reaches.

## A later round goes to a narrower agent (2026-09-19, 251 research R4)

- **Weighed**: the later round run by the whole contract of `spec-fidelity`, against a twin that holds the later round alone.
- **Rejected**: the instruction prepended with the agent's type left as it was. It was the fallback had the harness not honored a
  changed type, and a probe showed that it does.
- **Taken**: `routed_to_verify`.
- **Reopens**: a harness version that ignores a type a hook changes.

## A first reading that never happened is no round (2026-09-27, 266 T13)

- **Weighed**: a round the reviewer returned NOT-REVIEWABLE counted as the first, against its next dispatch taken as a first reading.
- **Taken**: `pass_restarted`, its part on NOT-REVIEWABLE: the next dispatch is a first reading.
- **Reopens**: a spec returned NOT-REVIEWABLE again and again, its rounds never counted.

## The prompt's own `MODE` line decides (2026-09-30, 295 research R2)

- **Weighed**: how an exception check that opened "MODE: a proposed EXCEPTION" was taken for a spec round. No mark matched it, and what
  no mark decides is a spec round. The later-round agent declined it, and it was sent again with the escape.
- **Taken**: `mode_told_apart` reads the line opening `MODE` after `MODE 2` and `MODE 3` and before the heading forms.
- **Reopens**: a spec round whose own line opening `MODE` names a plan or an exception, passed without its diff.

## The arbiter's closing ruling ends a pass (2026-10-10, 379 T09, commit 8f0f1878f8)

- **Weighed**: a pass that the arbiter's `accept` or `process-fault` closed taking no more rounds, its next dispatch refused, against that
  dispatch opening a new pass.
- **Rejected**: the refused dispatch, since the amended spec could never be reviewed.
- **Taken**: `pass_restarted`, its part on the arbiter's `accept` and `process-fault`. The reason is in why.md.
- **Reopens**: an amendment refused its first review because the arbiter closed the pass before it.

## A full reading after an accepted pass opens a new one (2026-10-10, commit 8a53fbf003)

- **Weighed**: a `REVIEW_ROUND_OK` reading that keeps the round's number, against one that starts again after an accepted pass. 379's
  third amendment had its first round counted as the finished pass's fourth.
- **Taken**: `full_read_escapes` opens a new pass where the last one was accepted, and keeps the number otherwise.
- **Reopens**: an amendment's first reading counted on the pass before it.

## The rounds are the checkout's, not the work tree's (2026-11-27, 451 T441)

- **Weighed**: state joined onto the `.git` of the tree the session stands in, against the common git directory of its checkout. A
  linked work tree's `.git` is a file, so there the state was lost.
- **Taken**: `snapshot_base` keeps the snapshot and the round in the common git directory.
- **Reopens**: one feature reviewed in two work trees at once, each round's diff showing the other's changes.

## The previous verdict is a reviewer's (2026-12-13, 477 T431)

- **Weighed**: the newest transcript that names the feature, against the newest one of a reviewer. A plan's round 2 was rewritten as a
  spec verify round with the spec's FAITHFUL as its previous verdict, called round 1 of a new pass and returned unreviewed, about 3.5
  minutes lost. In the first spec's rounds 2 and 3 the review cycle's own reply was read as the verdict (477 T432).
- **Taken**: `verdict_recovered` passes over a transcript whose agent type is another's.
- **Reopens**: a third reviewer type that judges specs, its verdicts passed over.

## A round is spent when its dispatch goes (2026-12-15, 477 T566)

- **Weighed**: the round written at the guard's own decision. An amendment allowed one more round had it used up by a dispatch that
  another guard refused, and the next try was held as a round later.
- **Rejected**: counting at the reviewer's start, the task line's other option, since that event carries no prompt and would need a
  pending record to match (477 T566's plan section, `specs/477-lane-builder-followups/archive/plan-done/403-T566-T566.md`).
- **Taken**: `spent_when_sent`, the write applied once every guard has passed the call.
- **Reopens**: a dispatch every guard passed that starts no reviewer, its round spent.

## A close the session records ends the pass (2026-12-15, 477 T581)

- **Weighed**: a pass ended only by the reviewer's word or the arbiter's closing ruling, against one also ended by the session's recorded
  close. An amendment had closed FAITHFUL on a ruling to continue, and the next amendment's first review was refused as round 8.
- **Taken**: `pass_restarted` counts such a close where a ruling on the pass backs it. The dated spec parts are read too, there and in
  `verdict_recovered`.
- **Reopens**: a pass ended by a recorded close whose ruling did not direct it.

## The later round's own rules alone (2026-12-24, 523 T07)

- **Weighed**: the guard-table rows this decision held whole, against the rules of a later round alone.
- **Rejected**: the rest of those rows. The search for old values is `STALE_TERMS_SEARCHED`'s, the round caps are
  `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s, the waiter's log is `FINISHED_RUN_REPORTED`'s, the resumed headless session is
  `HEADLESS_SESSION_RESUMED`'s and the periodic report is `NO_POLLING`'s. The request frozen at a review cycle's start, whose files the
  guard leaves out of the diff, has no decision yet: 492 T26 rules where it goes.
- **Taken**: the nine rules of the card. Files the snapshot does not hold are missing from the diff unsaid: a fault of the code, filed as
  523 T91, not a limit of the rule. That `REVIEW_ROUND_OK` also skips the two other holds is another, filed as 523 T93.
- **Measurements**: the first run of its self-assessment, and two older ones kept for the frozen request.
  - `measurements/results/2026-12-24T12-32-31Z/` - since 2026-11-24, 183 rounds rewritten and 21 full-reading escapes, 0 of them in the
    span of the last 50 landed tasks. 11 of the 21 were for a document no round had read, such as a feature's first plan, and none for
    the restructured spec the escape is meant for.
- **Reopens**: the trigger of `ident.json`: the escapes growing common, most of them for new documents that the feature's snapshot makes
  into later rounds.

## A changed file the snapshot does not hold is named (2026-12-26, S1376)

- **Weighed**: how a reviewer learns of a changed file of a kind or size the snapshot leaves out. On 2026-12-24, 638 tracked files under
  `specs/` were of other kinds, and a round whose only change was to one of them was told that nothing had changed.
- **Rejected**: every file held whole, since logs and data tables would fill the diff the reviewer reads; and the times of the files
  compared, since the work trees that share a snapshot write their files at different times.
- **Taken**: `unheld_named`, a digest of each such file kept beside the snapshot and its path given after the diff.
- **Reopens**: a later round whose list of such files is so long that the reviewer passes over the one that mattered.

## A full reading meets the search and the cap (2026-12-26, S1377, S1465)

- **Weighed**: the escape answered before the two other holds, its round keeping its number, against one that opens the rewrite alone. No
  reason for the first was recorded, and any number of full readings could pass after round five.
- **Rejected**: the cap asked with the round not counted: one ruling to continue would then let every later full reading through.
- **Taken**: `full_read_escapes` - a full reading takes the next number, is searched, and is held at the cap. `STALE_TERMS_OK` and
  `ARBITER_OK` open those two, beside `REVIEW_ROUND_OK` in the same prompt.
- **Reopens**: a first reading of a new document, such as a feature's first plan, held at the cap for the rounds its spec took.

## A plan review sent to the twin goes to the reader (2026-12-27, S2157)

- **Weighed**: a further attempt after 295 and 477 T431, not enough because they settled which dispatch is a spec round and never looked at
  the agent its sender named. A plan review sent to `spec-fidelity-verify` was let start: from 2026-12-23 to 2026-12-26 23 were, and each came
  back with no verdict, the review still owed.
- **Rejected**: a refusal, since the right agent is known and nothing is left for the sender to decide; and first readings of a spec sent on
  too, since none was sent to the twin in the 24,200 agent transcripts kept, and a round with no snapshot is the twin's by `snapshot_base`.
- **Taken**: `mode_told_apart` - a plan review or an exception check sent to the twin is sent to `spec-fidelity`, its prompt unchanged. A
  reply that opens by giving no verdict is not taken for the previous round's.
- **Reopens**: a dispatch sent on to `spec-fidelity` that was the twin's to judge.
