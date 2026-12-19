# GM_ASSISTANT_TREE_UNWRITTEN: no write lands in gm-assistant's main tree from a diagram session

## The decision

An edit, or a Bash write, in `/host-l7r-repo/gm-assistant`'s main tree is refused with the two routes, a clone or an issue, since a dirty main tree refuses every gm-assistant push (2026-10-20). The record of his words: `specs/429-memory-rules-as-guards/request.md` (the request of 2026-10-26, "our tooling must enforce the correct behavior every time", and his approval of the four guards it named).

## Its guards

| rule | mechanism |
|---|---|
| **NO WRITE IN GM-ASSISTANT'S MAIN TREE** (feature 429; 2026-10-20, diagram#10: a session's uncommitted setting-note edits in `/host-l7r-repo/gm-assistant` refused every gm-assistant push). An Edit/Write/NotebookEdit there, or a Bash write found by the main-tree interpreter (`l7r_records::tree`: redirections, tee, sed -i, cp/mv destinations), is refused with the two routes - a clone of gm-assistant made by that repository's own procedure (its layout, not this repository's), or an issue. Its clones and the rest of `/host-l7r-repo` are untouched; git writes stay the row above's. Escape (Bash only, the GM's say-so) `GM_TREE_OK` with a reason | [`rust/guard/tree_rules/src/guards/gm_tree_hooks.rs`](../../../rust/guard/tree_rules/src/guards/gm_tree_hooks.rs) `pretool` + `lib/hm_gm_tree.py`; `tests/hooks/test-gm-tree-hooks.sh` |
