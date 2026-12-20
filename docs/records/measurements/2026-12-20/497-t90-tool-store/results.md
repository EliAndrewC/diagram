# How many tool builds made content an earlier one had (497 T90)

**The question.** Of a night's `cargo build --profile tool` runs, how many compiled the same code as an earlier run of that night?

**The window.** The `tool-build` Hold lines of `~/.cache/l7r-build-slots/holds.jsonl` from 2026-12-20T04:00Z to 11:40Z: 414 builds.

**The method.** Each build's content is hashed from its tree's commit when it took its slot (the tree's reflog; a shared copy's own line
names its commit): every file of the binary's crate closure, `rust/Cargo.toml`, `rust/Cargo.lock` and `.cargo/config.toml`, the test files,
`guide/` and `*.md` left out. A build counts as repeated where an earlier build in the window had the same hash; a shared copy, which
builds three programs, only where all three had been built. The log of holds starts with the window, so the first build of each content
counts as new even where the evening before had made it.

| Trees | Builds | Content already built |
|---|---|---|
| promotion's (`land`) | 68 | 53 |
| validation's (`check`) | 68 | 54 |
| coordinator's | 10 | 8 |
| review's | 1 | 0 |
| **the four, standing at commits** | **147** | **115 (78%)** |
| shared copies of develop's and staging's tips | 65 | 18 (28%) |
| builders' (`b1` to `b8`) | 199 | at most 179 |
| others | 3 | not hashed |

**What it does not show.**

- A builder's row is an upper bound, not a finding: the hash is of the commit the tree stood on, and a builder's uncommitted edits, which
  most of those builds were for, are in no log. Four of the 199 could not be hashed.
- The four trees are read as standing clean at their commits; an uncommitted merge there would be missed.
- Seconds saved are not measured here: the holds log has a start and no end.

**The after.** `scripts/hooks/lib/tool-store.sh` writes a line an ask to `~/.cache/l7r-tools/store/asks.log` with the content's key, so the
same count is exact from then on, builders' trees included: a `built` line whose key an earlier line has is a repeat.
