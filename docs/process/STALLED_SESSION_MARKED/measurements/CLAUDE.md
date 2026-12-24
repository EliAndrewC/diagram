- The source is `~/.claude/stall-watchdog/log`, which is never swept. A stall adds a line at every pass while it lasts, so its lines
  are grouped by session and start (the line's time less its idle minutes) before they are counted.
- Right or wrong: read each stalled session's transcript, `~/.claude/projects/*/<session>.jsonl`, for what it did next. One that was
  waiting on a run or on the GM was no stall. Old transcripts are swept, so only recent stalls can be judged.
- A stall the loop missed leaves no line: it is known only when someone finds it by hand.
