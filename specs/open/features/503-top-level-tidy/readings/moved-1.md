# The moved folders' `CLAUDE.md` files read (T76, FR-016)

Load this file when: you correct the guides that T75 swept, or read them a second time.

**Verdict, 2026-12-27, at 1ab2868e66: NOT CLEAN. 6 findings, in three of the nine files.** The reader wrote none of these files and corrected
nothing. It did not open `sweep/moved.md` or T75's hand-in message. It did read T75's closed task file, which gives the writer's aims and
answers, before it had read the brief that rules the writer's reasoning out; each finding below rests on the tree alone.

| file | verdict |
|---|---|
| `map-data/CLAUDE.md` | FINDINGS: 1, 2, 3, 4 |
| `.settings/CLAUDE.md` | FINDING: 5 |
| `.tooling/logs/CLAUDE.md` | FINDING: 6 |
| `CLAUDE.md`, `docs/CLAUDE.md`, `scripts/CLAUDE.md`, `pool/legacy/CLAUDE.md`, `.settings/sheets/CLAUDE.md` | CLEAN |
| `docs/instructions/CLAUDE.md` (T75 left it unchanged) | CLEAN |

## `map-data/CLAUDE.md`

1. **Untrue.** "Read `pool/hamlets/inashiro/` for a scripted map and `pool/legacy/villages/kikuta/` for one drawn by hand." Opened:
   `kikuta.notes.md`, which says "No coordinate in the gen was picked by a person"; `pool/legacy/CLAUDE.md` says "rolled from a seed" too. The
   folder holds in git its notes and its `.json` alone. Put right: take the Kikuta half out. The paragraph already names the template of a
   map drawn by hand, and `pool/CONVERSION.md` warns against copying a form from an old map.
2. **Untrue.** The opening lists what "is the root `CLAUDE.md`", "the `Research:` claims gate" among it. Searched the root file for `Research:`
   and `claims`: it names the claims switch and says that claims must hold, and nothing of the gate. Put right: point to
   `docs/process/RESEARCH_CLAIMS_CHECKED/` for it, or take it out of the list.
3. **Not needed.** "an exact `scale == "city"` test once skipped 74 rules at the capital tier." It is history: `git grep` finds no such test
   under `rust/`, and the sentence before it already gives the rule. Put right: end at "at every tier it should".
4. **Says again what stands elsewhere.** The root file, which every reader of this one has, says that speed work may always change maps, and
   that everything runs through `make`. That the frozen maps are never redrawn is told here three times: the line under the first table, the
   dev docs' row, and "The pool". Put right: one place for the frozen maps, and of the other two only what the root does not say (what a
   refused engine call is rewritten to; that the same code and seed give the same map).

## `.settings/CLAUDE.md`

5. **Untrue as written.** A new knob's reader "gives the name as text to `l7r_lane_facts::knobs::value` (`whole`, `seconds`)". Opened
   `rust/guard/shared/lane_facts/src/knobs.rs`: it has `value`, `number` and `count`. `whole` and `seconds` are in
   `rust/guard/shared/lane/src/tiers.rs`, another crate, so a session adding a knob looks for them in the wrong one. Put right: name
   `knobs::value`, `number` and `count`, and `tiers::whole` and `tiers::seconds` where they are.

## `.tooling/logs/CLAUDE.md`

6. **Untrue.** `review-ledger/` is "one row a review finding, a file a month". The folder holds 178 files for 2026-12 alone; its own index
   says that a month goes on in `<YYYY-MM>-2.md` and further at 20,000 bytes. Put right: "a month's rows in numbered files".

## What was opened

- **By a script, in all nine files**: every path in backticks or in a link, every `make` target and every process ident with its rule. All
  stand; what the script could not place (a name relative to a folder named beside it, a placeholder) was looked up by hand.
- **The root file**: whole, its folder list against the top level as git holds it, and `find F498/spec.md` run. T75 changed only "Folders".
- **`docs/`, `docs/instructions/`, `scripts/`**: the listing of each folder and of `scripts/*/`; that each guard with a file in
  `tests/hooks/` has its suite; what the two `*-hooks.sh` say of themselves. Three small libraries of `hooks/lib/` go unnamed
  (`put-back.sh`, `lld-path.sh`, `failed-open-log.sh`): no finding, since the launchers' own lines name them.
- **`pool/legacy/`**: 19 map folders, 19 lines. Of 14 maps the claims most open to error were looked for in the notes or the `.json`
  (Ueda's 425, Hirameki's five fields, Kikuta's crescent, Nagahara's moat on three sides); the other five were read against the opening of
  their notes. The 39 pictures are in `/diagram/pool/legacy/`.
- **`.settings/`**: the seven lists said to have moved, each at its new place; `place` refused where missing (`knobs/list.rs`); S2187's title
  against what the guide says of it. **`sheets/`**: the four sheets' headings and the tool's reader of the form (`setting_trials/sheet.rs`).
- **`.tooling/logs/`**: each log against `logs_dir.rs` and `.gitattributes`; the two newest runs' readers in the code.
- **`map-data/`**: each file its two tables name, the GM's setting notes and the two skills, "A new map" in the checklist, `check.rs`.
- **Three likely changes** (add a knob, add a log, add a building type) were each followed from the guide: only the knob went astray (5).
- **Mode letters**: none. **`PROCESS:` lines**: T75 removed none; four in `map-data/CLAUDE.md` moved.

Not judged: the records T75 changed beside the guides (`FOLDER_GUIDE_IS_AN_INDEX`'s history, `ident.json` and `refs.json`), which are no
`CLAUDE.md` and of which the history gives the writer's reasons.

## Counted

| kind of finding (the brief's numbers) | findings | count |
|---|---|---|
| 1, a statement the tree does not bear out | 1, 2, 5, 6 | 4 |
| 2, a sentence no session needs | 3 | 1 |
| 5, says again what another says | 4 | 1 |
| 3, 4, 6, 7 | none | 0 |

T75 set its own first figure at 2 untrue statements, more being a miss: these 4 are one.
