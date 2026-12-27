# What would have met check-4217's red one promotion earlier (S2092)

2026-12-27. Question: S1950's repair r739 left three crates red for check-4217 by the cause it had mended in five. Which is the least that would
have met them: the promotion's pick followed further through unchanged functions, or the repair testing every crate built on the change?

**Answer.** Only the repair's run holds all three at one repair's cost, and it was refused as a builder's step: the red was seen once. The pick
followed one call further misses two of the three; followed two calls it holds them, and every promotion pays. One of the three,
`land_carry`, stood red in two logs of check-4213's search already, unsaid to the repair: that is what was built.

## Which picks hold the three crates

Method: `python3 -I further.py <rows> v`, a row being `<name> <base> <commit>`, over S1950's change (5294bb79d4) and its repair (9c1f73a0e0),
each against its parent. It is a model of `rust/gate/crates/rustc/src/rustc/changed/callers.rs`, with a further step: a function whose text
names an altered item counts as altered. `python3 -I dependents.py <rows>` counts the crates built on one with an altered public item.

| what is tested beside the crates changed | S1950 | r739 | `measure_where` | `land_carry` | `programs/rest` |
|---|---|---|---|---|---|
| those naming an altered item (as it is) | 12 | 9 | no | no | no |
| one call further, public functions | 24 | 21 | yes | no | no |
| one call further, private ones too | 28 | 25 | yes | no | no |
| two calls further, private ones too | 36 | 33 | yes | yes | yes |
| every crate built on what the change altered | 70 | 67 | yes | yes | yes |

## What each step would cost a promotion

Method: the same model over every ninth promotion from 2026-12-25T00Z to 2026-12-27T00:17Z (36 of 317, `rows.txt`; answers in `rows.out.txt`).

| crates more a promotion | median | mean | most |
|---|---|---|---|
| as it is | 0 | 4.3 | 40 |
| one call further, public functions | 0.5 | 6.5 | 50 |
| one call further, private ones too | 2.5 | 7.8 | 50 |
| two calls further, private ones too | 4 | 10.6 | 51 |

## How often a repair would owe the run

Method: the entries of `/diagram/.git/l7r-lane/repairs.jsonl` from 2026-12-19T17Z that eject a change for a red, each crate its log names
`test FAILED on` held against the files of the ejected commit. 13 entries in the week had a red crate the change had not edited. In
11 of them that crate's tests declare they read a file the change did edit, so what the file says turned them red; they owe no run. Two are
left, r658 and r739. The run holds 0 crates beside its own for r658, which altered no public item, and 67 for r739.

**Not measured**: the run's minutes, since none has been made. check-4218's promotion tested 68 crates in 10.8 minutes.

## What the search's logs held

Method: for each entry of the same week that ejects a change for a promotion's red and whose log is kept (36), the crates named
`test FAILED on` in the logs `<batch>-*.log` beside it and not in its own. One entry has any: r739, `land_carry`, in check-4213-p19.log (22:42Z)
and check-4213-p20.log (22:21Z), both written before the repair was filed at 22:45Z.

**What it does not meet**: S2014's red in `set_down`, in the first promotion of a change that no promotion had yet put out.
