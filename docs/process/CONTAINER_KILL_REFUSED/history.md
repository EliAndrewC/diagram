## 2026-12-23: a kill that can reach the whole container is refused (511 T37)

- **Weighed**: at 3:19:10 AM ET a page session ran `pkill -P $(pgrep -f '...' || echo 1)`; pgrep found nothing, and the container
  stopped with 7 builders and 8 research sessions in it. Either the literal target alone is refused, or every way the command can
  make it.
- **Taken**: `one_target`, `fallback_target` and `no_escape`. The reasons are in `why.md`.
- **Rejected**: refusing every `$(...)` in a kill's arguments: a kill of a pid the command itself found is ordinary work.
  Rewriting the command to its safe form: what the author wanted when the search found nothing is not known.
- **Reopens**: a refusal of a kill that could not have reached process 1, in more than 1 of the last 50 landed tasks (a GUESS).
- **Measurements**: read over 757 commands naming a kill from four days of session transcripts, the guard refused one, that of the event.
  - `measurements/results/2026-12-23T12-20-18Z`: the guard log before the rule landed, no firing of it yet.
