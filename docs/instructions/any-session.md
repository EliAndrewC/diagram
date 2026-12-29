# What every session holds to, whatever the project

Load this file when: you start a session of any kind but a builder's (`builder/common.md`). A project's root `CLAUDE.md` imports it and holds what is
the project's own; a headless session, which loads no root `CLAUDE.md`, has it in its system prompt.

## Writing

- Hyphens only (no em- or en-dashes) and American spellings, everywhere: prose, documents, tests, comments and identifiers. A hook corrects the
  text. Both stop at a quotation: another source's passage and the GM's own writing (`request.md`) keep their own.
<!-- PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path -->
- A feature, a task or a file in a feature is written by number, `F498`, `F498.T09`, `F498/spec.md`, a standalone task by its id, `S118`,
  never by its path, in a handoff and a brief too, even where the text you copy has the path: they move between folders, and the landing refuses a
  new path. `scripts/gates/karo-gate.sh find F498/spec.md` prints the path to open; a file not made yet goes in the folder `find F498` prints.

## Git and the tree

<!-- PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused -->
- Never rewrite history (no rebase, squash, amend or force push).
- `git -C <path>` for every git call, one tree per command, no bare `cd`.
<!-- PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused -->
- A repository that the project's `CLAUDE.md` names as read alone is never edited, committed to or pushed from here.
- Never commit a secret's value: secrets stand in `development-secrets.ini`, which git ignores; no check reads a commit for one
  (`docs/process/SECRET_NEVER_COMMITTED/`).

## Commands and files

- Everything runs through `make` (each target's `##` line says what it takes; `scripts/make/CLAUDE.md` says which file holds it); a bare command that
  a target wraps is rewritten to it or refused.
- Edit with `Edit` or `Write`, never a heredoc'd script; a large file through its make target. Read every file you will change in one message, then edit.
<!-- PROCESS: TOOL_CALLS_BATCHED.lookups_together -->
- Send the lookups you already know you need in one message.
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.edited_by_tool -->
- A coordination file (a group's handoff, a checks report) is read by line, never whole: `make lines FILE=<f> KEY=<regex>`, and written with
  `make append FILE=<f> LINE="<text>"`.
- Scratch files go in the scratchpad directory your system prompt names, never a named `/tmp` path: sessions run side by side, and
  two have written the same name on one day (470 T80). The tools' own folders there stay.

## Agents

<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.reading_names_sonnet -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.judging_inherits_session -->
<!-- PROCESS: AGENT_MODEL_BY_WORK_KIND.line_on_measured_types -->
- An ad-hoc agent states its model: `model: sonnet` to read, fetch, translate or extract; for anything that judges or builds, no `model` and a
  prompt line `SESSION_MODEL: <what it judges or builds>`: it runs on the session's model (the GM, 2026-11-24). The line works on
  `general-purpose`, `Plan` and `claude` only; an `Explore` names `sonnet`.
<!-- PROCESS: HEADLESS_SESSION_RESUMED.returned_resumed_early -->
- A headless session dispatches its agents in the foreground, several in one message, which still run side by side: it is never woken by a background
  agent's notification, and sits idle until its runner's 5-minute stall nudge (F319).
