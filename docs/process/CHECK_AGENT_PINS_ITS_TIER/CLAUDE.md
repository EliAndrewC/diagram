Each check agent runs on the model and effort pinned in its own file, whatever the session runs on

- `judgment_on_opus`: a check that judges runs on Opus. An agent that only reads, counts or runs given commands may run on Sonnet, and
  what is mechanical is a script on no model.
- `downgrade_after_trial`: a check moves to a cheaper model or effort only after that tier finds the known faults of recorded cases, in
  three runs with each model (`l7r-gate measure model-trial`). The GM may move one ahead of its trial: its row says so and names the task
  that reads it, and a fault it let through that a later reader finds puts it back.

**Refused** by the Rust tests of `agent_models.rs`, with no escape:

- `tier_pinned`: an agent file with no `model:` or no `effort:`, with one that inherits the session's, or with one that differs from
  its row in the table there. Instead: change the file and the row together, saying why.
- `session_tier_named`: an agent named as running on the session's own model and effort that pins either. They are `builder` and the
  decision quiz's writer and grader. The lane's runner starts `builder` on Sonnet for a plain measurement alone (one figure or a quick count, no
  code landed), until two such builders have stopped on it, and, on trial by turns, for half the small changes to tooling, until one has; the
  setting `builder-model` says which. The setting `builder-effort` starts any other at low or medium effort, by turns while its trial runs.
