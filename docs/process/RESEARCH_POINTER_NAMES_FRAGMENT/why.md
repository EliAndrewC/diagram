The record's pages are built from one file a question and are never committed, so a link to a page names nothing in the repository and
a session that follows it finds no text. The file is where the research is kept, so the pointer goes there.

**`source_named`** - A section stands for a whole topic where no one question does; it is an entry of `research/contents.json` and has no
file of its own. The build's own code and its tests may name a built page, since the build must name the pages it writes, and so may the few
documents that say where the site is built (`SITE_NAMED` in `research_pointers.rs`). The rule covers
all other tracked files, since a reader follows a link from any of them. A pointer to a built page is refused, and there is no escape. What
to do: name the question's file, the section or the source the page was built from. The site's directory, `research/site/`, may be named
anywhere, and so may a page's pattern, `<heading id>.html`: neither is a page to follow.

**`pointer_resolves`** - A question renamed or renumbered by hand strands every pointer to it, and nothing else would say so. A pointer that
does not resolve is wrong whatever its reason, so there is no escape. What to do: find the question by a glob on its heading id under
`research/questions/` and name its file in full. A name shortened with dots is read as a file and refused. A source whose file moved in the registry is found by its key, the name
after the number, and the refusal prints where it is now. A page not landed yet is named
by its number in words, except in the files `records_not_asked` leaves out. A name that ends its sentence is read
without the full stop, and a name under `research/questions/` with no four-digit number is looked up too, and so refused; one holding a
brace, a `$` or a backslash is a template in code and names no file.
A modal's `Entry:` is asked here as any line is; what else it owes is `docs/process/MODAL_ENTRY_DRIFT_CHECKED/`'s.

**`retired_refused`** - The record's layout changed, and work begun before the change still arrived with the old forms. The refusal looks each
up in `research/moved-303.json` and prints the new name, so the fix is to write what it says; there is no escape. A page's name before a number is refused only where the mapping holds that pair, because prose can put
such a word before a number that is no question, and a number with a decimal is a quantity. A `PAGE=`/`SECTION=` pair whose number names
no question passes in a file under `specs/`, where it is history, and nowhere else, where a live file using it is out of date. The
directories the record has today, the download list's `research/to-download/` among them, are no retired form. A retired path that ends its sentence
is refused as any other.

**`root_read`** - Other directories are named `research` too, a crate's and a web site's among them, and reading those as the record refused
true lines. A root is nothing before `research/`, dots alone, a shell variable, the repository's directory, one of its worktrees, or its
GitHub page. A line refused that is no pointer is a fault of this rule: file it.

**`test_record_apart`** - A test of the record's tools writes a small record in a scratch directory, whose question numbers exist nowhere
else. Where such tests stand is listed in the check (`FIXTURES` in `research_pointers.rs`), and a new test elsewhere is refused until its
place is on the list. A directory there allows only the tests under it: a file in a `tests/` directory or named `tests`, `<x>_tests`,
`testkit` or `selftest`, and the lines of an inline test module. The tools' own code beside them is asked like any other, its comments
and its strings, because a reader follows a pointer there too. A listed file is allowed whole: a test module whose name does not
say it is one is listed so. A self-test built into a tool goes in a `selftest.rs` of its own. A retired form is still refused in a test, since one
using it for any other reason is out of date; the files whose test data is the retired form itself, to prove it refused, are a second
list (`REFUSAL_DATA`).

**`records_not_asked`** - A reader follows a link in a document; these are no such documents. The words kept are the GM's (a `request.md` or
its parts, a source block, a quotation of him), a reviewer's recorded verdict (the claims index's notes and the review ledger's rows among them), commands kept as they ran, and the log of source reads,
`research/source-attempts.jsonl`, which quotes word for word what each read sought, old question numbers among them, so none of it is a
pointer; to mend a pointer there would change what was said. A README is the GM's to change, so its wrong links are offered to him.
The mapping of old names lists retired forms because that is its job. A brief or an arbiter's ruling is written while a page is still in its
checks, so it truly names a file that lands later. The price is that a dead link in any of these is not reported. The line stops at those two
kinds of session record: a feature's spec, plan and tasks are documents a reader follows, and no refusal of one for a page not landed was on record.

**`anchor_stable`** - The file's name is made from the heading id, so one cannot change without the other. The move takes the question's notes,
originals and drawing page with it, and rewrites the record's own links, its `about:` lines, `confusables.json`, the mapping of old
names and the pointers of every tracked file outside `research/`. It refuses rather than guesses: a source that is no question's page, a
name of another form, or a number another question has (`make reserve KIND=question` gives a free one). A move made by hand is found by
`pointer_resolves`. Regrouping questions moves no file.

**`asked_before_main`** - The push asks as well as the gate because a change to documents alone can reach main by a route that runs no gate.
The self-test runs first so that a check which no longer refuses anything is not taken for a clean tree. A self-test that fails is a
refusal of its own at both, whatever the check then says. A filing of specs alone reaches develop with no gate either, so its feature's
directory is asked then, and held back for a wrong pointer it brings; one that stood there before holds nothing.
