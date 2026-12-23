With the whole map in view a map's page shows one picture, and only what is lit is drawn as vector over it

- `one_picture`: below a screen scale, 2 px a map px, the page is one image of the whole map; above it, vector ink.
- `no_text_in_picture`: the picture holds no text: every word is the browser's own at both scales.
- `wash_over_lit`: a lit kind is a wash of 0.45 over the picture, so what lies under it shows through.
- `beads_unwashed`: a mark only a few screen pixels across takes no wash when lit.
- `placard_vector`: the title card and the scale bar stay vector at both scales, drawn last.
- `render_alone`: a picture is made only where the map's own picture is, so a test's roll makes none.
- `scatter_in_cells`: a scatter of 200 marks or more is written as one path a cell of 400 map px, not as one path.

Nothing here is refused by a guard, so there is no escape.
