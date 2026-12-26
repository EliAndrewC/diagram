# Drawing a building or compound plan

Load this file when: you draw, change or review the plan of a manor, a magistracy, a temple, a shrine, a keep or a battlefield. Read [`map-data/CLAUDE.md`](../CLAUDE.md), "Drawing a map", first for what every map shares; answer [`checklist.md`](checklist.md) before you call a sheet done.

It gives the measures and marks. A rule about the maps that was chosen is a process decision, named here where it applies: `make process-rule RULES="<IDENT>.<rule>"` prints it with its reason. The `Research:` comments are the claims the claims tools read, and stay in their sections. The record behind them is [`research/contents.json#compounds`](../../research/contents.json#compounds): read it to change a rule or doubt one, not to follow it.

The template is [`ochiba-magistracy.svg`](../../pool/magistracies/ochiba-magistracy/ochiba-magistracy.svg): copy it to start a sheet drawn by hand. The magistracies' example and the round-trip sheet are generated (Composition, below).

## Parts

This file is split into 8 parts, each within the 20000-byte bar, and read whole (503 T65); a section is read in the part that holds it:

- [part-1.md](drawing/part-1.md): Scale; Sheet conventions; Period defaults: Edo for the civil, Sengoku for the military; Design notes and the review gate; Building vocabulary
- [part-2.md](drawing/part-2.md): Walls and gates
- [part-3.md](drawing/part-3.md): Outer court (administrative / public)
- [part-4.md](drawing/part-4.md): Outer court (administrative / public) (continued)
- [part-5.md](drawing/part-5.md): Inner court (private / sacred); Wells
- [part-6.md](drawing/part-6.md): Fire-water tubs; Latrines and the rear service strip
- [part-7.md](drawing/part-7.md): Sacred features
- [part-8.md](drawing/part-8.md): Approaches and surroundings; Composition: perimeter buildings + a named court-spine; Compound programs; Adding a building type; Checklist for a new diagram
