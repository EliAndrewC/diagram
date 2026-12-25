## What a check should know (2026-09-19, 256)

- **Weighed**: every agent given the project's files, against each told what its job needs.
- **Taken**: `claude_md_omitted` and `needed_rule_in_own_file`. The GM's words, which leave an agent with no defined type the files,
  are in 256's `request.md`; `spec.md` there limits the rule to the agents this repository defines.
- **Reopens**: a check that misses a recorded finding for want of a rule in those files.

## Builders launched as general agents (2026-12-04, 470 T103)

- **Weighed**: builders left as they were, against an agent of their own. All 32 defined agents carried the setting, while builders and
  ad-hoc measurement agents were launched as general agents.
- **Taken**: `launched_as_defined`. The GM had taken it to be so already: `specs/503-top-level-tidy/rulings-2026-12-04.md`. The same
  prompt started 2,193 tokens lower (`docs/process/audits/builder-agent.md`). 470 T103's line had guessed about 7,000 for the two
  files, before 470 T101 cut the root file from 22,221 bytes to 8,284. How often builders are launched is from 477 T112's line.
- **Reopens**: a review finding traced to a rule the builders' files lack.

## The user's own file on the runner's launch (2026-12-04, 470 T112, 470 T115)

- **Weighed**: how to keep that file, 5,638 bytes, from a builder that the lane starts. The reasons and figures are in
  `docs/process/audits/builder-agent.md`.
- **Rejected**: the setting that turns off every `CLAUDE.md`: it drops the folder indexes too, which a builder reads.
- **Rejected**: leaving out the user's settings as a source: his model, environment and hooks would go with the file.
- **Rejected**: moving the file into the cached system prompt, as 470 T109 did: its bytes still reached the builder.
- **Taken**: `user_file_left_out`. The first call started 2,250 tokens lower.
- **Reopens**: a builder's fault traced to a rule that stands in the user's file alone.

## A test and an audit entry, or a decision (2026-12-23, 503 T43)

- **Weighed**: the two standing apart, against a decision both rest on.
- **Rejected**: the two standing apart: a ruling kept outside the process decisions is a second place for what was decided and why
  (503's `request/01-2026-12-22-about-9-49-am-eastern-opening.md`, 10:45 AM). The request says so of all such rulings, not of this one.
- **Taken**: a decision, by that request.
- **Reopens**: agent files that can take a named part of the root file.
- **Measurements**: whether every agent carries the setting
  - `2026-12-23T17-31-51Z`: all 46 agent files carry it
