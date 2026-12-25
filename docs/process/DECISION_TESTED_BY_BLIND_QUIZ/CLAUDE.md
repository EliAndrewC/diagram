Whether a decision's files can be misunderstood is tested by readers who answer a quiz from those files alone

A writer makes the questions and their key, blind readers answer, and a grader marks the answers. `make decision-quiz IDENT=<IDENT>`
takes a quiz one step a run and names the next agent to dispatch.

- `key_from_sources`: questions and key come from task lines, the GM's words, arbiter rulings and the citing code, never the decision's
  own files. A source naming `history.md` is refused, and so is a scenario's naming any file of the directory but `refs.json`, or no citing
  file where there is one. Outside the pilot a transcript stands only as an answer's "only record". Instead: the writer mends the draft.
- `half_scenarios`: of about 10 questions (a GUESS), about half give a situation and ask what the rule does. A set under 2 in 5 (a GUESS) is
  refused, and a stored one is given more.
- `writer_saw_no_file`: a draft is taken in only once its writer's transcript shows no tool input naming the decision's directory and no
  file of it attached. No transcript found is a refusal. Instead: dispatch a fresh writer, or name the agent with `WRITER=<agent id>`.
- `readers_see_files_alone`: a reader gets a copy of the directory without the quiz, and Read and Write as its only tools; its orders
  alone keep it to that copy. A first run adds a control without `history.md`; the pilot, `COORDINATOR_ONLY_ORCHESTRATES`, may add one
  with the full source.
- `graded_on_key_alone`: a separate grader, given the questions, their key and the answers and told to read nothing else, the
  decision's files and sources included, marks each answer right, cannot tell or confidently wrong. A run passes when none of the
  reader's is confidently wrong. Instead: mend the decision's files from their sources and quiz again.
- `rerun_on_change`: a new run is refused until a file of the decision or its questions change. It reuses the questions and, unless
  `READERS=` says otherwise, the reader alone.
- `run_by_hand`: nothing runs or asks for a quiz, a conversion's close-out included.

No rule has an escape.
