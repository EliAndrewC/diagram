# Drawing a building or compound plan - part 1 of 8

Part 1 of [drawing.md](../drawing.md), which lists every part (503 T65).

## Scale

<!-- Research: plan scale - research/questions/0090-magistrates-compounds-jinya-and-yamen.drawing.html: 3 px = 1 ft, set so drawn compounds fall between Joge and Takayama -->
<!-- Research: scale bar - CONVENTION: 90 px bar labeled 30 ft in a top corner of the sheet, where every sheet draws it -->
<!-- Research: caption placement - research/questions/0242-labels-on-maps-cartographic-label-placement.drawing.html: captions declared, placed by the one placer -->
<!-- Research: true size for every footprint - CONVENTION: point glyphs included, only stroke floors, location markers and the bales drawn about 4 ft long (0199's drawing page) diverge -->
<!-- Research: well location marker - research/questions/0196-communal-wells-ido.drawing.html: ~22 px curb glyph marks a curb about 4 ft square -->
<!-- Research: buildings at true size - CANON: the GM's ruling of 2026-07-21 (F503/rulings-2026-07-21.md, "To scale means true size": "We're trying to be perfectly to scale, remember?"), buildings drawn at true size; research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.html bears only on the proportion ranking, the kitchen, stable and shrine ranks being this project's reading -->
<!-- Research: main gate passage width - research/questions/0093-the-main-gate-and-its-gatekeepers-nagaya-mon.html: the yakuimon's ~6-8.5 ft is its frontage (間口), read as the span between its pillar centers, the passage that frontage less one pillar; the nagaya-mon's ~12 ft (~36 px) is a passage; not ~10-13 ft or ~40 px -->
<!-- Research: yakuimon pillar - GUESS research/questions/0093-the-main-gate-and-its-gatekeepers-nagaya-mon.drawing.html: ~1 ft; no yakuimon pillar was found measured -->
<!-- Research: residence size - research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html, research/questions/0118-samurai-house-lots-and-houses-by-rank-bukeyashiki.drawing.html: a magistracy's house about 49 tsubo with its kitchen, bath and corridor (research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html: the 150-koku district magistrate's house the plan is measured against), up to about 2,400 sq ft (~67 tsubo) for a richer posting (research/questions/0118-samurai-house-lots-and-houses-by-rank-bukeyashiki.drawing.html: a senior lot's house covers about 1,200 to 2,400 sq ft; that a rich posting's magistrate keeps a senior house is a GUESS, recorded on research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html); Ochiba's ~141 and Ubame's ~152 tsubo houses a DEVIATION recorded on research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html, the GM, 2026-10-26, `F433/request.md`, "Request: the GM, 2026-10-26, the magistracy residences (verbatim, dictated)" (feature 433; F433/request.md) -->

Compound plans are drawn at **3 px = 1 ft** - the finest of the maps' scales, which research question 0001's drawing page gives. Declare it on every sheet with a **scale bar** (`SHEET_LABELS_SAY_UNSEEN.scale_bar`): a 90 px bar with end ticks and a midpoint tick, labeled `30 ft` with `(3 px = 1 ft)` beneath, on open parchment in a top corner (every sheet draws it top-left). Check each new feature in real feet before placing it: a 10×8 px room is a 3.3×2.7 ft closet, and a 300 px building is a 100 ft hall.

**Captions are declared, never placed (`CAPTIONS_PLACED_BY_ONE_PLACER`).** A hand sheet is the drawing and, for each caption, its declaration: a `<text>` with its words, face, size and fill, and NO `x`, `y`, `text-anchor` or `transform`, and no leader drawn. What it names: the drawn shapes of the tagged group it stands in, when it is that group's one caption; otherwise `data-names="<id> ..."`, naming shapes (or a group) by their `data-id`. A text marked `data-cont="1"` is the next line of the caption before it (a name over its gloss, a note's lines). `l7r-building-maps hand-sheet` renders a sheet's picture and page from the placed text (`rust/building_maps/src/caption_place.rs`), every caption where the cartographic standard puts it (research/contents.json#map-conventions, "Where does a caption sit") - inside what it names when it fits, else beside it at the first free ranked position, turned with it, moving out a step at a time to twice the usual gap with nothing more, and tied back by a leader only past twice the usual gap - and `make sheet-render SHEET=<svg> OUT=<png>` renders one to look at. The placer's unit tests hold where a caption stands (`rust/building_maps/src/labels/`), and a caption that names nothing stops the render with the fix.

