# `docs/instructions/` - what sessions and builders are told at their start

Read by a tool or an agent as it starts, so a change here changes how they work and is reviewed as code is.

- `append-system-prompt.md` - the standing authorizations put at the end of a session's system prompt.
<!-- PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind -->
- `agents/` - what the checks' agent files repeat, a rule a file. `make agent-sync` writes the copies: edit the page, never a copy.
- `any-session.md` - what every session holds to, whatever the project: writing, git, commands, agents. A project's root `CLAUDE.md` imports it, and
  the runner of page sessions puts it in their system prompt.
- `main-session.md` - how work is taken in, handed out, checked and landed; imported by the root `CLAUDE.md` too.
- `any-code.md` - changing code, whatever the project; imported by the guide of a project's code folder.
- `builder-brief.md` - for the session that briefs a builder.
- `builder/` - the builder's own rules: `common.md` and a file a kind, `light.md` for the briefs that name it.
- `builder-report-format.md` - a pointer to where a builder's report form is printed; read by nobody, to be deleted.
- `page-session-rules.md`, `research-any.md` - a research page session's rules, and the brief of one that has none of its own.
