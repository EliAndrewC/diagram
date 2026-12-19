# GM_SOURCE_BLOCKS_UNEDITABLE: the GM's SOURCE blocks are never edited

## The decision

Text between the GM's SOURCE markers is his own writing, and a session never edits it: an Edit or a Write that leaves any block of the file changed or dropped is refused, judged against the file on disk, wherever the edit begins; so is a Bash command that may change the standing text of a file holding a block, whatever part it means to change. An append and a git discard pass. A block opens where its marker stands at the start of a line; the marker named in prose opens none. What a session writes stands outside the markers.

## Its guards

| rule | mechanism |
|---|---|
| the GM's SOURCE blocks are not editable | [`rust/guard/tree_rules/src/guards/source_block_hooks.rs`](../../../rust/guard/tree_rules/src/guards/source_block_hooks.rs) - compares the blocks before and after an Edit or a Write, and reads the files a Bash command writes |
