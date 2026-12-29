## A quiz of the files, by a blind reader (2026-12-11, 483 T16; 483 D14)

- **Weighed**: how to test whether a terse `history.md` teaches a later session what it needs; where the key comes from; which controls to
  run, against the cost the GM asked about (483 request.md).
- **Rejected**: a key written from `history.md`: it would measure the file against itself.
- **Rejected**: choosing the writer's sources by the decision's name alone: its early tasks were decided before it had one (483 T16's
  plan section, from its plan review).
- **Rejected**: the full-source control on every decision, for its cost.
- **Taken**: `key_from_sources`, `readers_see_files_alone`, the three grades of `graded_on_key_alone` with no bar yet, and a rerun only when
  `history.md` changes.
- **Reopens**: a question whose key its source does not settle.

## The whole decision quizzed, and a bar (2026-12-12, 483 T30; 483 D15, 483 request.md)

- **Weighed**: a quiz of the history alone, or of the rules too; every answer right, or none confidently wrong; which readers a rerun uses.
- **Rejected**: the history alone: the GM's aim is that neither the decision nor its rules be misunderstood.
- **Rejected**: every answer right: the GM named either bar, and the lower is the simpler route.
- **Rejected**: every control on each rerun, for the cost.
- **Taken**: a floor of 2 in 5 scenarios, under which a set is refused: 483 T30's plan section reads D15's "about half" as a floor, a
  GUESS. It does not say whether the instruction alone was weighed against a refusal.
- **Taken**: `half_scenarios`, the bar of `graded_on_key_alone`, and `rerun_on_change` widened from `history.md` to every file of the decision
  and its questions.
- **Reopens**: a rule misread by a session though its decision's last run passed.

## The agents typed (2026-12-12, 483 T18)

- **Weighed**: general-purpose agents, or types of their own; one reader type or one for each reader.
- **Rejected**: search tools for the readers: a blind reader could look up the key (483 T18's plan section).
- **Rejected**: a type for each reader: the bundle already says what its reader may read (`.claude/agents/decision-quiz-reader.md`,
  written by 483 T18).
- **Taken**: the two tools of `readers_see_files_alone`, one reader type for all three.
- **Reopens**: a reader or grader that reports it lacked a tool.

## The writer's blindness checked, not trusted (2026-12-13, 483 T41, 483 T57, 483 T58)

- **Weighed**: the writer's orders alone, or a look at what it read; a draft with no transcript passed or refused.
- **Rejected**: the orders alone: both writers of the pilot's questions had seen its card, one by printing it, one by a read of
  `refs.json` that attached it, so the runs graded on those questions were no evidence, and the questions were retired (commit
  2c1ece643d, 483 T57).
- **Rejected**: passing a draft with no transcript: nothing vouches for it, so its set is unchecked (483 T58's plan section, which
  chose the refusal; the task line leaves it open).
- **Taken**: `writer_saw_no_file`, and a copy of `refs.json` for the writer.
- **Reopens**: a writer found to have seen the decision's files by a way the transcript check does not read.

## No longer part of a conversion (2026-12-16, 485 T130; 485 D7)

- **Weighed**: the quiz at every conversion's close-out, on a sample of them, or at none.
- **Rejected**: every close-out, or a sample: the GM did not expect to need it further (485 request.md); it was 8.7% of five close-outs' cost.
- **Taken**: `run_by_hand`. That the command stays for a hand run is the task's choice, not the GM's.
- **Reopens**: the GM's word, or a converted decision found misunderstood by a session that had read its files.

## An ident of its own (2026-12-25, 528 T14)

- **Weighed**: which decision owns the quiz: `REVIEWER_CALIBRATION`, `CHECK_PROVEN_TO_FIRE`, `DECISION_RECORDED_WHERE_MADE`,
  `PLAN_REVIEWED_BEFORE_TICK`, or an ident of its own.
- **Rejected**: `REVIEWER_CALIBRATION`: it measures how harsh a reviewer is, and a quiz measures what a decision's files convey.
- **Rejected**: `CHECK_PROVEN_TO_FIRE`: it asks whether a check works; nothing in it would be weighed again if the quiz changed.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: it says that a decision is written down and where, not whether what is written is understood.
- **Rejected**: `PLAN_REVIEWED_BEFORE_TICK`: it holds what a close-out must show before a tick, and a quiz is no longer among that.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-25-00Z/` - 23 runs over 10 decisions from 2026-12-12 to 2026-12-16: 17 passed, 5 failed, 1 was before
    the bar; the reader 244 right, 38 cannot tell, 15 confidently wrong; 32.1 million tokens in the 22 runs that recorded them.
- **Reopens**: a rule of the quiz found in the code that this card does not hold.

## The files citing a decision found again (2026-12-26, S1193)

- **Weighed**: how the writer's reading list finds the files citing a decision, since `make process-cite` writes the name bare (485 T54) and the
  search still asked for backticks: it found 0 of the 23 files citing `GUARD_MESSAGE_TERSE`.
- **Rejected**: a second search for the bare name beside the first: a form of its own had already fallen behind once.
- **Taken**: `key_from_sources` as it stands; the citations are read by the one reader the process claims and `check process-idents` use.
- **Reopens**: a file citing a decision whose tasks the writer's list leaves out.

## A standalone task is traced too (2026-12-28, S2028)

- **Weighed**: a further attempt after S1193, not enough because a plain bug: it mended how the citing files are found, and left the list's
  own pattern for an id, which took one feature's task at a time. For `BUILDER_CONTEXT_CAP` 38 standalone tasks and 6 later ones of a list
  (`467 T21, T22`) were left out of 230 (`make decision-quiz`, its list before and after, 2026-12-28).
- **Rejected**: the pattern widened by `S<n>`: a pattern of its own had now fallen behind twice.
- **Taken**: `key_from_sources` as it stands; ids are read by the reader of the decisions' histories (`histories::ids`), and a task moved out
  of its feature is named where the task map has it.
- **Reopens**: a form of a task's id that the histories' reader takes and the writer's list does not, or that neither takes.

## The agents' tier read from its row (2026-12-29, S2880)

- **Weighed**: how the test of the quiz agents' files knows their model and effort, since `make agent-model` (S2635) sets them. It held them
  as literals, so the GM's low effort for every agent (2026-12-29) turned it red and held `develop` (check-4877).
- **Rejected**: new literals: the next switch would turn the test red again.
- **Rejected**: the agent files put back: the tier is the GM's.
- **Taken**: `readers_see_files_alone` as it stands; the test holds each file to its row of `.settings/agent-models.json`, and its tools to the
  rule.
- **Reopens**: a tier set by `make agent-model` that turns a test red.
