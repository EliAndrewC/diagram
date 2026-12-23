# Feature 461 data model: the three branches

Load this file when: building or reading what the staged setting adds to the lane's files - the three branches' hand-in states,
snapshots, snapshot batches and log lines (`plan.md` D16 to D24).

This section was split out of [`data-model.md`](data-model.md) (468 T281, make quick's md-size bar), moved whole: its "above"
is that file, which holds the `origin` setting's refs, entries, batches, repair entries, log line and recovery, and lists this
part.

## The three branches (2026-11-28, `plan.md` D16 to D24)

What the staged setting adds. Nothing above is removed: the `origin` setting reads it unchanged.

**A hand-in's state under the staged setting**, the first that holds - `ejected` is asked BEFORE `landed`, because a change
ejected by a revert stays in the ancestry of the branch that lost its code (D21):

1. `ejected` - a later `eject` line names it;
2. `landed` - `origin/main` holds its commit (ancestry: the same commit travels the whole way);
3. `in batch <b>` - an open snapshot batch's `batch` line names it;
4. `on develop` - `develop` holds its commit: a task that waits on it is ready (D18);
5. `on staging` - handed in, not yet moved;
6. `waiting on its closing half` - a build half's, kept off `staging` (D17);
7. `superseded`, as above.

One function of `l7r_shared::lane_log` answers "does this ref hold this hand-in": held by ancestry and not ejected (D21's table of
its readers).

**A snapshot** (the correctness tier, D20): `sha` (`staging`'s tip when frozen), `changes` (the hand-ins between `develop` and it
on the first-parent chain), its runs; ended by a `moved` line or an ejection.

**A snapshot batch** (the lane, D22): a `batch` line with `"mode": "snapshot"`, `snapshot` (`develop`'s tip when frozen), `base`
(`origin/main` then) and `changes`; its candidate at `refs/l7r/batch/<id>`. A `batch` line with no `mode` is an `origin` batch.

**The log's lines.** Every line the correctness tier writes carries `"tier": "check"`; a line with no `tier` is the lane's.

| `event` | written when | its own fields |
|---|---|---|
| `snapshot` | the correctness tier freezes one | `sha`, `changes` |
| `moved` | `develop` moves | `to`, `from`, `changes` (the hand-ins it gained), `minutes` (since the snapshot) |
| `take-main` | `staging` takes main | `main`, `to`; `conflict` (files) where it could not and an `integrate` entry was filed |
| `revert` | a change is ejected by a revert | `change`, `commit` (the revert), `on` (`staging` or the batch), `with` (changes reverted with it), `carried` (those the tool put back) |
| `built-on-refused` | the lane ejects a change a tree was started on, and at that tree's hand-in | `change`, `tree`, `tasks`, `outcome` at the hand-in |
| `backup-push` | a backup push of `staging` or `develop` ends (D16) | `branch`, `sha`, `ok`, `seconds`; `output` (the push's last line) where it failed |
| `knob` | a setting of the switch record changes (D19) | `knob`, `from`, `to`, `why`, `who` |
| `stale-stop` (477 T579) | a snapshot batch's first pass refused on rows naming no change of it, a row beside them naming one, `develop` not yet past its snapshot (the lane's `runner/run/unowned/past.rs`): the runner stops; a resume whose `develop` has since moved past the snapshot ends the batch as a `reformed` line (`past` true; `again` true where the batch was itself re-formed, its end line then waking the session), its snapshot never run again | `batch`, `n`, `frozen`, `rows`, `attempt` |
| `park` (477 T751; here, not in `data-model.md`, past its md-size bar) | the lane's runner parked its batch in flight for a wind-down - `make lane-hold WIND_DOWN=1`, or a hold under the pool's pause (`lane_hold::winding`) - before its next gate attempt (the lane's `runner/run/park.rs`); the batch stays open and the runner stops as at the hold (`why` `make lane-hold`), its resume after `make lane-release` running it on | `batch` (where one is open), `before`, `why` |
| `kept` (489 T99; here, not in `data-model.md`, past its md-size bar) | a green snapshot of the correctness tier, or a bisection's green prefix, that does not merge with the spec-only filings `develop` took meanwhile (`snapshot/kept.rs`): `develop` stays, the conflict said on an `owed` line `why` `kept` (a prefix's is not), and the promotion tried again on the same run once `develop` moves | `id`, `snapshot`, `stands` (develop's tip), `why` (what conflicts); a snapshot's `develop`, `minutes`, `reported`, `reviewed`; a prefix's `prefix`, `k` |
| `spared` (499 T04; here, not in `data-model.md`, past its md-size bar) | a hook suite's red the correctness tier's record placed on a change, red on the prefix before that change too, the suite run by name (`HOOKS_NAMED`; `snapshot/red.rs`'s `charge`, `red/named.rs`): the change is not ejected for it; the spared suites are bisected for, or owed as develop's red where `develop` shows them, nothing ejected | `id`, `snapshot`, `change`, `units`, `k` (the prefix's length; 0 is `develop`), `attempt` (`<id>-p<k>-before.log`); that prefix's `run` line carries `before` true |
| `contested` (516 T52; here as `spared` is) | one failing test whose units the record placed on several changes, its crate run again at one of them, by the correctness tier; the first change it is red at is charged, else the last (`rust/gate/crates/lane_tier/src/snapshot/red/contested.rs`) | `id`, `snapshot`, `change`, `k` (the length of the prefix that ends at it), `crate`, `units`, `code`, `red` (whether it is red there in the snapshot's own test), `minutes`, `attempt` (`check-<n>-c<k>.log`) |

`eject` gains `why` `with` (reverted with another change and not carried back clean); a repair entry gains `why` `main` (kind
`integrate`: `staging` could not take main, or a merge that took main is where a prefix turns red) and, for a fix-up, `batch`
naming the candidate ref its hand-in goes onto; and `why` `hold` (kind `integrate`: a first-pass hold that has ended batches past
`HOLD_WAIT_S`, D22).

**The pool's log** gains `hand-in-conflict` (`tree`, `tasks`, `paths`), written under both settings when a hand-in stops on a
conflict the builder must resolve (D17 step 2, D23); a tree's registry entry gains `start` (`develop` or `origin`) and `base`.
