## 2026-10-10: a new feature needs the GM's quoted approval (377 T01 to T06)

- **Weighed**: the GM's request in `specs/377-feature-filing-needs-approval/request.md`, made over feature 376, which a session had
  filed on its own judgment: guidelines alone, a git pre-commit hook, or a hook in the session; and which feature is the first held.
- **Taken**: `approval_quoted` as a session hook, with `new_features_only` from 377, `form_at_push` behind it, `subject_judged` and
  `proposed_last` (377's D1, D2, FR-001 to FR-009). Reasons in `why.md`. His mid-turn messages count: the plan review found 73 in the
  last 40 transcripts, 41 of them in no other record.
- **Rejected**: guidelines alone, since a reminder is what had failed. A git pre-commit hook, which cannot
  read the transcript and would need installing in every clone. A start at 376, whose approval came after the fact and is no approval
  to file. An escape variable, since only his approval should pass.
- **Reopens**: refusals of work he had approved, over the last 50 landed tasks, reach 1 in 50 of them (a GUESS). The guard log names no
  task, so each such refusal in their span is taken as a task of its own, a bound from above.
- **Measurements**:
  - `2026-12-22T02-41-51Z`: the refusals kept in the guard log by day, and the specs from 377 on by the line they carry.

## 2026-10-10: a push that lands a feature open needs it too (377 T07 and T08, amendment 1)

- **Weighed**: whether reopening a closed feature needs approval, and where to ask: at the commit, or on what lands.
- **Taken**: `landed_open` and `hidden_task` (377's FR-011, FR-012, D9), the second comparing tasks by id: 17 closed features held
  leftover open boxes when it was planned.
- **Rejected**: asking at the commit that reopens, which would hold the path the GM prefers, a feature reopened, worked and closed again.
- **Reopens**: the GM asks to hear of a reopening that is closed again.

## 2026-10-10: a merge and a mention pass (commits b7755cea62 and 1708c4fe30, which no feature's task records)

- **Weighed**: two refusals of correct work: feature 370's merge that brought 377 in from main, and a plan reviewer's command whose JSON
  only named the push script. For the merge: ask approval again on the merging side, or count the other side as held. For the mention:
  match the script's name anywhere, or only a run of it.
- **Taken**: `new_features_only` counts what the merge's other side holds as held; `landed_open` asks for a run of the script.
- **Rejected**: asking again on the merging side, which refused 370's merge, correct work. The script's name matched anywhere,
  since it refused a command that only named the script.
- **Reopens**: a new feature is brought in unapproved through a merge.

## 2026-10-12: the GM review box is no hidden work (commit 2f7a529299, which no feature's task records)

- **Weighed**: the box `make accept` writes under a closed status, which refused feature 375's landing after its own accept row: hold it as any
  added task, or let it through.
- **Taken**: `hidden_task` lets that box alone through.
- **Rejected**: the box held as any added task, which refuses a landing whose acceptance is already recorded.
- **Reopens**: the box stops being tracked by `make gm-review`.

## 2026-10-17: a command that writes the line and stages it is told why it was refused (commit 34ec0b0d80)

- **Weighed**: a command that writes a `spec.md` and lands it in one go, judged before it runs; the round arbiter's fix on
  `hour:383@6`, as the commit names it.
- **Taken**: `approval_quoted` still judges the file as it stands, and its refusal says to write the line in a command of its own.
- **Reopens**: the same command is refused again in spite of the note.

## 2026-10-26: the standing words pass for a request gm-assistant filed (commit 00889718ab, for feature 428)

- **Weighed**: the GM's standing approval of 2026-10-18 (`specs/395-shrine-building-costs/request.md`), which the guidelines told a session
  to quote and the guard refused, since a session woken by the inbox holds no message of his: the standing words taken in any
  session, or only beside a request gm-assistant filed.
- **Taken**: `asked_is_approved` in the guard, for such a request alone.
- **Rejected**: the standing words taken in any session, since one he speaks to can quote him.
- **Reopens**: a feature he did not ask for passes on the standing words.

## 2026-12-06: closed is what the open list says (477 T04, T07, T10, T14 and T15)

- **Weighed**: a feature whose one open box is the GM review: open, or closed; and what to read when its close check owes something or
  gives no answer. T10 found the guard and the list disagreeing over 385 and 413.
- **Taken**: `landed_open` reads the list's own state, closed where the close check passes (T04, T07, T10) or cannot be asked (T14); its
  refusal there names removing the task or his approval (T15).
- **Rejected**: an unanswered close check read as owed, which let a task into a closed feature unapproved whenever the launcher timed out
  (T14). The advice to close the feature again, which a session cannot follow when the open box is the GM's (T15).
- **Reopens**: the guard and `make open-features` read one feature differently.

## 2026-12-18: an overflow feature needs no new approval (489 T53)

- **Weighed**: the GM's ruling of 2026-12-18 in 489's `request.md`, that a successor of a full feature needs no approval of its own.
  Features 492 to 495, claimed as successors, had four spec cycles refused at the commit, and 153 tasks waited about 4 hours for his answer.
- **Taken**: `overflow_line`, its evidence asked on both routes, the task move's and the cap's.
- **Rejected**: the task map as the only evidence, as the task's line had it: a feature split under the cap is no overflow by his words,
  and a successor claimed at the cap leaves its trace on the `**Successors**:` line alone.
- **Reopens**: the cap moves, or a successor's first spec is refused.
