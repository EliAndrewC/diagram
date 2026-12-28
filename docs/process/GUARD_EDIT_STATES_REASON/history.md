## 2026-12-01: the permit and the reminder follow the scratch rule (467 T04, 467 T07)

- **Weighed**: a permit for a file in no repository was written into the shell's own directory, where nothing reads it; and a Read of a
  scratch copy said its edit would be refused, which it is not.
- **Taken**: that permit is refused with what to do instead, `permit_an_hour`; a scratch copy's Read is told nothing, `told_on_read`.
- **Rejected**: a store elsewhere for such a permit: the reader finds no git directory for the file either, so it would never take
  effect.
- **Reopens**: the reader finding a permit for a file in no repository.

## 2026-12-01: one list of names (467 T23)

- **Weighed**: a second copy of the list in the builder's hand-in, which could not read the guard's crate, or one list both read. A
  guard file added to one list would be missed by the other.
- **Taken**: one list, `files_held`, the guard's reading kept, since the guard is what an edit meets.
- **Reopens**: a guard file the hand-in and the guard read differently.

## 2026-12-09: the permit and the reminder read the same list (477 T307)

- **Weighed**: the permit and the Read reminder had patterns of their own, and these fell behind when the switches' file moved: the
  refusal named a permit that was then refused.
- **Taken**: both read the one list, `permit_an_hour`, the work budgets left out of both and a `Makefile` below the root out of
  the reminder: see `told_on_read` and `budget_by_its_targets`. The two exemptions from the reminder stood before, and 477 T307
  kept them (its commit, e0fc3ebb53).
- **Reopens**: a refusal naming a permit that is then refused.

## 2026-12-19: every crate under `rust/guard/` held (451 T58, 494 T40, 494 T41)

- **Weighed**: the list left at the paths it named, or following the guards' files as their crate was split. The list matched only
  the old paths, so each split of 494 alone would have freed the guard files it moved (decision 3 of each task's plan section:
  `specs/494-lane-builder-followups-5/archive/plan-done/004-T40-T40.md` and
  `specs/494-lane-builder-followups-5/archive/plan-done/030-T41-T41.md`).
- **Taken**: the list follows the files, `files_held`: `rust/guard/shared/` and its manifest with 451 T58 (2026-11-21), each crate
  under `rust/guard/shared/` with 494 T40 (2026-12-18), and every crate under `rust/guard/` with 494 T41. The old path stays held,
  and the test files stay free.
- **Reopens**: a guard's source moved to a path the list does not match.

## 2026-12-24: where the code falls short of the decision (519 T55)

- **Weighed**: changing a rule to what the code does, or keeping it as decided and filing the difference.
- **Taken**: the rules kept. Filed: 519 T63, a marker already in the replaced text passing for a new reason (`reason_stated`); 519 T65, no
  check holding the root Makefile at no marker since 449 T78 deleted the one there was (`makefile_permit_only`); 519 T64, the
  hand-in's own refusal of a changed guard file with no reason, which no decision records, and the texts that say the work
  budgets take no marker (`budget_by_its_targets`); and 522 T25, a Read of a `Makefile` below the root or of the work budgets
  saying nothing of what an edit needs (`told_on_read`).
- **Reopens**: one of the filed tasks closed by changing the rule and not the code.
- **Measurements**: the guard's firings of 2026-12-10 to 2026-12-23, against the 1,444 tasks landed.
  - `measurements/results/2026-12-24T03-29-54Z/`: 224 refusals for want of a reason, 176 followed by the edit with its reason within the hour; 1,026
    edits on a permit and 555 on a marker; 459 Reads told, but only 36 of the refusals had one of the same file in the 24 hours before.

