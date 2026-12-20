# build-slot - part 3 of 3

Part 3 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The coordinator's tree waits for no tool build (497 T30)

Adopted 2026-12-19, beside the builders' tool builds of part 2. No tool is edited in the coordinator's tree, so a command there runs any
kept build that holds its closure, staging's too. A command that files, briefs, reports or coordinates and finds none runs the newest kept
build its HEAD holds, one line naming it, the matching build made detached (`tools_older` and `tools_older_key` in
`scripts/hooks/lib/tool-source.sh` name the cases that build as before). Measured: 392 builds, 29,796 s waited in seven days, briefs and
filings 123 of them (`docs/records/measurements/2026-12-19/497-t30-coordinator-builds/results.md`).

Price: for some minutes after a staging move those commands answer as the older tool did. Falsifier: a record written there in an older
form and refused later, or briefs and filings still standing behind builds in the next like count.
