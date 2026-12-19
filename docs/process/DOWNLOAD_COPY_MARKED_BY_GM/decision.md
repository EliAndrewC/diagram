# DOWNLOAD_COPY_MARKED_BY_GM: the GM's copy of the download list is written only by its sync

## The decision

A session adds to the canonical list, the folder `research/to-download/` of `part-NNN.md` files, with `make download-add`; the GM's copy, whose boxes he marks, is written only by `make downloads-sync`, which refuses while it holds marks not ingested.

## Its guards

| rule | mechanism |
|---|---|
| the GM's copy of the download list is theirs to mark (feature 313): a session adds to the canonical list, the folder `research/to-download/` of `part-NNN.md` files, with `make download-add`, and the copy is written only by `make downloads-sync`, which refuses while it holds marks not ingested | [`rust/guard/tree_rules/src/guards/download_copy_hooks.rs`](../../../rust/guard/tree_rules/src/guards/download_copy_hooks.rs) refuses an Edit, Write or shell write to `academic-sources/TO-DOWNLOAD.md`; escape `DOWNLOAD_COPY_OK` with the GM's words. The list stays append-only by `scripts/gates/l7r-gate.sh record downloads check` at PUSH time in `sync-with-main.sh` |