## Where the code and the text disagreed at the close-out (519 T55, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `budget_text` in `guard_file_hooks.rs` (519 T64): the refusal says the file is written "only by the budget targets - not by an edit", but `judge` passes an edit of it that carries the marker and a reason, and why.md says the refusal is wrong here. `judge` in `guard_file_hooks.rs` (519 T63): `body.contains(TOKEN)` takes any marker in the new text, so one that already stood in the replaced text passes as this edit's reason, as why.md admits. `The conversion's rule sites: found, cited, noted` in `conversion-sites.md` (522 T19): the pitfall's list of guard files reads as whole but names only the root Makefile and leaves out scripts/hooks/l7r-guard.sh, scripts/hooks/l7r-hook, switches.json, work-budget.json and the other crates under rust/guard/. `cli` in `guard_file_hooks.rs` (522 T21): for work-budget.json `!grantable` prints "is not a guard file, so its edits need no permit", but the file is on the guard list and a plain edit of it is refused. `judge` in `make_only_hooks.rs` (522 T22): the `guard-edit-ok` branch passes any command with a reasoned trailing comment, the root Makefile's among them, and the `guard-write` refusal offers that comment with no exception for it.
- **Taken**: the text stands, decided before the conversion ("or the `GUARD_EDIT_OK` marker with a reason, the root Makefile taking only the permit"; "An edit of a guard file states its reason first"; "any `Makefile`, `scripts/**/*-hooks.sh`, `.claude/settings.json`, `tests/rolls.py`, `docs/settings/switches.json`, `docs/settings/work-budget.json`"; "The guard files (`held`, read by `make_only_hooks.rs` for the shell route too): any `Makefile`, ... `docs/settings/work-budget.json`"; "the ROOT MAKEFILE takes only that"), and the code is to follow, filed as 519 T64, 519 T63, 522 T19, 522 T21, 522 T22.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session with a table edit no budget target makes is told that no edit passes, though the marker would; a wrong write passes: an edit around an old marker weakens a guard with no reason of its own, and the log records the old one; a converter citing a site in an unlisted guard file makes a plain write and is refused once; a session that asks for a permit is told to edit freely, then is refused at the edit; a wrong write passes: a shell write of the root Makefile goes through on `# GUARD_EDIT_OK: <reason>` with no permit, and can put markers in the file that no check finds.
- **Reopens**: a budget figure is found changed by a marker edit without the GM's words, so that telling sessions of the marker for this file did the harm (519 T64); edits that kept an old marker are read back from the guard log and the old marker's reason is found to be the true reason for each new edit (519 T63); a file in the old list, such as `scripts/hooks/l7r-hook` or a Makefile below the root, is found to take a citation line by a plain write with no refusal (522 T19); work-budget.json leaves the guard list, so that a plain edit of it with no reason is meant to pass (522 T21); a needed root Makefile change is found that only a shell command can make, so that the permit followed by the Edit tool cannot carry it (522 T22).

## 2026-12-24: a marker that already stood is no new reason (519 T63)

- **Weighed**: counting markers, as the root Makefile's rule does, against comparing their words.
- **Taken**: the words (`reason_stated`). A marker the replaced text held word for word is passed over, for a Write against the file on
  disk; one added or reworded is the edit's own reason, and is the one logged. By a count alone, a session that put its own reason
  in an old marker's place would be refused for giving none.
- **Reopens**: an edit logged under a marker whose words changed without giving a reason for that edit.

## 2026-12-24: the shell route holds the root Makefile to its permit (522 T22)

- **Weighed**: refusing every commented command that names the root Makefile, or only one whose write the guard places on that file.
- **Taken**: the second, `makefile_permit_only`: `make_only_hooks.rs` refuses such a write with the comment or
  without, a live permit or none, and names `make guard-edit` and the Edit tool. A Makefile below the root keeps the comment.
- **Rejected**: the first: the comment is also the way past a refusal that fired on correct work, and a command that only reads or
  mentions the file would have had none.
- **Reopens**: a root Makefile write the guard cannot place found passing on the comment; or a needed change of the file that only a
  shell command can make.

## 2026-12-25: the files the Makefile includes are held as it is (S1813)

- **Weighed**: when the root Makefile's targets moved into `scripts/make/*.mk`, holding those files by the permit, or leaving them to
  the marker or free, as other files are.
- **Taken**: the permit, for the edit and the shell write alike (`files_held`, `makefile_permit_only`): the recipes held before the move
  are the same recipes after it.
- **Rejected**: leaving them free, or to the marker: the move alone would have put every recipe outside the rule.
- **Reopens**: a needed change of one of these files that the permit and the Edit tool cannot make.

## 2026-12-26: the scratch kept in the git directory (S1208)

- **Weighed**: `/tmp/l7r-check` and `/tmp/l7r-pass` became links into `.git/l7r-tmp-kept`, so a copy of a guard file in a check bundle
  resolves to a path in the project tree, and its edit would have been refused.
- **Taken**: `scratch_free` reads that folder as scratch; a worktree of a project repository in it stays held.
- **Rejected**: judging by the path as written, since a scratch link into a tree would then free that tree's guards.
- **Reopens**: a guard file that lives in that folder.

## 2026-12-26: a test reads the Makefile and its pieces for a marker (S1296)

- **Weighed**: a further attempt after feature 170 amendment 1 and 522 T22, not enough because the first was a Python test that 449 T78
  deleted with none put in its place, and the second refuses only a shell write the guard can place on the file.
- **Taken**: a test of the guard's own suite reads the root Makefile and each `scripts/make/*.mk`, and fails naming the line of a marker
  (`makefile_permit_only`). The rule is unchanged.
- **Reopens**: a marker found in one of these files on `develop`.

