The guards can be weakened by editing them, and that is the one way round them that shows nowhere. No rule can stop a session that
holds a shell, so this one does not try: it makes such an edit deliberate, with its reason on the record.

- `reason_stated`: the refusal sorts the cases: mending a guard that fires on correct work, and adding a guard or an operation,
  are legitimate; making a guard stop blocking something wanted is what the rule is there to catch. The same edit made again with
  its reason passes, and the guard log records it (`guard-permit` or `guard-edit-ok`, listed by `make guard-log
  GUARD=guard-file`); the reason belongs in the commit message too. There is no other escape. The size of a sufficient reason is
  `GUARD_ESCAPE_STATES_REASON`'s. The rule reads the Edit and Write tools, for no reason a source gives. A marker the
  replaced text already held gives an earlier edit's reason, so it does not pass a new one; new words in it do.
- `files_held`: the list is what decides whether a guard fires: its code and data, its hook entries, and the settings and targets
  it guards. The guards' sources and data are held because what a guard refuses is written there. Tests and suites are free
  because they decide nothing a guard refuses. Agent files are free because editing one starts no expensive run, and a prompt
  there would hinder improving the reviewers. The gate scripts (`scripts/gates/`) were never on the list, for a reason no source
  gives. The list is matched by name wherever the file stands, so `/Makefile`, where the shell reading puts a path it cannot
  place, and the user's own `~/.claude/settings.json`, which registers hooks, are held. `tests/rolls.py`, the roster of rolled
  test maps, has since been deleted; its name does no harm on the list.
- `scratch_free`: a builder's fixture or preview copy guards nothing, and refusing it stopped correct work.
  Links are resolved, so a scratch link into a project tree is that tree's. A git
  worktree in scratch of a project repository stays held, since its commits reach that repository. A `$TMPDIR` of `/`, the home
  directory or a place holding it counts for no scratch, for no reason a source gives.
- `builders_source_at_hand_in`: hooks run `develop`'s guards, so a guard's source in a builder's tree guards nothing until it lands, and
  the only way for it to land is the hand-in, which asks the reason for the commit's message. A refusal before that asked the same thing a
  second time, and the whole command was sent again for it. The Makefile and its pieces are free there too, though a recipe acts as soon as
  it is written: a permit's reason held one back no longer than the next call, and what a recipe comment would run is read from the
  command and from the file it leaves (`RECIPE_COMMENT_NEVER_RUNS.shell_write_read`). The settings' hook entries, `scripts/hooks/` and the
  switches act on the session itself as soon as they are written, so they stay held; a weakened guard's source is seen in the commit, where its reason stands.
- `permit_an_hour`: a permit keeps the reason out of the file, where a marker outlives its edit. It is kept in the git directory of
  the file's tree, so an edit in another tree wants its own. The 60 minutes (`PERMIT_SECONDS`) are a GUESS: no source gives a reason
  for them. After them the edit is refused again; run `make guard-edit` again. A file in no repository has nowhere to keep a
  permit: a guard file there takes the marker in the edit, and a scratch copy needs nothing.
- `makefile_permit_only`: every session reads the root Makefile, and most of its lines had become such markers, some no longer
  true. Other guard files may keep the marker, since their comments document their code. An edit that keeps a marker
  it replaces adds none and is not refused for it. The files the
  root one includes hold the targets that stood in it, so they are held as it is. The rule has no escape: take the marker out, run `make guard-edit
  FILE=<the file> WHY="<reason>"` and make the edit again. A shell write the guard cannot place on
  the file could still leave a marker there, so a test reads each of these files and fails on one.
- `budget_by_its_targets`: the budgets change on a review's verdict or the GM's own words, which the targets check and an edit
  cannot. An existing figure is changed with `make budget-change PHASE=<stage> TO=<ops> WORDS="<the GM's words>"`, and a first one is
  set with `make budget-set`. An edit carrying the marker and a reason still passes, as was decided when the file joined the list. The
  marker is for an edit of the table that the budget targets do not make, never for a figure they set or change. The Edit
  tool's refusal wrongly says the file takes no marker.
- `told_on_read`: a refusal was nearly always followed by the same edit with the marker added, so the lesson is given before the
  edit is written, where it costs less. It is a notice and refuses nothing. It reads the Read tool alone, for no reason a source
  gives: a file read by a shell command is told nothing. Nothing is told of a scratch copy, whose edit passes. The code
  falls short for two guard files, which are told nothing: a `Makefile` below the root, for which the root's text would be wrong,
  and the work budgets, whose refusal names their own targets and not `make guard-edit`. An edit of either is refused once with no
  warning before it.
- `shell_route`: a write from a shell would otherwise pass by the Edit and Write tools' guard. What to do instead is
  `make guard-edit` and then the Edit tool, or, for a write that stays in the shell, the same command ending in a comment,
  `GUARD_EDIT_OK: <reason>`; no source says when a shell write is to be preferred to the Edit tool. The comment is not for the
  root Makefile, which takes only the permit and the Edit tool (`makefile_permit_only`): a shell write of it is refused with the
  comment too, wherever the guard can place the write on that file. One it cannot place still passes on the comment, since the
  refusal there may be a fault. A marker inside the text written does not count, since a guard file may hold one
  already. A path is read from where the shell stands, so one that names only its end is found too, but not one a program takes from its
  arguments. A path that a Python, Perl, Ruby or Node program joins from pieces, or that a Python program makes from a template by `%` or
  `.format`, is read as the path it comes to; one kept in a list that it builds in a loop is not. A command that names only a directory or
  a glob is judged by the files behind it (`rm -r scripts/make`, `cp /tmp/x.mk scripts/make/`, `cp -r`, `rsync`, `find -delete`). An archive
  unpacked there or a patch is left to `script_judged_after`, since it names its files only inside. So is judged a git command that removes, renames, cleans away or puts in place another commit's file. A permit for the file
  passes that command, since the Edit tool can neither remove nor rename one. A guard file
  named in the text of a Perl edit (`perl -pi -e 's/a/"Makefile"/'`) is not a write of it: the files edited are the command's arguments. A name fed through `xargs`, or a target in
  a variable that a search fills, is not seen, because the command is read before it runs; `script_judged_after` tells of it
  afterwards. A command naming `CDPATH` or `worktree add` is judged by the names alone, scratch included, since either can
  make a path that looks like scratch a tree's and the walk cannot yet see where its writes land: a fixture `Makefile` written in
  scratch by such a command is refused.
- `script_judged_after`: what a command changed can be asked of git once it has run, whatever way its files were listed. A refusal
  beforehand would stop every sweep that lists its files by a search, and most touch no guard file. The hand-in asks a reason too, but
  for one file among many, long after the command, and a sweep outside a builder's tree has no hand-in. A patch applied
  and an archive unpacked are told of too, by the time the file came to its place, since an archive gives it its old date. What a merge or a
  stash brings is not: some commit or edit made that change, and its reason was asked then.
