A document that a session or the GM opens whole costs its full length, and nobody notices it growing. A ledger that only programs were
meant to read had passed 4 MB before anyone looked.

- `bar_refused`: the figure is the GM's, "something like 20 KB", a ruling and not a measurement. Reading it as 20,000 bytes is the
  session's choice, to match the bar on a research page. Bytes are counted because a reader's tokens follow them, where a file of
  few lines can be megabytes. The bar covers every `.md` and nothing else: source files have a bar in lines
  (`docs/process/FILE_LINE_CAP/`). It is asked in the writer's own tree because a file refused only at the lane stops every
  other task's work with it.
- `baseline_shrinks`: hundreds of files stood over the bar when the check began, most of them records in `specs/`. Splitting them all
  first would have held the bar back, and leaving them out would have let them grow. A row is a debt, so none is added for a new file.
  A row that names no file is refused because it would hide a file later made at that path.
- `appender_rolls`: whoever runs a tool did not choose the length of its file, so refusing them teaches nothing; the tool has to
  start the next part. The declaration tells the check which advice to print.
- `units_moved_whole`: the parts are read by section and edited in place, and the request holds the GM's words, so no unit is cut or
  reworded, even where that leaves a part over the bar. The check then names that part, and `merge_passes_once` lets it by.
  - After a roll-over the file keeps at most half the bar, `KEEP`, and a part is packed to half, `FILL`, each 10,000 bytes and a
    GUESS: room for filings before the next one, and for a builder to fill in a section. The request's parts are packed to the bar,
    since nobody edits them. The newest unit always stays, except in a request, where every section moves.
  - A repair's section is written into the part that holds its task, so a part can grow past the bar where no split of the file
    reaches it. Its newer units are the ones moved, and their parts are listed right after it, so that the file still reads back
    byte for byte. A request's parts are left out, since nobody writes in them.
  - A plan can be past the bar by its head alone, so its oldest decisions roll the same way.
- `one_writer_rolls`: two trees that each rolled the same file would each make a part of the same number, and their merge would
  conflict. If the bar were asked of those two files, a tree could not file a task until someone else had rolled the plan.
  - `make plan-split` and a tick run by hand still roll in their own tree, so such a conflict is still possible there.
- `row_index_rolled_by_topic`: a reader finds a module through the line that says when to load a part, and no such line can be written
  for rows that share only their age. So a topic stays whole until it alone is past the bar, and is then split one path component
  deeper. The hand-in rolls it because a builder writes the rows by hand and no tool of their own could; the filing does because
  a session can grow an index too, which would else stay over until a hand-in touched that crate. A row that names no path has no
  topic, and stays where it is.
- `ledger_rolled_at_merge`: each tree's append keeps its part within the bar, and only the merge sees both. `merge_passes_once` lets
  such a part by one time, so without the roll-over the next filing was refused for rows it did not write. The rows are written to
  the next part before they leave the first, so a write that fails loses none. A pull's merge is left out because git gives a merge
  driver one path to write, and a second part would be in no commit; the next filing rolls that part over. Why the newest rows
  are the ones moved is not recorded.
- `moved_part_not_grown`: a move adds nothing to a part, and a feature moves each time that it closes. A part let by once, or of one long
  unit, would stop that move until someone cut a finished record.
- `merge_passes_once`: two sides that each append within the bar can merge into a part over it, by nobody's fault. Two copies
  within the bar hold at most twice the bar, `MERGED`, 40,000 bytes: arithmetic, not a measurement. The next change that touches the part
  finds it over the bar at its base, and is refused unless it brings the part back within.
  - It is still needed for a ledger part that a pull merged, and for a part of any other rolling series that a merge fills.
  - The check cannot tell a merge from an append, so one append of that size passes too. `make static` has no base to compare with,
    so there such a part passes for as long as it stands.
