A headless session gone quiet or failed is resumed by its runner

A headless session here is one `claude -p` the page-session runner starts (`make page-session`). The runner watches each while its
process lives. No rule has an escape.

- `stall_resumed`: silent 15 minutes, in its transcript and in every subagent's, the session has its process ended and is resumed at
  once with its own context, with no usage-limit wait. The run log says so. A session or subagent still writing is left alone.
- `returned_resumed_early`: 5 quiet minutes are enough where the session's turn has ended and agents' reports wait in its transcript.
  A session still in a tool call, or with nothing waiting, keeps the 15.
- `resumes_capped`: one run of a session is resumed after a quiet at most eight times. Ended a ninth time, it is not resumed: the run
  log says so and the queue goes on to its next brief. Instead: read its log, then `make page-session BRIEF="resume:<sid>:<brief>"`.
- `failure_resumed`: a session that failed (a non-zero exit, or a result that says error) is resumed with its own context, the queue
  waiting: until two minutes past the reset the failure names, at most 15 minutes a time, and 15 where none is named. After 44 such
  resumes in one run the queue goes on. Instead: as at the cap above.
- `far_reset_stops`: a failure naming, by date or epoch, a reset over 6 hours off is not resumed: the queue stops, later briefs
  unstarted, and the run log names the reset. Instead: queue them again after it.
- `reports_handed`: every resume the runner makes names one file, `returned.md` in the session's log directory, holding each agent's
  report queued since the session last took one up, and says not to dispatch those agents again. With none waiting, no file is named.
