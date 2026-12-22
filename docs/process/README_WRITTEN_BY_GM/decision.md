# README_WRITTEN_BY_GM: a README is the GM's to write

## The decision

A session writes no README in the project's tree: a directory's `CLAUDE.md` is loaded into a session's context and a README is not, so what a README holds is lost to the next session. What a session must know goes in the `CLAUDE.md` of the directory it governs, or in a topic document one names. A README found wrong is reported to the GM with the correction offered, not made. His words: `docs/gm-rulings.md`, "A README is written by a human, for a human (2026-08-24)". The escape is `README_OK` with a reason quoting the GM.

## Its guards

| rule | mechanism |
|---|---|
| a README is the GM's to write | [`rust/guard/command_rules/src/guards/readme_hooks.rs`](../../../rust/guard/command_rules/src/guards/readme_hooks.rs) judges the file a file tool names and a Bash command's write targets (`l7r_records::tree`'s walk, a Python program's by its literals): a README written in the tree - the mirror, a clone, or a copy of this project anywhere, known by what the directory is (a git work tree whose common git dir is the mirror's or a clone's, or whose origin is this repository: a builder's `/tmp/t58/wt` worktree), its removal too - is refused, a name the command only holds (a copy's source, a sed script, a heredoc's text, a Python string's text) and a README outside the tree (a `/tmp` scratch file, a scratch repository of its own) are not (451 T67: `cp rust/guard/command_rules/src/guards/readme_hooks.rs /tmp/t58/readme.keep` refused, 2026-11-21). A shell's `-c` program is walked too, a `$(mktemp ...)` directory is scratch, a work tree the command itself makes is judged by what it copies (a `git worktree add` of the tree, a `git clone` of this repository: then a README under the new tree's resolved place is the tree's, and every README the command writes where that place cannot be resolved, failing closed; a README the command writes elsewhere is judged as any other), a Python program is read on its writing lines only, and a destination the walk cannot resolve is judged by the old write-position rule on its segment, failing closed. Escape `README_OK` with a reason quoting the GM |
