A dispatch that names no model runs on the session's, and nothing says so: a census found 72 `general-purpose` runs sent that way, 62 of
them on Fable. Only the caller knows whether an agent will read or judge, so the caller is asked and nothing is
filled in.

- `reading_names_sonnet`: `sonnet` extracted a table exactly as an Opus reader had, while `haiku` took one column for another, so `haiku`
  is kept to descriptions with no table, number or quotation. The guard takes either name and does not read whether the work fits it.
- `judging_inherits_session`: the GM wants judging and building work to run on the model he has selected and to follow him when he
  switches it, which an omitted `model` does. The line is owed because the Agent tool has no field to say the omission was meant. It
  stands on a line of its own, so a sentence that mentions the token decides nothing, and may stand anywhere in the prompt; the first
  line is best left to the task the dispatch serves, which other guards read there. The reason goes to the guard log, where
  `make guard-log GUARD=agent-model` lists it. Its floor of two words and eight characters is the one every guard's escape is held to; the
  refusal's own `<what it judges or builds ...>` pasted back is no reason. The guard cannot tell a true reason from a false one.
- `undecided_refused`: the guard cannot tell from the dispatch whether an omitted `model` was meant, so the caller says which. An omitted
  type is `general-purpose`, and an empty `model` is none. It stops at types with a file, since the file decides for those. The file is
  looked for in the session's own tree (the coordinating session's; else the tree the call stands in), so a type whose file has not
  reached that tree is still ad hoc.
- `other_names_refused`: a name equal to the session's model today stops following it at the next switch. The allowed names are a list, so
  an alias the harness adds later is refused until someone decides its tier. Its cost: no ad-hoc dispatch can be held to a judging model
  other than the session's; a defined agent's file can.
- `line_on_measured_types`: a built-in type's own definition can set its model, whatever the prompt says. Probed on a Fable 5.2 session,
  each agent asked for its own model, the three types ran Fable 5.2 and an `Explore` with no `model` ran Opus 5.5. The list holds what was
  measured, matched exactly: a type nobody probed (`web-fetch`, `claude-code-guide`, `statusline-setup`) is refused the line until
  the same probe is run on it and its date written beside the list (`INHERITS`). The cost is small, `general-purpose` having every tool
  those types have. These types get a refusal of their own, since "send the same dispatch with the line" would be refused again.
- `file_decides_defined_type`: a pinned file is what the harness was given for that type, and its tier is held by a check of the agent
  files, so the guard does not judge it. A file that pins none was written so to follow the session (`builder`, and the decision quiz's
  writer and grader), and a name on the dispatch would override it. The guard reads the file's frontmatter and no list of names, the file
  being what the harness reads. A file with no frontmatter is read as pinned; no source explains that boundary.
- `fork_passes`: a fork runs on its parent's model and the harness ignores a `model` on it. It is recorded so that what forks spend of the
  session's model can be counted.
- `scripts_held_alike`: no Agent hook fires for an agent a script starts, so the Workflow guard asks the same. A model computed at run time
  cannot be read and is refused as another name is. The model is read from the call's options only, so a `model` written in the prompt or a
  comment names none. The line may stand in the call's prompt or in a comment inside the call, since a prompt held in a variable cannot be
  read. The line is read after an escaped line break too, its reason ending at the next escape. A call with no `agentType` starts the
  default workflow subagent, which is not `general-purpose` and which nobody probed. To judge or build, name `agentType: "general-purpose"`
  with no `model` and the line. A script's `builder` call passes only while the builder's file pins no model; were the file to pin one, the
  call would be refused as any other defined type's is. The rule covers ad-hoc calls and the `builder` type, and no other defined type:
  which scripts may start any other defined agent, and the `GP_OK` reason an untyped call owes, are the Workflow guard's other rules,
  `docs/process/AGENT_WAVE_THROUGH_WORKFLOW/`'s ground.
