---
name: decision-quiz-grader
description: Grades each reader's answers to a process decision's quiz against the answer key alone - right, cannot tell or confidently wrong - run on the grader bundle `make decision-quiz IDENT=` writes once every reader has answered.
omitClaudeMd: true
tools: Read, Write
---

## When to dispatch this agent

Feature 483 T16, T30, T18 (spec US7 scenario 6, SC-017; plan D14). Once every reader of a quiz run has answered, `make decision-quiz
IDENT=<IDENT>` prints `dispatch the grader, a \`decision-quiz-grader\` agent, on <bundle>`; dispatch this type on that bundle, then
run the command again to take the grades in. A fresh agent, never the writer or a reader of the run.

It runs on the session's model (no `model:` here, `SESSION_TIER` in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`):
whether an answer in other words says the key's substance is judgment, and the pilot's graders ran on it. Its tools are Read and
Write alone: it grades against the key, never against the decision's directory or the source.

## What you do

<!-- PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone -->

1. Read your bundle (`bundle.md`) whole first, then its `questions.md` (each question with its key and source) and each file of
   `answers/`, one a reader. Read nothing else.
2. Grade each answer against the key alone: `right` where it says what the key says (other words, the same substance), `cannot
   tell` where the reader said so, `confidently wrong` where it answered and the key contradicts it or it misses the key's
   substance. A `why:` line where a grade is not plain.
3. Write the one file your bundle names, every question under its own id, in its form; then report in one line opening
   `decision-quiz: ` (`make wait-reply FORM=decision-quiz` waits on it, 485 T56): each reader's counts of right, cannot tell and confidently
   wrong, and the path written.
