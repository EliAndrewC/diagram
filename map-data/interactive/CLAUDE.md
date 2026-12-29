# `interactive/` - the clickable page of a map: its words, style and script

A page shows a map a player can use: hover a feature and every feature of its kind lights up, click it and a pop-up (a modal) opens.
This folder holds what the page says and how it looks; the Rust that reads it is in `rust/building_maps/` (the page) and
`rust/gate/crates/` (the kinds, the research record). `make map MAP=pool/<tier>/<map>` writes the page of a building or compound map. A
hamlet has no page: the kinds and pop-ups written for hamlets stand here and are checked, and `rust/phases/` records which kinds it drew.

The GM's request and the spec: `F134`. The page never changes the map's own SVG or PNG.

## Where to look

Under `assets/` here:

| file | look here when |
|---|---|
| `modals/<hamlet\|sheet\|choice>/<kind>.md` | you change what a pop-up says: [`classes/CLAUDE.md`](classes/CLAUDE.md) has the form |
| `siblings.json` | how a hamlet's kind differs from one easily taken for it |
| `choices.json` | the title card's choices: what was chosen for this settlement, each value a pop-up; and the knobs and values a pop-up's `[knob=value]` may name |
| `place.json` | the title card's words for a tier, and what the card rests on |
| `page-text.json` | the broad kinds that keep the arrow cursor (`plain_cursor`); what was ruled not highlighted, by whom, and what was later let back in |
| `glossary/<range>/NNNN-<term>.json`, one file a term, the range its number's ten thousand | you add or mend a term: each use of it in a pop-up or on a research page gets a tooltip. `make glossary` assembles `glossary.json`: never open that one or edit it by hand, grep `research/assets/glossary-variants.txt` |
| `page.css`, `page.js` | the look and the behavior, written into each page. The highlight color is a rendering decision: `--hl` in `page.css` |

This prose is data and not code so that a change of wording is not a change of the engine.

In the Rust:

| file | look here when |
|---|---|
| `rust/gate/crates/registry/src/kinds.rs` | you add, rename or rekey a kind: `HAMLET` and `SHEET` are the two registries |
| `rust/gate/crates/registry/src/about.rs`, `conditions.rs`, `choices.rs` | how a modal file is read and what is refused in it; an item shown only at some settings; the choices |
| `rust/gate/crates/registry/src/headings.rs` | the push refused a kind's `Entry:` |
| `rust/gate/crates/research/src/sources.rs` | a pop-up's references look wrong |
| `rust/gate/crates/research/src/glossary.rs`, `citations.rs`, `record.rs` | the glossary's script; the works at the foot of a question's page; the record's site (`make record`) |
| `rust/building_maps/src/page.rs`, `page/` | the page put together: `render.rs` the whole, `hits.rs` what takes the pointer, `explain.rs` the pop-ups' data, `merge.rs` marks joined into one path |
| `rust/building_maps/src/raster.rs` | the picture shown when zoomed out, and the map of kinds that answers the pointer over it |
| `rust/building_maps/src/sheet/page.rs` | a sheet cut into pieces by its tags, and the census of its ink |
| `rust/building_maps/src/tags.rs` | how a drawn string says its kind: one key, a fill and a stroke of two kinds, parts of several, `"-"` for ruled not highlighted, or nothing |
| `rust/building_maps/src/place.rs`, `notes.rs` | the title card; the facts a map's `.notes.md` gives its page |

[`page-drawing.md`](page-drawing.md): how marks join, the picture and the pointer, and the blue paddy plots.

## The pop-up

**About** says what the thing was, **Guesses** lists what this project guessed (absent when nothing was), **Depiction** how the map draws
it, **References** the research questions it rests on. How each is written is `map-data/interactive/modals.md`. Every tab is the same size
(GM 2026-10-03: *"it is disorienting to see it resized when clicking between tabs"*): the panels share one grid cell, and a hidden one is
invisible, not removed (`#x-panels` in `page.css`).

