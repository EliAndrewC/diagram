# 490-task-procedures-by-kind-2 - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T54 [kind: local/tooling] .claude/workflows/close-out.js step 3 (l.284) takes the no-triage branch only when the runner's line is exactly 'NONE'; 490 T01's close-out (2026-12-18, run wf_c117bd39-9b2) got make claims-triage's whole NONE line ('claims-triage KIND=process: no process claim is owed a triage ... TRIAGE=/tmp/l7r-check/process-triage/reply.md') in line, so it dispatched claims-triage with no bundle, which refused (NO BUNDLE) and the close-out stopped; a resume replays the same. Fix: treat a line or text carrying TRIAGE=/<path> as NONE (the one-line change: if (tb.line === 'NONE' || /\bTRIAGE=\//.test(`${tb.line || ''} ${tb.text || ''}`))), with a test of the runner returning the whole line
      research: rendering
      verify: DONE. ticked by its hand-in, in the commit holding its work (486 T05, plan D2)
