# `interactive/classes/` - how a kind of thing on the map is written up

The kinds themselves are in `rust/gate/crates/registry/src/kinds.rs`, by family: a hamlet's (`HAMLET`) are homestead, greenery, fields,
water and ways, and dike-pond; a building or compound map's (`SHEET`) are grounds, office, household, particulars and shrine. A kind is
added, renamed or rekeyed there: its class name, and its `key`, which is the tag on the ink and the CSS token. The order there is the
registry's order, and a comment there is for whoever changes the kind next and reaches no page.

**A modal's text is its own file** (GM 2026-10-03: *"I believe that feature 189's reasoning has
been superseded by the fact that we now cross-reference our implementation with our research"*):
`../assets/modals/hamlet/<slug of the key>.md`, a sheet's kind in `../assets/modals/sheet/`, a title-card choice's in
`../assets/modals/choice/`. A test holds that every kind has its file and no file is left over
(`rust/gate/crates/registry/src/kinds/tests.rs`). An edit owes `make page-check` and no gate ([`../CLAUDE.md`](../CLAUDE.md)).

## Writing an entry

What a modal says is governed by `docs/guidance/maps/modals.md`, and for a kind particular to one sheet or to the setting by
`docs/guidance/maps/modals-particular.md`. `make record-owed` names the checks a changed modal owes.

```text
About: A hen coop sheltered a farming household's chickens at night. ...

A coop of the early 1600s ... is not recorded.

Guesses:
- Its size on the map, 5 by 5 ft: the excavated coop is square, but its size is not given.

Depiction: The map draws a coop as Chinese farms kept it ...

Name: hen coop
Covers: `farm_fixtures[kind=coop]`
Sources: buck-1930-farm-economy, qimin-yaoshu-yangji, ...
Entry: research/questions/0045-chickens-and-chicken-coops.html, ...
Drawing: research/questions/0045-chickens-and-chicken-coops.drawing.html
```

`rust/gate/crates/registry/src/about.rs` reads it, each tag at the start of a line, and refuses a file by name:

- **Required**: `About:` (a blank line between paragraphs), `Name:` (the modal's heading), `Covers:` (what the kind draws),
  `Sources:` (keys in `research/sources/`, or `not recorded`) and `Entry:` (the research questions the text was written from, which the
  References tab lists).
- **Optional**: `Guesses:` (each a `- ` bullet), `Depiction:` (paragraphs), `Drawing:` (the "how our maps draw it" pages, never put
  under `Entry:`) and `Form: particular`.
- **Refused**: `What:`, `Why:`, `Note:`, `Caveat:` and `Label:`, the tags of the old form. Keep the parser knowing them: a `Why:` line it
  did not know would join the About paragraph above it.
- **Shown only on some maps**: a paragraph, a bullet or a page's path may carry `[knob=value|value]`
  (`rust/gate/crates/registry/src/conditions.rs`; the knobs and their values are in `../assets/choices.json`).

How a hamlet's kind differs from one easily taken for it is in `../assets/siblings.json`; the page's fixed lists are in
`../assets/page-text.json`.

**When a research page a modal was written from changes**, the modal owes the modal checks and the push refuses until
they are answered: [`docs/guidance/maps/modals/page-moved.md`](../../../docs/guidance/maps/modals/page-moved.md).