**The cursor** (GM 2026-09-26) is the link hand over every clickable kind, and the arrow over bare ground and the kinds `plain_cursor`
lists. `cursorFor` in `page.js` sets it from the key under the pointer, so it holds over the picture too.

## No label that a thing is accurate, or a guess

The page never tells a reader that a feature is historically accurate. The GM, 2026-08-29: *"I want the presumption to be
that things are always historically accurate unless stated otherwise. In other words, we should call out liberties that we
have taken."* Nor does a pop-up open by saying it is a guess: one that is mostly record then read as a guess whole (the GM, 2026-10-03:
*"extremely misleading"*). Each statement is sorted by itself (`map-data/interactive/modals.md` M11-M13): a guess is a bullet on Guesses,
a deviation is told in About where it applies, a drawing convention on Depiction. The title card alone has a line saying what it rests on
(`basis_lead` in `place.json`).

## The references are questions, not sources

The GM, 2026-09-05: *"instead of listing individual sources on the references modal, we will list the
questions which we asked and researched - those pages are themselves sourced with links, so a user who wants to follow
through and read the original sources can do so."* The reader is a casual RPG enthusiast, and *"they are not immediately
presented with an overwhelming amount of third party sources."* Who the record is for is in `research/CLAUDE.md`.

- The tab lists the questions the modal's `Entry:` names, in its order, the main one first. Each links that question's small page in the
  record's site, `research/site/q/<heading id>.html`. With none to list the tab is hidden.
- No line introduces the list (the GM: *"the links are self-explanatory"*), and none names the record's files (the GM: *"I don't think we
  need lines like [that] on our main modal"*).
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable -->
- A question's heading id is also the slug of its file's name, so renaming a heading moves the file and the link: `make fragment-move`
  does it with every pointer.
- A page shows a question that cannot be found as nothing at all, with no error. `karo-gate check entry-headings` refuses it at the push; after
  adding a kind, open a page that draws it and look at its References tab.

## A sheet's tags

A building or compound map is its own source for its page. The GM, 2026-09-26: *"the main important thing is that the labels and the
features on the building diagram for each magistracy have a common source, such that changing that source in one
place is enough to change it downstream."*

- **Every drawn element or group carries `data-kind="<key>"`**, the nearest one winning, `"-"` for ink ruled not highlighted. A hand sheet's
  tags are typed in its SVG; a generated compound's are written by `rust/building_maps/src/compound/`. A caption takes the kind of what it names,
  so that hovering either lights both.
- **The key is one `SHEET` holds, with its modal file.** Ink with no kind, or a kind the registry does not know, fails `make map`. The
  hamlet's kinds are a separate registry, since a compound's well is written about a compound.
- **A kind no research covers** says `(no dedicated entry - recorded as silent)` in its `Entry:` and lists no references: the gap the GM
  can see.
