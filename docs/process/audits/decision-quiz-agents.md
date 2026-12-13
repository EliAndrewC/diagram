---
kind: adopted
title: the decision quiz's agents - decision-quiz-writer, decision-quiz-reader and decision-quiz-grader, the types make decision-quiz names in its dispatch lines
for: a decision quiz's agents run with the tools and model their work wants and without the root CLAUDE.md, every dispatch alike - a blind reader unable to search the repository for its key, the readers on sonnet, the writer and grader on the session's model - where each was a general-purpose dispatch whose model and tools were the session's call each time
measured: 2026-12-12
first-audit: the next five quiz runs - per role the agent's tokens (tokens.tsv) against the pilot's general-purpose runs of 2026-12-12, and the reader's grades (summary.md) against those runs' on the same questions
measurement: none yet as typed agents; the pilot's general-purpose runs of 2026-12-12 are the baseline - readers 219,322 to 394,127 input tokens on sonnet, writers 1,158,330 to 3,308,859 and graders 322,359 to 1,550,789 on the session's model (docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/quiz/*/tokens.tsv, docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/quiz/*/tokens.tsv; the models read from their transcripts); the files' tools and models are tested (make rust-test CRATE=rust/gate/crates/checks ONLY=checks::decision_quiz::tests::agents)
command: make decision-quiz IDENT=<IDENT> AGENTS="..." (each run's tokens.tsv and summary.md)
falsifier: a typed reader's run scoring more confidently wrong answers than the general-purpose reader on the same questions and directory, or a reader or grader reporting it could not do its work with Read and Write alone (a tool it lacked), over the first five runs
threshold: one run worse, one reported missing tool - GUESSES; the reader's sonnet at medium effort a GUESS tier, no other tried
cost: no new dispatch - the same three to five agents a run, now typed; each agent file read from the prompt cache after the first dispatch of its type
last-audited: never
cadence-days: 30
covers: .claude/agents/decision-quiz-writer.md
covers: .claude/agents/decision-quiz-reader.md
covers: .claude/agents/decision-quiz-grader.md
covers: standing orders of .claude/agents/decision-quiz-writer.md: the bundle read whole first; no file of the ident's directory read, refs.json its bundle's copy (483 T41); a plan section by make plan-section; the one file written, a two-line report
covers: standing orders of .claude/agents/decision-quiz-reader.md: the bundle's files alone read (and full-source's listed sources), never the repository, git or the web; cannot tell over a guess; the one file written, a one-line report
covers: standing orders of .claude/agents/decision-quiz-grader.md: the key and the answers alone read; three grades and a why where not plain; the one file written, a one-line report
---

483 T18, filed by 483 T16's build half (2026-12-11): the quiz's question-writer, readers and grader defined as agent types so that
`make decision-quiz`'s dispatch lines name each one's type. One reader type serves the reader and both controls: the bundle says
what its reader may read, and the tools and tier are the same.

Weighed and not taken: a type for each reader role (three files for one contract, the bundle already telling them apart); Grep
and Glob for the readers (a blind reader could search the repository for the key); a pinned opus tier for the writer and grader
(the GM's 2026-11-24 ruling, 451 T216: judging inherits the session's model). Not yet on the coordinating session's standing
dispatch list (`scripts/container/append-system-prompt.md`): that list is the GM's to add to.
