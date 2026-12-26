Once the maps came out right as a rule, slow tests cost the project more than wrong maps did.

- **`cheaper_form_sought` and `property_still_proved`: most of a slow test's time buys size**, and a second seed that fails for the
  same reason tells nothing new.
- **`gate_draws_for_coverage`: every drawing is paid at every gate.** The count had once gone from about 8 to 37 in a week with nobody
  deciding it. A drawing that reaches a guard and never the branch beneath it pays a map's price for a unit test's work.
- **`drawings_shared`: whether two drawings can be one is not whether one's lines lie within the other's.** Each may reach lines of its
  own and still be one map. So:
  - list what each test needs, apart from what its spec happens to set: chosen values, which combine freely, and conditions that only
    some seeds meet, which two tests share only where one seed meets both;
  - draw the joint map and run every assertion on it; three forecasts of coverage were each wrong, in both directions;
  - read why a seed was chosen. One picked to force a path is needed however green the rest: another seed passes and never takes the path.
- **`widened_on_evidence`: the balance was struck for its time.** The GM judged the fear of a seed slipping through to rest on no evidence
  then, and allowed that this may change.
- **`drawing_questioned`: a census of the drawings refused a new one** until it went with the Python engine. Nothing took its place.
