A defined agent starts without the CLAUDE.md files, and its own file says what it needs to know

- `needed_rule_in_own_file`: a project rule an agent's work depends on is written in its agent file. A builder's are in the files its
  brief names.
- `launched_as_defined`: a builder is dispatched as `builder` and a read-only measurement as `measure-reader`, never as a general
  agent, which would load the root `CLAUDE.md`. A builder's half is refused by `BUILDER_BRIEF_FROM_TOOLING.builder_agent`.

**Refused** by the `agent-models` scan of `make static`:

- `claude_md_omitted`: an agent file without `omitClaudeMd: true`. Instead: add it, and write into the file each rule the agent needs.
  **Escape**: a row of `KEEPS_CLAUDE_MD` there, naming what recorded findings the agent missed without the files, approved by the GM.
  It is empty.
