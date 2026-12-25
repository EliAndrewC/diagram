The hand-in refuses a conflict with `staging`. A builder who met it there had already compiled and tested, and did both again once it was
resolved. Before the compile is the last moment that second round can be spared.

- `conflict_refused`: it covers each command a builder compiles by, since any compile is one the resolution will owe again. A
  `make builder-checks` that compiles nothing is not asked, for it has nothing to spare.
- `hand_in_question`: another question would refuse work the hand-in takes, or pass work it stops. Only the paths that both the work and
  `staging` changed are read, and a file git merges by keeping both sides' lines is not read at all: reading everything took the ask past
  its limit.
- `handed_in_trees_asked`: the other trees' work does not go onto `staging`'s tip by this hand-in, so its answer would say nothing of them.
- `resolution_tested`: `staging` can move again while a builder resolves, and a refusal then would leave the resolution in hand untested.
  `make builder-checks` still refuses, being the last check before the hand-in.
  The mark read is the copy of the work that a stopped hand-in keeps for its next run. No source says why that mark was chosen; it stands
  exactly while there is a resolution to test.
- `silence_refused`: a git question that takes more than 10 seconds means something is badly wrong, which going on would hide, and so
  would a longer limit. The 10 s is a GUESS that the GM kept; no source says how it was first chosen. The refusal lists each step's
  seconds so that the slow one can be mended. An ask cut off has not said whether the tree is
  resolving a conflict, so there it refuses too; no source weighs that case. The code still falls short: some asks pass 10 s
  through the check's own slowness, on work
  that has no conflict to answer for.
- `unaskable_goes_on`: the hand-in asks again, so a conflict missed here is still caught. Why a failure passes where silence is refused is
  not recorded.
