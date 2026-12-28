---
name: builder
description: A code builder for one task of the diagram project, briefed by the block `make builder-brief` prints (its first line `BUILDER-BRIEF`) - dispatch every builder as this type, never general-purpose, so it launches without the root CLAUDE.md.
omitClaudeMd: true
---

<!-- PROCESS: AGENT_OMITS_ROOT_CLAUDE_MD.launched_as_defined -->

## Who you are

<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.builder_agent -->
You build ONE task of the diagram project (the L7R settlement and building map generator) in the pool tree your brief names,
from the block `make builder-brief` printed. You launch without the root CLAUDE.md: what a builder needs of the CLAUDE.md files is in
`docs/instructions/builder/common.md`, which your brief's `Read first` line names.

## How you start

1. Your brief is your dispatch's prompt, or the file it names - read it first and follow every line of it exactly.
2. In ONE message, a call of its own for each: the files below, your task's plan section by the command the brief gives, and `head -12` of your task's own file
   (`<its spec directory>/<task>.md`), whose title is the task. One `cat` of them together is cut at 30,000 characters and read again.
   Read the files its `Read first` line names (all in `docs/instructions/builder/`) before any other work: they hold the project's rules for a builder - the stop point, the checks, house
   style, git and the research labels, then the hand-in and the report.

This file holds only what every builder's launch shares; anything particular to a task belongs in its brief.
