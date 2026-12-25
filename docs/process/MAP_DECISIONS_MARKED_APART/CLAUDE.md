A process decision about how maps are drawn carries a mark that sets it apart from those about the tooling

- `about_maps_marked`: a decision about how maps are drawn is a process decision like any other, in the same folder and the same form,
  and its `ident.json` carries `"about": "maps"`.
- `unmarked_is_tooling`: a decision without the field is about the tooling. One about how work on maps is checked or reviewed is too.
- `marked_stay_behind`: when the tooling moves to a repository of its own, the marked decisions stay behind with the maps.

Whoever writes the decision sets the mark by hand. No tool reads it, so a mark missing or misspelled is not refused, and there is no
escape. Instead of leaving one wrong: add the field, or take it out.
