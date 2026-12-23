The GM found hovering, scrolling, zooming and loading all slow in Chrome. A hamlet's page has tens of thousands of marks, and the
browser paints them again at each move.

- **`one_picture`: a picture costs the same however much is drawn in it.** Past the scale few marks are in view and the picture
  would blur. The 2 is a convention: it has 44% of the pixels of 3.
- **`no_text_in_picture`: text in a picture blurs and cannot be selected.**
- **`wash_over_lit`: 0.45 lets a reader see the plots under a lit field.** It is a convention.
- **`beads_unwashed`: a gold wash over a dot of three pixels gives an olive dot nobody sees as lit.** Such kinds are named one by
  one in `l7r/diagram/interactive/assets/page.css`.
- **`placard_vector`: a lit kind under the card was painted over the card's picture.**
- **`render_alone`: a test reads the page's vector ink, so a picture would be paid for and not looked at.** A page without one
  stays vector at every scale.
- **`scatter_in_cells`: the browser paints a path again for each tile of the screen its box touches**, and a path over the whole
  map touches all of them. Cells of 200 px did no better and tripled the paths; 800 gave part of the gain back. Fewer than 200
  marks cost nothing to paint.
