- `python3 -I docs/process/GM_MESSAGE_ACKNOWLEDGED/measurements/mid-turn-replies.py <since> <until> <transcript>...` counts the messages the GM
  typed mid-turn, those told and those not, and how many had a line of text before the call after the notice. `LIST` as the last word
  names each by its time.
- The bounds: any line counts, one of progress too, so the figure is the most that can have been acknowledged, never how many were. A
  message with no line in time may have had one later. The transcripts kept go back to 2026-12-12, after the notice was built.