**Everything with a footprint is drawn at its true size (`MAPS_DRAWN_TRUE_SIZE`; the GM's ruling of 2026-07-21, `F503/rulings-2026-07-21.md`, "To scale means true size")**: at 3 px = 1 ft a 3 ft kneeling mat is a visible 9 px. What diverges is linework (lattice bars, dashed dividers), which has a least width, and the location marker of a well, whose ~22 px curb marks where it is without claiming a real ~3-4 ft curb's pixels. A least width is a line's and never an area's. The bales on a weighing floor or a tax barge are drawn about 4 ft long (12 px) by the bale's drawing convention, since a real ~2-2.5 ft bale does not read (research/questions/0199-straw-bales-of-rice-and-charcoal-tawara.drawing.html): no record shows that raised with the GM, as `MAPS_DRAWN_TRUE_SIZE.raised_first` asks. A building is no glyph: the cell, the tax kura, the granary, the kitchen and a grand shrine are measured at true size, and a note that a feature is grand on purpose gives its direction and not its size (`BUILDINGS_SIZED_FROM_RECORD.size_rederived`). The magistrate's HOUSE is drawn at the record's size (`BUILDINGS_SIZED_FROM_RECORD`), its kitchen, bath and corridor counted: the plan's house is measured against the Yokota house of a 150-koku district magistrate, about 49 tsubo (~1,740 sq ft; research/questions/0091-samurai-residences-and-their-rooms-buke-yashiki.drawing.html), and a richer posting's may be drawn up to about 2,400 sq ft, the senior house of research/questions/0118-samurai-house-lots-and-houses-by-rank-bukeyashiki.drawing.html (a GUESS that a rich posting's magistrate keeps one) - Hayakawa's is about 65 tsubo, the placer's example about 50 (feature 433). Ochiba's (~141 tsubo with its kitchen and bath, the main block 90 x 50 ft) and Ubame's (~152 tsubo) houses are larger than the record's on purpose: a DEVIATION, the GM, 2026-10-26, `F433/request.md`, "Request: the GM, 2026-10-26, the magistracy residences (verbatim, dictated)" (F433/request.md). A new sheet never copies their size.

## Sheet conventions

<!-- Research: sheet conventions - CONVENTION: canvas, palette, pattern library, north at top, title block, crop and label sizes -->
<!-- Research: main gate on the south wall - research/questions/0123-the-magistrates-manor-in-a-town-where-it-stands-and-which-way-it-faces-jinya-and-yamen.drawing.html: where nothing else decides it the gate faces south, the Qing office's formal orientation used on both models; a sheet has no town to front, so its main gate is in the south wall (the Joge post's gate stood at its east wall, research/questions/0093-the-main-gate-and-its-gatekeepers-nagaya-mon.html) -->

**Canvas.** `viewBox="0 0 1200 900"` is the default landscape working canvas for a compound plan (larger subjects - a battlefield - may need 1600×1200 or more), cropped tight at the end (Framing, below). Root font: `font-family="Georgia, 'Times New Roman', serif"`.

