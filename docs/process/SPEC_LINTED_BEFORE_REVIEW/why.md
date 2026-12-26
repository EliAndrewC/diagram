Review rounds were being spent on faults a script can see. Twenty spec reviews over two features cost 91 minutes, and at least eight
of their findings were mechanical. The rules hold the faults those rounds kept finding, and each runs before a round is asked for.

**What a figure is.** `figure_pointed`, `figure_keyed` and `unkeyed_not_reviewable` read one definition: a number with a unit of
measure. The units the lint reads are lengths and areas (`ft`, `m`, `km`, `ha`, `mu`, `sq ft`, `px`), times (`ms`, `s`, `min`,
`minute`, `minutes`, `h`), sizes (`MB`, `MiB`, `GB`, `GiB`) and `%`. So a percentage is a figure, and a ratio written `2x` is not. `hours`,
`seconds` and `KB` are not read either. No source says why the list stops at these units, or why a ratio is outside it.
A count with no unit is none, since a rule over every number would fire on ids and counts. A count or a ratio may still be recorded
in `measurements.json`, and `figures_rerun` then runs its command again, though no rule asks for its key.

**`figure_pointed`.** It reads the Summary, the Functional requirements, the Success criteria and the Decisions recorded, and asks for
`R<k>` or a research file's name in the paragraph. When it fires, add the pointer. The Review history and Out of scope sections are
left out; no source says why for either.

**The rules that need a `tasks.md`.** `figure_pointed`, `requirements_matched` and `task_ids_defined` pass a spec that has none, because
a freshly claimed feature is pushed in that shape and the push must take it. `figure_keyed` has no such limit: a first review comes before any task
list, and that is where figures reach a reviewer.

**`withdrawn_gone`.** The scan takes every file git tracks or would keep, whatever its extension, because a Makefile states rules here
too. It stops at four places. Binary files hold no prose. The Decisions recorded and Review history sections exist to narrate a
reversal. The hook fixtures and the `dev/*-log/` directories are verbatim records. The logs now stand under
`.tooling/logs/`, which the hold-out does not yet cover, so a withdrawn text quoted in one is refused: a known fault. The withdrawing
`research.md` itself holds the marker. The marker must open a line, a list bullet aside, or
a sentence describing it would declare one. Its text must hold at least 12 characters and a letter, so that a bare number is never banned
from the tree; why 12 is unexplained, and no source measures it. When it fires, mend the place it names, or lengthen a marker it calls too short.

**`requirements_matched`.** A decision or a task naming a requirement does not cover it. A criterion for the whole feature says
`(spec-wide)`. When it fires, name the requirement in the criterion that covers it.

**`task_ids_defined`.** It reads the open tasks, the ticked ones and every part either was split into, because an archived task is
still the feature's. An id written after another feature's number is that feature's and passes. When it fires, mend the id.

**`figure_keyed`.** It reads the same operative sections, all of `research.md` and the Review history, because seven of the ten stale
figures that prompted it stood in those last two. The value is matched as a number, so a paragraph may round it. What passes
without a key:

- a figure in a backtick span, which is named and not asserted;
- one labeled `observed <YYYY-MM-DD>, method: <how>` in its own sentence or clause, for what no command can produce again;
- in the Review history, one labeled `on round <n>'s own run`, since that section records what a round measured.
A label covers its own clause alone, since a whole list is one paragraph, and a label vouches only for the figure it stands with. A
`varies` entry in `measurements.json` must be a timing, a percentage or a ratio and must name its sample: a count repeats exactly, or the
thing counted changed. `m:<key>` names an entry of the feature's own `measurements.json`, which the harness that measured the figure
writes, never a hand. When the rule fires, run the harness so that it records the figure, or label it. Old specs are not let off: the case
that prompted the rule was one.

**`unkeyed_not_reviewable`.** The reviewer answers `NOT-REVIEWABLE`, lists the figures and reads nothing else, and no round is counted,
because nothing was reviewed. Record or label the figures and ask again. It covers a first review and a later one alike. The
reviewer may still measure for itself: that is how the stale figures were caught. The rule spares it rebuilding a harness.

**`figures_rerun`.** It writes each file back as it was, so it never corrects a record. A moved count means the thing counted
changed, and the spec reviewer returns it as a finding; no source says whether to correct the record or to look for what changed. A
reported timing is worth a sentence in the review and no verdict, and nothing need be mended for it. The rule has no escape:
`make figures` takes no option that lets a moved count pass. A timing depends on the machine as well as the code, so failing on one would
fail correct work. A timing is reported when it moves more than its entry's band, 0.10 of the recorded value where the entry gives none. That default is a GUESS;
the one drift measured beside it was 3.4%. A command that cannot be run again, its harness gone or its words a description, is listed as not measured. `SPEC=specs/open/features/<feature>` narrows it to one feature.

**`run_before_round`.** It stands in the static checks and at the push because an edit under `specs/` runs no code gate, and in `make quick`
because that is asked before a round. `make decide` and `make plan-delta` ask it over the one feature they name, so that a
writer meets there what the push would refuse. A hand-in does not ask it again: it is refused where no green `make builder-checks` stands for
what it hands in. Only `BUILDER_SPEC_LINT=0` on `make builder-checks` skips it, for that run alone; no source says what case it is for, and
the push still asks. The rule also times the checks this lint carries for other decisions: the GM's approval line
(`docs/process/FEATURE_FILED_WITH_GM_APPROVAL/`), damage to a feature's task, plan or archive files
(`docs/process/SPEC_WORKING_FILES_WHOLE/`) and a wait no tool reads (`docs/process/POOL_TREES_KEPT_BUSY/`). `landed_spec_delta` and
`touched_files_whole` set aside their findings alike.

**`landed_spec_delta`.** A rule added after a spec landed would turn a sweep through old specs into a rewrite of them. Findings are compared without
their locations and counted, so a moved line is not new and a second copy of an old fault is. The base is main
at the push. In a builder's checks the named base only picks the touched files, so that a builder is not refused for another staged task's
finding in a file it leaves alone. In a file it does touch, `touched_files_whole` decides, and only `develop`'s findings are set aside.
Where there is no base to compare with, the spec is judged whole.

**`touched_files_whole`.** Only what `develop` holds is set aside: it was judged there, and work is compared with `develop`, never with main. A spec file the work leaves alone is not its to mend.


