A map that fails to draw stops neither the other maps nor the index nor the record's site

- `others_drawn`: `make map MAP=--all` draws every other map when one fails, and names the failure.
- `later_steps_run`: `make render-sync` goes on to the pool index and the record's site whatever the maps did.
- `failure_kept`: the run still exits 1 at its end, and names each step that failed. There is no escape: mend the map.
