# Diagrams: usage

Top-down SVG plans of Rokugani locations - magistrate manors, village layouts, temple plans, military compounds, battle terrain and the like - rendered to PNG and to an interactive HTML page. This is the usage document; the repository's index is the root [`CLAUDE.md`](../../../CLAUDE.md). The building and compound maps' vocabulary and sheet conventions live in [`map-data/buildings/drawing.md`](../../../map-data/buildings/drawing.md), with its compound programs in [`map-data/buildings/programs/`](../../../map-data/buildings/CLAUDE.md); the settlement maps' record - each topic's finding, the decision it drove and, for a tier no generator draws yet, the specification a map follows - is the research under [`research/`](../../../research/), with [`research/contents.json#tiers`](../../../research/contents.json#tiers) as the tier index. Read the index, then pull only the topics the subject calls for. What specifically goes in a given diagram is decided in conversation with the GM, not codified here.

The first worked example is [`pool/magistracies/ochiba-magistracy/ochiba-magistracy.svg`](../../../pool/magistracies/ochiba-magistracy/ochiba-magistracy.svg) (County Magistrate Kitsune Tatsuya's two-courtyard manor), the canonical compound template: copy it as the starting point for a new compound plan rather than rebuilding from scratch - its conventions and drawing, NOT its house, which is a recorded deviation for a wealthy magistrate; size a new house by the program's residence item (map-data/buildings/programs/magistracies.md; feature 433).

**Why the record is kept** (GM 2026-08-26): every map also becomes an interactive page where a reader clicks a feature to learn what it is, why it stands there, and whether that is historically accurate, a deliberate deviation, a map drawing convention or a guess - so every decision carries one of those four labels (`docs/guidance/research/research-record-rules/part-1.md`, "Five labels", which adds unresearched).

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T35); a section is read in the part that holds it:

- [part-1.md](usage/part-1.md): Core principle: roughly to scale; Two modes; Workflow; Labeling rule: English-default; Rendering
- [part-2.md](usage/part-2.md): Output convention; References
