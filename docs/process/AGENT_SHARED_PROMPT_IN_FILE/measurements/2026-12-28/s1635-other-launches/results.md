# S1635: the headless launches outside the lane, priced on their first request (2026-12-28)

Found by `git grep` for `"claude"`, `"-p"` and `claude -` over `rust/`, `scripts/`, `.claude/`, `tools/` and every shell and make file.
Tokens, from `usage` in `--output-format json`; each prompt carried a random number, so none was the same as another.

## A page session (`rust/gate/crates/pages/src/runner.rs`)

`floor_flags`' flags typed by hand in a pool tree, on Sonnet, with a one-line prompt; six launches in turn. Before: the user's CLAUDE.md where
Claude Code puts it. After: excluded there and set first in `--append-system-prompt`. The first pair is cold and is left out.

| launch | read | written | cost (read x0.1 + written x2) |
|---|---|---|---|
| before, second and third | 15,779 | 10,847 | 23,272 |
| after, second and third | 17,980 | 8,529 and 8,530 | 18,856 and 18,858 |

19% less, or 4,400 tokens' worth a session. Not measured on a page session's own model or brief.

## A one-shot reader (`rust/gate/crates/measure/src/measure/bug_origins/read.rs`)

Its own flags and system prompt on Haiku with a one-line prompt, with and without `--disable-slash-commands`: 554 read and 590 written either way.
The reader in `rust/guard/questions/src/guards/escalation_hooks/lapse.rs` has the same flags and was not run.
