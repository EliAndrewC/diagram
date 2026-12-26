# The session's rust-analyzer turned off (461 T157)

Recorded 2026-11-29. The change was made outside the repository, by the coordinating session on the GM's word; this hand-in
only records it.

## What was measured

- The LSP plugin's rust-analyzer server (`rust-analyzer-lsp@claude-plugins-official` in `~/.claude/settings.json`, a child of
  the coordinating session, cwd `/diagram`, started 2026-11-28T14:11Z) read at RssAnon 3,155,708 kB (3.0 GiB of the container's
  10) at 2026-11-28 20:12Z.
- Anonymous memory's floor rose from 0.8 to 3.8 GiB between 13Z and 20Z, and the memory stall from 22-29 s an hour to 55-92 s at
  three and four trees (`dev/measurements/2026-11-28/t35-builders/results.md`).
- The night after, it grew back to 3-4 GB three times and was the biggest process at two memory-watch warnings, at 9.0 and 9.2
  of 10 GB.

## What was changed

One setting, in `/home/agent/.claude/settings.json`: `enabledPlugins` -> `"rust-analyzer-lsp@claude-plugins-official"` from
`true` to `false`. The coordinating session made it on the GM's word (2026-11-29): *"yes please turn it off"*. The running
server was stopped (0 rust-analyzer processes after). The GM authorized this hand-in that records it (`specs/503-top-level-tidy/rulings-2026-11-29.md`, "The session's rust-analyzer turned off, and the hand-in that records it (2026-11-29)"). No file in the repository changed except this one.

## What it costs

No instant diagnostics in the session after a Rust edit. Every check still runs: `make builder-checks` and the tiers compile and
test the same code.

## How to undo it

Set `enabledPlugins` -> `"rust-analyzer-lsp@claude-plugins-official"` back to `true` in `~/.claude/settings.json` and restart the
session; the server starts again on the next Rust file it opens.
