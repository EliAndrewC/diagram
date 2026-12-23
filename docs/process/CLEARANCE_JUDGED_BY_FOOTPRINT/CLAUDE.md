Whether two things on a map overlap or stand too close is judged by their outlines, never by their centers

- `gap_by_outline`: a rule about a gap or an overlap measures from edge to edge of the things as drawn, turned as they are turned.
  Neither a center nor a circle drawn round the thing will do.
- `one_outline`: the placer, the drawing and the check read the same outline. A check does not work out one of its own.
- `outline_recorded`: whatever is drawn is recorded with an outline the checks can read. A thing made of several shapes is recorded as
  each of them.
- `center_where_right`: a center serves for three uses: to say which ward or side of a wall a thing belongs to, to ask whether one is
  within reach of another, and for a thing recorded as a bare point. A circle may sort out pairs before the exact test. The rule says
  in a comment which use it is.

No tool refuses a rule that measures from a center, so there is no escape.
