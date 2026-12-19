# ARCHIVE_READ_BEFORE_WEB: the archive is read before the web

## The decision

The project's existing research and its source archive are searched before new research goes to the web: a page the archive holds is read from the archive first, and the live page fetched only when it is wanted. The GM, 2026-10-10. The record of his words: `specs/376-research-group-fixed-costs/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| **the archive is read before the web** (GM 2026-10-10: *"search our existing research findings prior to going out and doing new research"*; feature 376 R2: since the archive landed, agents fetched 960 pages it already held - quote-check 773, 512 of them PDFs read through a model's summary - and ad-hoc agents 14 that nothing told them were kept). An actor's FIRST `WebFetch` of a URL the archive holds is refused with the path of the archived text (`text.txt`, a PDF's extracted) and its capture date; the SAME actor's second fetch of that URL passes, because the archived copy is the exact first read and a second fetch says the live page is wanted (is it still public?). The actor is session plus agent id. The scripts get the same order through `sources.CachedPages`: the live page first, the archive's text when it cannot be read, a quotation confirmed there but never sunk | [`rust/guard/tree_rules/src/guards/archive_first_hooks.rs`](../../../rust/guard/tree_rules/src/guards/archive_first_hooks.rs) + [`rust/guard/tree_rules/src/guards/archive_first_hooks.rs`](../../../rust/guard/tree_rules/src/guards/archive_first_hooks.rs); `tests/hooks/test-archive-first-hooks.sh` (8 cases) |
