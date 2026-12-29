A mark tells the decisions about maps or their research from the tooling's, which takes on no new tie to the maps

- `about_maps_marked`: a decision about the maps, about the research record that serves them, or about how work on either is checked or
  reviewed is a process decision like any other, in the same folder and the same form, and its `ident.json` carries `"about": "maps"`.
- `unmarked_is_tooling`: a decision without the field is about the tooling.
- `marked_stay_behind`: when the tooling moves to a repository of its own, the marked decisions stay behind with the maps.
- `mark_alone_places`: `make split-count`, which gives every file its side, reads a decision's side from its mark. It refuses a row of
  `.settings/split/` that places a decision's folder, and a mark that says anything but `maps`.
- `new_tie_refused`: a change adds no tie from a file of the tooling's to the map project - code built on its code, or a name of its folders,
  files or words - and no new code file that `.settings/split/` puts on no side. `make builder-checks` refuses both (`check split-ties`). A tie that
  stood may stay, move or be edited. What lands past the check is filed by the next `make pace` look, first in the queue.
- `one_project_counted`: `make split-count` counts apart where the tooling's code takes it that there is one project: a path of this repository, its
  git directory, a branch by name, a task's id with no project, or a pattern that reads such an id. `TIES=one-project` gives each its file and line. Nothing refuses a new one.
- `names_renamed_by_program`: in the move one program, `make split-rename`, gives the tooling its own name in place of this repository's, tried on a copy first. Records of
  work done and quotations keep the old names, and so do whatever `.settings/split/renaming.json` lists and the project's own packages, but for those the
  tooling starts by a name that it makes from their folder.

Whoever writes the decision sets the mark by hand, by its main use. A mark missing is not refused, and there is no escape. Instead of
leaving one wrong: add the field, or take it out. A new tie has no escape either. Instead: read the name from the project's settings (`.settings/project/names.toml`, by `rust/guard/shared/project`), move the code to
the map project's side, or put a wrong side or word right in `.settings/split/`, with its reason, in the same change.
