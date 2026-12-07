# GM_SOURCE_BLOCKS_UNEDITABLE: the GM's SOURCE blocks are never edited

## The decision

Text between the GM's SOURCE markers is his own writing, and a session never edits it (constitution V): an edit inside a block, or a write that drops one, is refused, judged against the file on disk.

## Its guards

| rule | mechanism |
|---|---|
| the GM's SOURCE blocks are not editable (V) | [`rust/guard/src/guards/source_block_hooks.rs`](../../../rust/guard/src/guards/source_block_hooks.rs) - checks containment against the file on disk |
