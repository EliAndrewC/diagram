The guards can be weakened by editing them, and that is the one way round them that shows nowhere. No rule can stop a session that
holds a shell, so this one does not try: it makes such an edit deliberate, with its reason on the record.

- `reason_stated`: editing a guard is legitimate work, so the edit is asked for a reason and never forbidden. The refusal sorts the
  cases: mending a guard that fires on correct work, and adding a guard or an operation, are legitimate; making a guard stop
  blocking something wanted is what the rule is there to catch. The same edit made again with its reason passes, and the guard log
  records it (`guard-permit` or `guard-edit-ok`, listed by `make guard-log GUARD=guard-file`); the reason belongs in the commit
  message too. There is no other escape. The size of a sufficient reason is `GUARD_ESCAPE_STATES_REASON`'s. The rule reads the Edit
  and Write tools. The code falls short in one case: a marker that already stood in the replaced text passes for the new
  edit's reason.
- `files_held`: the list is what decides whether a guard fires: its code and data, its hook entries, and the settings and targets it
  guards. The sources were added when the guards were ported out of the held scripts, since an edit of them could then
  weaken a guard unseen. Tests and suites are free because they decide nothing a guard refuses. Agent files are free because
  editing one starts no expensive run, and a prompt there would hinder improving the reviewers. The gate scripts
  (`scripts/gates/`) were never on the list, for a reason no source gives. The list is matched by name wherever the file stands,
  so `/Makefile`, where the shell reading puts a path it cannot place, and the user's own `~/.claude/settings.json`, which registers
  hooks, are held. `tests/rolls.py`, the roster of rolled test maps, has since been deleted; its name does no harm on the list.
- `scratch_free`: a builder's fixture or preview copy guards nothing, and refusing it stopped correct work.
  Links are resolved, so a scratch link into a project tree is that tree's. A git
  worktree in scratch of a project repository stays held, since its commits reach that repository. A `$TMPDIR` of `/`, the home
  directory or a place holding it counts for no scratch.
- `permit_an_hour`: a permit keeps the reason out of the file, where a marker outlives its edit. It is kept in the git directory of
  the file's tree, so an edit in another tree wants its own. The 60 minutes (`PERMIT_SECONDS`) are a GUESS: no source gives a reason
  for them. After them the edit is refused again; run `make guard-edit` again. A file in no repository has nowhere to keep a
  permit: a guard file there takes the marker in the edit, and a scratch copy needs nothing.
- `makefile_permit_only`: every session reads the root Makefile, and most of its lines had become such markers, some no longer
  true. Other guard files may keep the marker, since their comments document their code. An edit that keeps a marker
  it replaces adds none and is not refused for it. The rule has no escape: take the marker out, run `make guard-edit
  FILE=Makefile WHY="<reason>"` and make the edit again. The code falls short of "the file holds none": no check reads the
  file for a marker a shell write put there.
- `budget_by_its_targets`: the budgets change on a review's verdict or the GM's own words, which the targets check and an edit
  cannot. An existing figure is changed with `make budget-change PHASE=<stage> TO=<ops> WORDS="<the GM's words>"`, and a first one is
  set with `make budget-set`. An edit carrying the marker and a reason still passes, as was decided when the file joined the list, though
  the refusal does not say so.
- `told_on_read`: a refusal was nearly always followed by the same edit with the marker added, so the lesson is given before
  the edit is written, where it costs less. It is a notice and refuses nothing. It reads the Read tool alone, for no reason a source gives: a file
  read by a shell command is told nothing. Nothing is told of a scratch copy, whose edit passes; of a `Makefile` below the
  root, for which the root's text would be wrong; or of the work budgets, whose refusal names their targets.
- `shell_route`: a write from a shell would otherwise pass by the Edit and Write tools' guard. What to do instead is
  `make guard-edit` and then the Edit tool, or the same command ending in a comment, `GUARD_EDIT_OK: <reason>`; a marker inside the text written
  does not count, since a guard file may hold one already. A name fed through `xargs`, or a target in a variable the command
  does not set, is not seen, because the command is read before it runs.
