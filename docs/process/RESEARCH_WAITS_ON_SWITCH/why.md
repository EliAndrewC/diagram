The project's own procedures start research: a rendering decision calls for a search pass, and work on a research page for a page
session. When the GM judged that none of the research then queued was blocking, or likely to change the maps much, he put it off,
and following those procedures would have started it all the same. So one recorded switch says whether research runs, and what
starts it asks the switch.

`starts_refused` stops at two calls because research started through those two alone when the rule was made. It reads what a Bash
command runs, so a command that only mentions `page-session`, a search of the Makefile for one, passes. It does not see
`scripts/pages/page-session.sh` run directly, nor a `research-pass` agent started by a workflow script; no source says why. A
`check-wave` unit is put through the same hooks as a dispatch; whether that workflow takes a `research-pass` at all, in either
state, is `docs/process/AGENT_WAVE_THROUGH_WORKFLOW/`'s to say.

`open_is_silent` reads a broken entry as `open` because that is the state in which the research rules bind
(`docs/process/switches.md`).

`missing_record_refused` goes the other way because a file that is gone may have held `deferred`, and nothing left in the tree can
say. It stops at a tree of this project, known by its `rust/Cargo.toml`, where the file should always be; a scratch directory
without one never had a switch, and reads `open`.

`coordinator_record` exists because every tree carries its own copy of the file: the main checkout's could still say `open` while
the coordinator's, where the switch is thrown, says `deferred`. It stops at the develop branch layout so that the older layout goes
on reading exactly the file it did (commit 011a045b43). In that older layout a session with a tree of its own reads that tree's
copy; no source says why. So such a tree's copy can still say `open` after the switch is thrown in
another tree.

`thrown_with_reason` asks for the GM's words because putting research off is his ruling, so the reason recorded is his. No source says
why the commands write the tree they are run in and refuse no other than the coordinator's, as `make tiers SET=` does.

`escape_with_reason` makes no exception for the decisions that are searched first while research is open, because the GM put off all of
it. The escape looks in the prompt or the command because that is where the start is written. In a prompt the token and its reason are
read as prose, since the shell's reading would take an apostrophe for a quote.