**Palette** (`SHEET_PALETTE_BY_ROLE`: a building takes its role's color).

| Element | Fill | Stroke |
|---|---|---|
| Land / parchment background | `#EFE3C2` | - |
| Compound wall | (stroke only) | `#2D2A24`, width 9 |
| Internal divider wall | (stroke only) | `#3F3A30`, width 6 |
| Court interior (earth pattern) | `url(#court-earth)` | - |
| Lord's buildings (residence, audience pavilion) | `#DDB87A` | `#5A3F1E` |
| Service buildings (kitchen, stables, barracks) | `#C9A57A` | `#6B4F2A` |
| Gatehouse / dais (dark wood) | `#8C6F3E` | `#4A3318` |
| Plain wood buildings (clerks' duty room, tally office, etc.) | `#E8D2A8` | `#6B4F2A` |
| Sealed kura (document storehouse, e.g. tax archive) | `#F2EFE4` | `#4A3318`, width 2.5 |
| Cells / restraint | `#B89868` | `#5C4318` |
| Sacred / shrine (vermilion-edged) | `#C9876C` | `#6B2A18`, with `#A03020` edging strips |
| Cinnabar markers (threshold stones, sacred boundaries) | `#A03020` | `#5C0A04` |
| Garden (stipple) | `url(#garden-stipple)` | `#7A8C5C` dashed |
| Water (ornamental pond) | `#9CB4C8` | `#5C7488` |
| Well stone curb | `#9C8C70` | `#5C4830` |
| Well-mouth (dark) | `#2D2A24` | - |
| Sand court (hearing-court pattern) | `url(#oshirasu-sand)` | `#9C7A40` dashed |
| Granary (vented slats) | `url(#granary-slats)` | `#5A3F1E` |
| Latrines / utility | `#7E726A` | `#3A2E1C` |

**Pattern library.** Patterns are defined in `<defs>` and referenced by `url(#name)`; the standard set, all in the Ochiba template: `court-earth` (compacted earth in courtyards), `garden-stipple` (ornamental gardens), `colonnade-hatch` (diagonal red hatching for covered open-air work spaces), `oshirasu-sand` (hearing courts), `granary-slats` (raised storehouses). A new pattern is kebab-case and descriptive; one broadly reusable is added to this list and back-ported into the template.

**Orientation.** North at top, with no compass rose (`SHEET_LABELS_SAY_UNSEEN.no_furniture`); a walled compound's main gate faces south (bottom) where nothing else decides it (`SHEET_BUILDINGS_RING_COURTS.gate_faces_south`).

**Title block.** Centered at the top, placed JUST ABOVE the compound (not floated high with a wide gap): the title (font-size 30, bold) and a one-line subtitle (place + clan + seat-holder name; font-size 14, italic). No summary line (`SHEET_LABELS_SAY_UNSEEN.no_summary`).

**Framing** (`SHEET_FRAMED_TO_INK`). Set the `viewBox` last, to the true content bounds, with a border of ~15-25 px. The scale bar sits in a top corner beside the title, and an edge feature's label (a gate's or postern's name) just INSIDE the opening it names, so that neither forces slack.

**Label sizes.** A sheet declares its captions and the render places them (Scale, above). The sizes: building names bold ~13 px; sub-labels under a building name italic ~10-11 px; annotations italic ~9 px; tiny labels (latrines, incidental features) ~7-8 px; court labels (`OUTER COURT`, `INNER COURT`, `HEARING COURT`) bold ~13-14 px with `letter-spacing="2"`.

## Period defaults: Edo for the civil, Sengoku for the military

<!-- Research: civil features default to Edo - CANON: the GM's setting decision -->
<!-- Research: detention a holding function - research/questions/0096-holding-cells-agariya-and-roya.html: Edo detention held, it did not punish, the 永牢/過怠牢 exception noted -->
<!-- Research: military features default to Sengoku - CANON: the GM's setting decision -->
<!-- Research: L5R divergences kept - CANON: major Inari halls in Fox lands, the L5R temple hierarchy, the setting's caste assignments -->

Where the period is in doubt, a civil feature follows Edo and a military one Sengoku (`PERIOD_DEFAULTS_EDO_SENGOKU`):

- **Civil, Edo**: a hearing court with the magistrate's dais overlooking the sand, a granary at any tax-collecting magistracy, a modest single cell (Edo detention held and did not punish).
- **Military and security, Sengoku**: walled compounds with a main gate and gatehouse, retainer barracks on the grounds, watchtowers if scale warrants.
- **The setting's own differences**, never "corrected" (`PERIOD_DEFAULTS_EDO_SENGOKU.setting_kept`):
  - Major Inari shrines in Fox lands may be substantial halls rather than modest standalone shrines.
  - Temple organization follows the L5R hierarchy (Grand Abbot, Stewards, etc.); see gm-assistant's [temple skill](https://github.com/EliAndrewC/gm-assistant/tree/main/.claude/skills/temple).
  - Caste assignments may differ from historical Japan, night soil's among them: [`setting/castes.md`](https://github.com/EliAndrewC/gm-assistant/blob/main/setting/castes.md).

For sizing - samurai per town, building footprint conventions, role hierarchies - draw on the setting notes listed in [`map-data/CLAUDE.md`](../../CLAUDE.md), "Drawing a map".

## Design notes and the review gate

<!-- Research: review workflow - NONE -->

Every sheet keeps a **notes file** beside it, `pool/<tier>/<map>/<map>.notes.md` (`SHEET_NOTES_HOLD_INTENT`). Its sections: the subject and its program type; every knob's setting, those left at default too; the subject's particulars; deliberate choices and tolerated stretches; and a **Review log** of findings applied and overruled.

<!-- PROCESS: REVIEW_OWED_ON_OCCASION.change_detected -->
A sheet new to the pool, or declared changed as [`docs/process/reviews.md`](/home/agent/.cache/l7r-tools/running/source/docs/process/reviews.md) lists, is reviewed by the [`building-review`](../../../.claude/agents/building-review.md) agent, never by its author: two rounds at most, each overrule recorded with its reason in the Review log. One reviewer covers every building type, reading the type's program. A fault that a review missed is mended in the check first: [`docs/process/feature-work.md`](/home/agent/.cache/l7r-tools/running/source/docs/process/feature-work.md), "Subagent-check TDD".

## Building vocabulary

<!-- Research: vocabulary index - NONE -->

Standard features with rough SVG conventions. New diagrams should reuse this vocabulary; new features should be added here as they're invented.

