A process decision about the maps or the research behind them carries a mark that sets it apart from the tooling's

- `about_maps_marked`: a decision about the maps, about the research record that serves them, or about how work on either is checked or
  reviewed is a process decision like any other, in the same folder and the same form, and its `ident.json` carries `"about": "maps"`.
- `unmarked_is_tooling`: a decision without the field is about the tooling.
- `marked_stay_behind`: when the tooling moves to a repository of its own, the marked decisions stay behind with the maps.
- `mark_alone_places`: `make split-count`, which gives every file its side, reads a decision's side from its mark. It refuses a row of
  `.settings/split/` that places a decision's folder, and a mark that says anything but `maps`.

Whoever writes the decision sets the mark by hand, by its main use. A mark missing is not refused, and there is no escape. Instead of
leaving one wrong: add the field, or take it out.
