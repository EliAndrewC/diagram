A session that needs one function of a file pays for reading all of it. The project had long said files should stay small, and a
report listed the ones that had not; ten had passed 1,000 lines, one of them 4,369, before the bar was made a refusal. So the rule
is a check with the remedy in its message, and the remedy is a shape that lets a reader open less.

- `over_bar_refused`: the 1,000 is the GM's figure, a ruling and not a measurement. Raw lines are counted, blank lines and comments
  among them, because the cost is what a reader loads and not how much logic there is. It is asked at the push as well as in the
  gate so that work which skips the gate cannot land a long file. A builder's own checks do not ask it: it counts as lint, which is
  left to promotion, so a builder first meets it in `make quick` or after the hand-in. Nothing opens it but `reason_in_file`.
- `filing_asked`: the promotion was the first to ask the bar of a file mended by hand and filed. Builders are spared the check as lint;
  a filing is not in their loop and builds nothing, so asking it there costs a read of the changed files. On 2026-12-23 a hand fix that
  took `tool.rs` to 1,032 lines turned the promotion `check-3729` red after 14.8 minutes. A file already past the bar that the filing
  changes is refused too, shortened or not, since the promotion would refuse it the same.
- `every_language_read`: reading a whole file for one part costs the same in any language. A document and data stop outside it:
  pages and Markdown have size checks of their own; for data no source gives a reason. `specs/` is a record of past work, which no
  session loads as code; the hand-made maps under `pool/legacy/` are frozen and must stay untouched; another
  worktree's files are for that tree to answer for. A language is recognized from a fixed list of extensions, and a
  script with any other extension, or none, by its `#!` line. So a file in a language not on the list passes unread only where it
  has no `#!` line, until its extension is added. A document or data that opens with `#!` is still not read: a script saved as
  `.txt` among measurements is a record of what was run.
- `split_into_directory`: a split without an index only moves the cost, since a reader would open every part to find the right
  one. The shape was already the project's own, in eighteen packages, when the bar was made. A shell suite keeps its runner and
  sources its cases from files beside it, and the root `Makefile` includes the files of `scripts/make/`. The refusal falls short
  here: the worked example it names was deleted with the old engine, and its correction is owed.
- `split_never_trimmed`: a file trimmed to the bar meets it again at the next edit. 666 is two thirds of the bar, room to grow, and
  is a guideline no check holds. Nor can the check see a trim: a file cut to 1,000 lines passes like any other.
- `reason_in_file`: cutting up one ordered dataset damages it more than its length does. No tool can judge whether a file is one, so
  the reason must stand where a reader of the file, of its history and of `make audit` meets it. 40 characters is a choice, not a
  measurement: it shuts out a bare word and lets in a sentence. No source explains why the first 40 lines. A marker with a shorter
  reason, or further down, is refused as if absent. A program is not a dataset because its statements run in order; split
  it. The root `Makefile` once held the escape on another ground, that its readers followed no `include`; they do now, and the ground
  went with it.
- `repeating_list_derived`: repeated information does not shrink by being divided, and excusing it keeps the copy. The rule
  is named here because the length check is where such a list is usually met. The
  check cannot tell one: it refuses the file, and its message says which of the three ways applies.
  A row that states a decision, an order of execution, a choice of members or a note found nowhere else, stays; one that could be made from
  the code it points at goes. A safety the list gave becomes a test, shown to fire on a made-up case. The order: count who reads each
  name, since most of a grown list has no reader; test the surface against the file as it stands; derive; run the gate. In `F027`, 3,148
  lines of imports became 63 so.
- `crowded_directory_refused`: past a certain count a shell glob over one flat folder (`grep x dir/*`) no longer fits on a command
  line and fails with "Argument list too long", near 25,000 files at this tree's path lengths. The check fires long before
  that, while a split is still cheap. 5,000 is a GUESS, a fifth of that wall, with no measurement behind it. What a file holds makes no
  difference to a glob, so nothing is left out but git's own folder, other worktrees and `node_modules`. A reader that lists one level would
  silently miss what a split moved down, hence the recursive search. Only the whole-tree check asks it, not its `--delta` form.
- What is not known of `over_bar_refused`: whether 1,000 lines is a good size. No practice of others was looked up and nothing here measured
  what a file's length costs, nor whether bytes, which the bar on documents counts, would serve code better. No date makes that look due.