## 2026-12-26: a guard file named in the data a program writes elsewhere (S1330)

- **Weighed**: a further attempt after 451 T75, 451 T118, 467 T11, 467 T17 and 470 T23, not enough because each named one use of a
  literal that is a read, or blanked text that only quotes a path; a path in a tuple or a directory joined into data was neither. One
  more such use, or asking where the program's writes land.
- **Taken**: the second, `shell_route`: where every write goes to a path the program spells, and none is a guard file, its other strings
  are data. Three writes of a decision's `ident.json` were refused on 2026-12-24; of 30 refused commands judged again, those 3 pass.
- **Rejected**: one more use: the list of uses has no end. A program with any write the reader cannot place is refused as before (one through its
  own function: S2056).
- **Reopens**: a guard file written by a Python program that this reading let through.

## 2026-12-26: a script judged by what it changed (S1399)

- **Weighed**: a further attempt after 449 T227, 451 T87, 522 T22, S1399 and S2173, not enough because the first three read a path only
  where the text spells it in one piece, and the last two look only after the write. S1363's program held `G='rust/guard/'` and handed
  `G+'command_rules/..'` to its own function; five guard files were written with no reason given. One more form read, a join read as the
  path it makes, or S1399's look alone.
- **Taken**: the second, `script_judged_after`: a command that starts a script leaves a mark of how each tree it names stands, and git is
  asked afterwards which guard files changed. The shell route stays before it, since it stops the write.
- **Rejected**: one more form: a shell or Perl script file is not read at all, and the ways to build a path have no end. Putting the file
  back: the edit is most often right, and only its reason is missing.
- **Reopens**: a guard file changed by a script and not told: one in a tree that neither the command nor its script names, or one written
  after the call moved to the background; or a file told of that another writer changed, such as `make format` in the same command or
  another builder in a tree the script names.

## 2026-12-26: the patterns are compared with the list (S1760)

- **Weighed**: a further attempt after 449 T227, 467 T23, 477 T307, 494 T41, S1399, S2173 and commit a62fdbf032, not enough because of a plain bug:
  the shell guard's patterns, kept for what the reading of a command's writes cannot see, name the guard files a second time, and nothing
  compared the two. The commit that made `scripts/hooks/l7r-kept.sh` a guard file on 2026-12-24 left it out of them. The name added
  alone, the patterns built from the list, or a test that compares the two.
- **Taken**: the name and the test, `shell_route`: every guard file of the tree is asked of the patterns. An in-place `sed` under
  `find -exec` or through a variable set to a command's output, and a `uv run python` program, had passed for this file alone.
- **Rejected**: building the patterns from the list: it judges a whole path, and the patterns look for a name inside a command's text.
- **Reopens**: a guard file that the list holds and the patterns leave out.

## 2026-12-27: the look after a script goes where every guard file stands (S2173)

- **Weighed**: a further attempt after 477 T307 and S1399, not enough because each guard had a list of places of its own, and nothing
  held it to the one list. S1399's look asked git about `docs/settings`, a link since 2026-12-25, and git reports nothing for a file behind
  a link; the work budgets moved on 2026-12-27 to a path it never asked about. A script's write to either was not told.
- **Taken**: `script_judged_after` stands as it was; its places stand beside `files_held`'s list, and that list's test fails for a held file
  under no place.
- **Rejected**: asking git about the whole tree, with no list: about 160 ms an ask against 52, twice for each command that starts a script
  (measured 2026-12-27). So a `Makefile` below the root, which no tree has, is not looked for.
- **Reopens**: a guard file that `files_held` names and a script changed untold in a tree the look went to.

## 2026-12-27: a guard file's path joined from pieces (S2099)

- **Weighed**: a further attempt after 449 T227, 451 T87, S1399 and S2173, not enough because the first two read a path only where the text
  spells it in one piece, and the last two look only after the write. S1363's program held `G='rust/guard/'` and handed `G+'command_rules/..'` to its own
  function; five guard files were written with no reason given. One more form read, a join read as the path it makes, or S1399's look alone.
- **Taken**: the second, `shell_route`: each join of literals, by `+`, `/`, an f-string, `Path` or `os.path.join`, is read as one literal
  before every other reading. With a computed piece it counts only where it reaches a write. Of 63,495 commands of a week, 20 are newly
  refused; 19 of them write a guard file and 1 only reads one through git.
- **Rejected**: S1399's look alone: it tells of a write already made, and this rule stops one. Every join with a computed piece: 5 more
  commands that only read the guards' files would be refused.
- **Reopens**: a guard file written by a Python program through a join that this reading let through; or, of its refusals, more than 1 in 10
  of programs that write no guard file.

