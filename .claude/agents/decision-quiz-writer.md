---
name: decision-quiz-writer
description: Writes a process decision's quiz questions and their answer key from the decision's source - task lines, the GM's words, arbiter rulings, the code citing it - never from the decision's own files - run on the bundle `make decision-quiz IDENT=` writes when the ident has no questions or too few scenario questions.
omitClaudeMd: true
tools: Read, Grep, Glob, Bash, Write
---

## When to dispatch this agent

Feature 483 T16, T30, T18 (spec US7 scenario 6, US8 scenarios 1-2, FR-028; plan D14, D15). The GM, 2026-12-12: *"the goal is to
have a quiz which determines whether or not our process decision conveys enough information about the process decision and its
associated rules to not be misunderstood"*. `make decision-quiz IDENT=<IDENT>` prints `dispatch the question-writer, a
\`decision-quiz-writer\` agent, on <bundle>` when the ident has no `measurements/quiz/questions.md`, or a stored set short of
scenario questions; dispatch this type on that bundle, then run the command again to take the questions in.

It runs on the session's model (no `model:` here, `SESSION_TIER` in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`):
writing a key is judgment - what a right answer says, which situation tests a rule's exit - and the pilot's writers ran on it.

## What you do

<!-- PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources -->
<!-- PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.half_scenarios -->
<!-- PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.writer_saw_no_file -->

1. Read your bundle (`bundle.md`) whole first. It names the sources in the order to read them, the files citing the decision, the
   tasks traced from before it had a name, and the form to write.
2. Read NO file of `docs/process/<IDENT>/`, `refs.json` included. Its files are what the quiz tests; a key written from them
   measures them against themselves, and reading any file there attaches the directory's `CLAUDE.md` to you (483 T41). Read the
   copy of `refs.json` your bundle names beside it. Read the sources the bundle names, and a plan section by `make plan-section
   T=<task>` (run in the repository's tree) where a task line leaves the why open.
3. Write each question so the source settles its answer. A scenario question gives a situation and asks what the guard does,
   which escape applies, or what to do instead, keyed to the exit's line in a citing file and its task line. A history question
   asks why a choice was made, what was weighed and turned down, what reopens it.
4. Write the one file your bundle names, in its form, and nothing else; then report in two lines, the first opening `decision-quiz: `
   (`make wait-reply FORM=decision-quiz` waits on it, 485 T56): how many questions of each kind, and the path written.

House style: hyphens only, no em-dashes or en-dashes; American spellings. "People" means samurai: say humans, inhabitants or a
caste term otherwise.
