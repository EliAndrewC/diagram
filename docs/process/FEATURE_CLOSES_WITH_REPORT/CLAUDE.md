No route closes a feature without its report and the measurements other specs carried to it

- `every_route_asks`: the last `make tick` of a feature, `make gm-reviewed` where the GM's box is its one open box, and the push
  of each touched feature that reads closed (every task ticked, or a status line opening `Done`, `Superseded by` or `Withdrawn`)
  ask one check, `karo-gate close-check`, and are refused with its reasons. Pay what each reason names, then run the route again.
  Promotion asks the same of each feature its batch turned to closed: `develop` stays where it is, nothing is ejected, and one line
  names the feature, the change that closed it and the reasons. Pay them in the coordinator's tree, then `make file-staged`.
- `report_stands`: a feature with no `report.md` in its directory may not close. `make feature-report F=<n> WRITE=1` writes it.
- `hand_in_writes_report`: a hand-in or a `make tick` of a feature's last open task writes the missing `report.md` before it ticks, so its
  one commit holds the ticks and the report, whatever box for the GM's review stands. A report that cannot be written refuses the
  hand-in or the tick, with no escape: run the command of `report_stands`, mend what it says, and run it again.
- `last_task_moved_away`: a `make task-move` that takes a feature's last open task away closes the feature: it writes the report, asks
  the check and moves the folder, all staged for `make file-staged`. With none of its tasks done it stays open, said.
- `unclosed_said`: a feature with no open task, no row waiting on the GM and something still owed stays open, and is said to the session
  with what it owes: by the lane's `owed` line after a hand-in, in the command's own output after a `make tick` or `make task-move`,
  and as a fault at the end of `make open-features`. Pay it, then `make open-features SETTLE=1` and `make file-staged`. A feature that
  never had a task reads `not begun` there and is no fault.
- `carried_key_held`: a spec's `` `Carried: SC-<nnn> -> <feature> <key>` `` holds that feature open until its
  `measurements.json` has the key. Measure it and add the key, or amend the declaring spec, reviewed like any amendment.
- `earlier_closed_exempt`: a feature that closed before the report existed is not asked: it stands in `specs/closed/features/`, its number is below 375 and
  it has no `report.md`. The folder alone lets nothing off, since a feature that closes now is moved there before the push asks.
- `withdrawn_unbuilt`: a feature whose status line opens `Withdrawn` and that never had a task owes only the GM's words in its
  `request.md`, on lines opening `>`: no report, carried key, implementation check or tooling fix is asked. Quote them there. One that has a `report.md` owes nothing more.
- `push_escape`: `CLOSE_OK="<reason>"` on the push or on `make land` skips the check there; the push records it. The reason is
  two words or more and eight characters: both refuse a shorter one, so state it in full or leave `CLOSE_OK` out. The tick, `make gm-reviewed` and promotion have no escape.
- `large_report_cut`: a report past 20,000 bytes is written as an index and parts under `report/`; a section past `INLINE`
  (16,384 bytes, a GUESS) moves to parts. Nothing is refused, so there is no escape.
- `follow_up_held`: an implementation check owed (`RESEARCH_CLAIMS_CHECKED.closes_checked`) is no reason once an open standalone task
  holds it, by a line ``- Holds: `F<feature> question <NNNN>` - <what is owed>``. A hand-in, `make tick` and `make gm-reviewed`, where nothing
  else refuses the close, file that task themselves: one documentation task a feature for a builder, and where claims are written and owe
  only their check, one for the session, held from the builders (`ON=session`), who are refused the claims round. The push, promotion and `make file-staged` only
  read, and refuse a check no task holds: run `make impl-check F=<n> FILE=1`, which files it.
- `lookup_let_go`: a hand-in or a `make tick` that leaves nothing open in its feature but tasks that only look something up makes each
  of those a standalone task, and the feature closes. Such a task has `Research` as its one type, a kind of `docs/` or none, and `physical` or
  `sources` in its `research` field. A move that is refused refuses the hand-in, with no escape: mend what it names and hand in again.
  After a `make tick` it leaves the box ticked and names the commands that finish it. A lookup that a builder's tree or a waiting
  hand-in holds keeps them all in the feature, which is said: its own tick or hand-in lets the rest go.

The same check gives one more reason, which no task can hold: an open tooling fix
(`docs/process/ROUND_ARBITER_RULES_AT_TRIPWIRE/`, `fix_held`).
