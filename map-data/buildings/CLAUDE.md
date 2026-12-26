# Buildings and compounds

- `drawing.md` - drawing, changing or reviewing a compound or building plan: the scale, the marks, the measures, and the research claims.
- `checklist.md` - before you call a sheet done.
- `new-type.md` - adding a type of building.
- `programs/magistracies.md` - the county magistrate's manor: what each has, its knobs, its sizes and staff.
- `programs/country-shrines.md` - the village district's shrine, the same.
- `types.json` - what every sheet of a type must hold. Edit it and never a program's table: `make building-programs` writes each table
  from it into `programs/<tier>.md`, and `CHECK=1` fails where one is stale. <!-- PROCESS: BUILDING_TYPE_DECLARED_ONCE.table_written -->

A program is what every building of one type shares, the knobs that make two of them differ, and its staff and sizes. Its research is on
[`research/contents.json#compounds`](../../research/contents.json#compounds) (the magistracy) and
[`research/contents.json#religion-and-the-dead`](../../research/contents.json#religion-and-the-dead) (the shrine). A type without a program
gets one before its first sheet. Planned next: a samurai's country estate, a governor's compound, a castle keep.
