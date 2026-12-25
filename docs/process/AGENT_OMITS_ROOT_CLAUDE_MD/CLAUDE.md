A defined agent starts without the CLAUDE.md files, and its own file says what it needs to know

- `needed_rule_in_own_file`: a project rule an agent's work depends on is written in its agent file. A builder's are in the files its
  brief names. No check reads this and it has no escape: an agent found to lack a rule has it added there.
- `launched_as_defined`: a builder is dispatched as `builder` and a read-only measurement as `measure-reader`, never as a general
  agent. Other work of no defined kind may go to a general agent. `BUILDER_BRIEF_FROM_TOOLING.builder_agent` refuses a builder sent
  otherwise, and its escape is the one there; nothing refuses a measurement, and it has no escape.
- `user_file_left_out`: a builder that the lane's runner starts is launched without the user's own `CLAUDE.md` too. No escape.

**Refused** by the `agent-models` scan of `make static`:

- `claude_md_omitted`: an agent file, any in the repository's `.claude/agents/`, without `omitClaudeMd: true`. Instead: add it, and
  write into the file each rule the agent needs. **Escape**: a row of `KEEPS_CLAUDE_MD` there, naming what recorded findings the agent
  missed without the files, approved by the GM. It is empty.

Kept by hand, cited nowhere: `needed_rule_in_own_file`, by whoever writes or mends an agent file.
