# How a map's page is drawn fast, and what colors the blue plots

Load this file when: a page draws too many elements or merging changed the picture; a hover names the wrong thing with the whole map in
view; or you edit what the wet paddy's pop-up says of the blue plots. What was decided, and why, is
`docs/process/PAGE_PICTURE_AT_LOW_ZOOM/`.

## `rust/building_maps/src/page/merge.rs`: which marks join into one path

`merge_primitives` gathers lines, circles and ellipses of one style into one `<path>` wherever moving them cannot be seen:

- a mark joins an earlier path only if nothing it has to pass overlaps it;
- a mark that is translucent or has an outline does not join one it overlaps, since two translucent blobs lie darker than one, and a path
  paints every fill before its outline;
- a line has no fill, so it never counts as outlined. Getting that wrong takes every scatter apart again;
- a mark whose extent cannot be worked out counts as in the way, and a circle is tested as a circle.

## `rust/building_maps/src/raster.rs`: the picture and the map of kinds

- **The pointer over the picture** is answered from a second image, the class id map: the same drawing with one flat color a kind, its hit
  areas painted, no opacity and no smoothing, read from a canvas (`keyAtPoint` in `assets/page.js`). It agreed with the browser's own
  answer at 98.2% of the points when it was measured; the rest are edges one pixel wide. It has room for more than 63 kinds on a page
  (`palette_rgb`), and a sheet's draws its text unblended (`crisp_text`).
- **Ink outside the map is dropped first** (`drop_offmap`): 90% of the marks of a hamlet's page lay outside the frame when it was
  measured, and leaving them out pays for decoding the picture.
- **The picture is a JPEG**, quality 90 at 4:4:4. `raster/encode.rs` pastes its tiles and encodes it in process, one tile decoded at a time.
- **What is lit over the picture** is set in `assets/page.css`, each rule with its reason: a lit kind is a wash of 0.45, the beads take no
  wash, and the title card and the scale bar stay vector, drawn last. Keep all three when you edit it.
  <!-- PROCESS: PAGE_PICTURE_AT_LOW_ZOOM.wash_over_lit -->
  <!-- PROCESS: PAGE_PICTURE_AT_LOW_ZOOM.beads_unwashed -->
  <!-- PROCESS: PAGE_PICTURE_AT_LOW_ZOOM.placard_vector -->

The measurements and the alternatives priced are in `F200/research.md` and in the specs of features 199,
201, 203, 208, 222, 223 and 245; the settings in use are at the constants of `raster.rs`.

## The blue plot

A plot drawn with the flooded fill has the kind `wet paddy`, given where the fill is chosen, so the kind and the color cannot disagree.
Two engines choose it by two rules:

| field | rule | in |
|---|---|---|
| comb | a random 45% of the lowest row, less those that would not read as a basin | `rust/phases/src/field/states.rs` |
| polder | every low plot | `rust/phases/src/field/polder.rs` |

<!-- PROCESS: MODAL_ONE_FOR_EVERY_MAP.both_tints_true -->
So blue is part of the wet ground on a comb map and all of it on a polder map. `docs/process/MODAL_ONE_FOR_EVERY_MAP/` holds what the
pop-up (`assets/modals/hamlet/wet-paddy.md`) may say of it.