## 2026-12-27: a guard's source in a builder's tree is asked its reason once (S2220)

- **Weighed**: a further attempt after 164 FR-005, 449 T227, T229, 467 T23, 494 T41, S1399, S2099 and S2173, not enough because each asks the reason
  at the write, where the hand-in asks it again of the same file; but 164 FR-005's notice comes at the Read tool, and builders read by the
  shell, and 467 T23 made the two readings alike and left both asking. 0.38 calls a builder were refused over 355 builders, 0.45 over 29 small tasks. Telling builders of the comment beforehand; or leaving the reason to the hand-in, which asks it anyway (519 T64).
- **Taken**: the second, `builders_source_at_hand_in`, for the sources under `rust/guard/` alone. Of the 144 refused commands kept in the
  transcripts, asked again of the changed guard on 2026-12-27, 97 pass and 47 are still refused, most for the Makefile and its pieces.
  It narrows the round arbiter's ruling `ask:449-guard-sources-held` (449 T229) for a builder's trees: that ruling held the sources so that
  no edit weakens a guard unsaid, a week before the hand-in began to refuse one with no reason (451 T394, 2026-11-26).
- **Rejected**: telling them beforehand: the card and the notice of a Read say it already, and 85 of 143 refused commands were sent again
  with nothing but the comment added. Freeing the Makefile's pieces too: a recipe acts in the tree at once, and its comment hazards are
  looked for at the edit.
- **Reopens**: a guard's source found changed on `develop` by a commit with no reason; or hooks that run a builder's own guards.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2220-builder-turns/results.md`.

## 2026-12-27: a guard file named from where the shell stands (S2109)

- **Weighed**: a further attempt after 449 T227 and S2099, not enough because of a plain bug: a command's writes are looked into only where its
  text holds part of a guard file's path, and `sed -i .. command_rules/src/lib.rs` run from `rust/guard` holds none. S2099 left it, since
  a Python program that stands among the sources was refused for a word such as `','`, read as a file there. The directory read alone,
  or the misreading mended with it.
- **Taken**: the second, `shell_route`: a command that starts in `rust/guard`, or goes to it, is looked into; a program there is judged by the
  files it names, a word with no extension being none, and no longer by the directory it stands in. Of 5,637 commands of a week that
  start there, go there or run a program after a `cd`, 8 are newly refused, each a guard file's write, and 6 are freed, none of them one.
- **Rejected**: the directory alone: it also refused programs that only move a test, or list files.
- **Reopens**: a guard file written from inside `rust/guard` that this reading let through, a path the program takes from its arguments
  apart; or, of its refusals there, more than 1 in 10 of commands that write no guard file.

## 2026-12-27: a path joined from pieces in Perl, Ruby or Node (S2114)

- **Weighed**: a further attempt after 449 T227, 451 T87, S1399, S2173 and S2099, not enough because the rule was too loose: S2099 taught the
  reading Python's joins alone, and left these three languages said and filed. A reader of joins for each language; the program written in Python's spelling
  and given to the one reader there is; or S1399's look after the command alone.
- **Taken**: the second, `shell_route`: Perl's `.` and `"$G/x"`, Ruby's `"#{G}/x"`, Node's template strings, `+` and the calls that join a path. Of
  3,552 commands of a week that run one of the three, none is newly refused, and no verdict changed.
- **Rejected**: a reader for each: three more copies of one rule to keep alike. S1399's look alone: it tells of a write already made.
- **Reopens**: a guard file written by such a program through a join that this reading let through; or a refusal of one that writes none.

## 2026-12-28: a guard file's path made from a template (S2113)

- **Weighed**: a further attempt after 449 T227, 451 T87, S1399, S2173 and S2099, not enough because the rule was too loose: S2099 read the joins
  it had seen, and left aside a path made by `%` or `.format`, which passed with no reason given. The template read as an f-string's pieces, or
  left to S1399's look after the command.
- **Taken**: the first, `shell_route`: the template's texts, with the value put in each place, or a computed piece where the program does
  not spell it. A template in a name, a parameter or a list is each one the program binds to that name, else each it holds. As for a
  join, a computed piece counts only where it reaches a write. Of 4,362 program texts holding a `%` or a `.format` in a week of commands
  (measured 2026-12-28) none is newly refused, and the 337 that named a guard file name one still.
  One correct write that S2099's reading refused passes now: `f'rust/gate/crates/{c}/src/lib.rs'` in a program that holds `'rust/guard/'`,
  which was tried in the open place though it starts the path over.
- **Rejected**: the look alone: it tells of a write already made, and this rule stops one.
- **Reopens**: a guard file written by a Python program through a template that this reading let through; or a program refused for a
  template's path that it does not write.
