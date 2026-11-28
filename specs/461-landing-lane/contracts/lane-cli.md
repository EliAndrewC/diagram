# Feature 461 contract: the lane's commands

Load this file when: building or calling the lane's or the hand-in's commands (`plan.md` D2, D3, D9).

Each is a Makefile target over `scripts/gates/l7r-gate.sh`. Exits: 0 done, 2 refused (every reason printed together, each with the
command that fixes it), 1 an error the command could not handle (its cause printed).

| target | runs | where | prints | exit |
|---|---|---|---|---|
| `make builder-done T= F= MSG= [GUARD=]` | `l7r-gate land --hand-in` | the builder's pool tree (the registry finds it) | the hand-in's ref, the next dispatch, `handed in to the lane (make lane for its place)`; on a refusal, every reason and its fix | 0; 2 refused (a stopped apply leaves its conflict in the tree and names the files) |
| `make lane-start` | `l7r-gate lane start` | anywhere in the clone | the runner's pid, new or already running | 0 |
| `make lane` | `l7r-gate lane status` | anywhere | each waiting hand-in, the open batch and its state, the last landed batch's line, repairs open | 0 |
| `make lane-wait` | `l7r-gate lane wait` | the coordinator, `run_in_background: true` | every owed line past the read mark, each naming the fresh agent to dispatch where its work is integration (D7's table); a batch's fix-up owed is one such line (461 T120, D9), and a batch that has awaited its fix-up's commit past `LANE_FIXUP_STALL_S` (3 hours, a GUESS knob) one more, once (no ceiling of its own; the pool-idle Stop rule refuses the session's stop while the lane has work and none runs, D9) | 0 |
| `make lane-stop` | `l7r-gate lane stop` | anywhere | the batch in flight finished first, then the runner ends; `NOW=1` stops it at once, as `make land-stop` stops a landing | 0 |

Internal: `l7r-gate lane --work` is the runner's own argv (the stall watchdog's match); nobody types it.

A batch awaiting its fix-up (461 T120, `plan.md` D6 step 2a) is shown by `make lane` as an open batch in the state `awaiting its
fix-up`; `make lane-start` over it starts a runner that passes it by until its commit is on `refs/l7r/batch/<id>` - ONE commit
whose parent is the `fixup` line's `base` - and then runs it. The commit's road there is the builders' (461 T155), no command
of this table: the batch's `owed` line ends with its builder's brief (`make builder-brief T=<the batch's tasks> F=<feature>
KIND=fixup [CRATE=] REPAIR=r<n>`, which `make builder-next` offers too while the batch waits and the ref stands at the base),
the tree is handed out AT the ref, and that builder's `make builder-done` asks the first pass over the fix-up's delta (its
delta-wide form; an engine edit is refused before it, 461 T168), makes the one commit on the base, moves the ref onto
it (compare-and-swap) and starts the runner as every hand-in does - no done ref and no `handed_in` line, so the lane never
batches it. By hand, where that road fails: `git update-ref refs/l7r/batch/<id> <the commit> <the base>`, then `make lane-start`.

The landing the lane runs in its tree (461 T101): a set of one feature, `make land F=461 T="T01 T02" NOTE=`, as always; a set of
several, ONE `make land F="461 462" T="461:T01 462:T05 461:T02" NOTE=` - one gate, one push, each task named `<feature>:<task>` as
`F=` names its feature, each feature's ticks a commit of its own in the subject `<spec>: T.. ticked (make land)`. In such a landing a
first-pass row names its tasks as `T=` did (`462:T05: <why>`; a hold's ` - and 462:T05 cannot land beside it`), which is how the
lane's attribution tells two features' tasks of one id apart. The push names one feature (`SPECIFY_FEATURE`, `L7R_LAND_TICKS`):
the first group ruled ready beside a started task, else the first; `L7R_LAND_READY` tells every ready group's ruling - the named
group's tasks by plain id, each other group's as `<its spec directory's name>:<task>` (`462-efficiency-backlog:T05`) - so every
group ruled ready lands in the one push. A set of several features over uncommitted work is refused (land-alone takes one).

Environment the lane hands `make land` in its tree: `SPECIFY_FEATURE` (the batch's first feature, the filing feature: the landing's
Phase lines go to its event log, which attribution reads), `LAND_NOTE` (the changes' subjects,
`landed by the lane, batch <b>`), `L7R_LANE_BATCH` (the batch's id: the red-gate tripwire leaves a run to the lane's own rule,
keyed by task, only when the run is in the lane's tree and the id names a batch open in `lane.jsonl`, or the runner holding
`lane.lock` started it; anywhere else the variable changes nothing, D6 step 4).

Refusals added (each with its test, constitution XVIII):

- `make builder-done`: the first pass's hand-in form (D4), and a stopped apply onto `origin/main` (D3);
- `make builder-tree`: the clone's HEAD holds commits `origin/main` lacks - `scripts/sync-with-main.sh done` first (D13);
- `make land` outside the lane's tree, from phase 4: `make lane-start`, escape `LAND_HERE_OK="<reason>"` (D11).
