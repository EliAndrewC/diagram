`make render-sync` keeps the renders of `main` current with nobody watching, so a stop at one bad map would leave everything after
it old.

- **`others_drawn`: no map reads another's drawing**, so one failure says nothing about the next.
- **`later_steps_run`: the index and the site read no map's drawing.** They cannot be made wrong by the map that failed. A step
  that did read one would have to stop.
- **`failure_kept`: going on is not passing.** The background run's status is read from the exit code, and a 0 would hide the bad
  map.
