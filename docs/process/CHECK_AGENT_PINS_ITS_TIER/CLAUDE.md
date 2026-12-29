Each check agent runs on the model and effort pinned in its own file, whatever the session runs on

- `judgment_on_opus`: a check that judges runs on Opus. An agent that only reads, counts or runs given commands may run on Sonnet, and
  what is mechanical is a script on no model.
- `downgrade_after_trial`: a check moves to a cheaper model or effort after a trial on recorded cases (`karo-gate measure model-trial`): ten
  hard ones, ten more only where one is wrong, and no more than twenty (the sheet's "Span"). It stays there while it misses under 5% of serious faults and under 20% of edge cases, false alarms held to
  the same bars by what they stop, beside what the old tier itself misses on those cases. Past a bar, what it got wrong is read first, its
  instructions are mended once where they left that open, and the same cases run again; only then does it go back. While that is tried, one
  whose false alarm stops work runs on the old tier. A trial too small to tell says so, and the live runs decide.
  The GM may move one ahead of its trial: its row says so and names the task that reads it.
  The review of a task's plan section (`plan-review`) was moved so on 2026-12-28. Ten tasks, those whose number ends in 0, are read on Opus too,
  blind to the first verdict, and a block by either holds the work (`make decide` prints both). It is judged by the same bars.

- `judged_by_sheet`: every move of a model or an effort, an agent's or a builder's, is judged by `.settings/sheets/model-and-effort.md`: seven
  questions, a line each, in the reason of the move or the results of its reading. A task that reads one names that page and holds no list of
  its own. `make agent-model` and `make tiers` name the page; that its questions were answered is seen by whoever reads the results.
- `set_by_command`: an agent's model and effort are a setting. `make agent-model A="<agent> ..." MODEL= EFFORT= WHY="<why>"` writes its row of
  `.settings/agent-models.json` and its file together, for one agent or several, all or none. In the coordinator's tree it files them in one
  commit onto `staging`, and at once onto `develop` (`FILING_STRAIGHT_TO_DEVELOP.agent_tier_laid_at_once`). No task, plan or hand-fix
  answers are owed, and nothing is compiled. It refuses, nothing written, a set with no reason, one that changes nothing, and the
  builder's. An agent whose modes want different models is split into two files, which no setting does. The rules of
  `SETTING_CHANGED_WITHOUT_TASK` on `knobs.json`, a setting's place, its trial and the coordinator's record do not hold for these rows.
- `unmeasured_listed`: a row says whether its tier was tried on recorded cases, its real runs read, or neither, with when and where. A new
  model or effort counts as neither until a set says otherwise (`TRIED=`, `WHERE=`). `make agent-model` lists those first, and the
  builders' two settings last. An agent's own file does not say its model in words, which nothing would keep true.

**Refused** by the scan of `agent_models.rs`, a step of `make static`, with no escape:

- `tier_pinned`: an agent file with no `model:` or no `effort:`, with one that inherits the session's, or with one that differs from
  its row, or that has none. Instead: `make agent-model`.
- `move_says_why`: a row on another model or effort than `develop`'s with the old reason still. Instead: say why it moves.
- `session_tier_named`: an agent whose row says `session`, for the session's own model and effort, and whose file pins either. They are `builder` and the
  decision quiz's writer and grader. The lane's runner starts `builder` on Sonnet for a plain measurement alone (one figure or a quick count, no
  code landed), until two such builders have stopped on it; for a task whose file is marked `mechanical: yes` (`[mechanical]` before its title at
  filing), until one has; and, on trial by turns, for half the small changes to tooling, until one has. The
  setting `builder-model` says which. The first builder of a red in tests alone, or of a task filed to mend tests, is on Sonnet by the
  setting `test-mends-model`, and told to give back a red that shows broken behavior. The setting `builder-effort` starts any other at low or medium effort, by turns while its trial runs.
