## 2026-12-23: a kill that reaches the keep-alive by name or pid is refused too (511 T71)

- **Weighed**: `one_target` reads the target a command spells, so `pkill sleep` or a kill of the sleep's own pid still stopped the
  container. Either the words `sleep` and `infinity` are refused, or the live processes are read.
- **Taken**: `keep_alive`, the live processes read, and `carried_kill`, since the plan's review found that a name reaches the sleep as
  easily through `pgrep sleep | xargs kill` or `bash -c 'pkill sleep'`. The reasons are in `why.md`.
- **Rejected**: refusing the words alone: `pkill -f 'sleep 300'` is ordinary work, and `pkill -f inf` holds neither word.
- **Reopens**: as the entry below.
- **Measurements**: replayed over 993 commands holding `kill` from four days of session transcripts, the guard refused three: that of the
  outage, a `pkill -P $(... || echo 0)`, whose 0 is process 1's parent, and a `pkill -x -n sleep` meant for a sleep of the session's own.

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