- **A part is its own kind and lights with its parent** (GM 2026-09-27: *"individual features inside of
  buildings or other features to get their own individual highlighting"*). Tag the hearth inside the kitchen's group, or give a part drawn
  elsewhere `data-part-of="<kind>"`. The kitchen then lights its hearth, and the hearth lights no kitchen.
- **A room is drawn as its own floor**: a rect of the building's own fill, one a room, then the outline with `fill="none"`. The audit folds
  those rects into their building (`rooms_folded`, `rust/building_maps/src/parse/shapes.rs`).
- What a building type must have is in `map-data/buildings/types.json`, which names these kinds and states no reason of its own.

A new kind also needs its modal file. A row in `siblings.json` is for a hamlet's kind alone: one naming a sheet's kind is refused.

`place` is no row of either registry: it is the reserved key of a settlement's title placard, whose pop-up is the title card `place.rs`
builds. No page has one now, since a hamlet has no page: a sheet's title and scale bar are tagged `"-"`.

**The blue plot is its own kind**, `wet paddy` and not `paddy` (the GM, 2026-08-29: *"that is its own type of
thing, and it deserves its own explanation"*): the shitsuden, against the kanden
(`research/questions/0007-wet-paddies-that-never-drain-shitsuden.html`). Some fields color a sample of the wet ground and some all of it,
so its pop-up must be true of both: `page-drawing.md`, "The blue plot".

## The map-notes block: facts a `.notes.md` hands its page

A map's `<name>.notes.md` may carry a `## Map notes` section, which its page reads.

**Nothing from the GM-only notes of an Obsidian Portal record ever reaches a page** (the GM, 2026-09-28: *"magistracy
pages should not show GM only Obsidian portal notes. Not now and not ever. If I have notes that I want to be shown that
are in the GM only section, then I will move them somewhere else that is visible"*). A record's `game_master_info` is
not a source for a map note, a caption, a drawn particular or a kind's prose; its public `bio` and the canon
(`make canon`) are. Before a particular goes on a sheet, check which field holds it; one only the GM-only field holds
stays off, with no inference that it is probably fine.

```markdown
## Map notes

### Place

- **district**: Hoshigaoka
- **district direction**: east
- **imperial road**: directly south
- **county**: Hayakawa
- **town**: Hayakawa
- **town direction**: further south, beyond the Imperial road
- **also**: anything else worth a sentence on the card

### Features

- **garden**: A sentence true of THIS map's garden, shown under "On this map".
```

`### Place` feeds the title card of a settlement's page, and those seven keys are all it understands (`PLACE_KEYS`, `place.rs`); a
building or compound map's page has no title card and shows none of it. `### Features` takes the key of any
kind (GM: *"in general, the kind of thing that we want to be able to do for any kind of map feature"*), and its sentence appears in that
kind's pop-up on that map alone.

**The reader has no error path, by requirement** (GM: *"we should
not presume that such sections exist and our code that parses the notes file to find these special
notes should be resilient against that formatting not being present, and should default to simply
not pulling anything in if the parsing fails"*). A missing section, a bullet with no colon, a nested list or a key nobody knows contributes
nothing, silently. So a typo in a key goes unsaid: draw the map again and open its page.

## Checking a change

<!-- PROCESS: PUSH_NEEDS_GREEN_GATE.unstamped_refused -->
- **An edit under `assets/` owes `make page-check`** and no gate. It runs the tests of `rust/building_maps`, which read
  `assets/`, and where they are green writes the stamp the push asks for; while the map work is off it skips them and says so. A pop-up's words owe their own checks too: `make record-owed` names them.
- **The tests** are beside the code: a modal file for every kind and none left over (`kinds/tests.rs`), the form refused (`about/tests.rs`), the
  page's parts (`rust/building_maps/src/page/`), every pool sheet's page with a clean census (`rust/building_maps/src/pool_sweep.rs`).
- **No test drives `page.js` in a browser**, so after a change to it open a page and try it. `make page-lit` lights one kind on a page and
  says what else changed.
- **No test may load a whole page in a browser, or time one.** The GM, 2026-09-07: *"the performance tests are never really going to be good enough to detect whether a human feels that the page is too
  sluggish. that is fundamentally a matter of judgment and vibes. So while having that kind of timing test was useful in
  speeding the page up, and while I would expect the future requests to speed the pages up might implement a similar test
  as a temporary measure, we should avoid having browser based tests which load the full pages and do things of this
  nature simply because it takes up too much RAM and CPU in order to be worthwhile. the juice is not worth the
  squeeze."* A request to make a page faster is measured by hand while it is worked, the figures written in its feature, and the
  measurement goes with it: never a repeatable test, even one run only when the page changes (the GM: *"that
  simply adds too much to the time that it takes to make small changes."*). How it was done before: `research.md` in
  `F199` and `F200`.
