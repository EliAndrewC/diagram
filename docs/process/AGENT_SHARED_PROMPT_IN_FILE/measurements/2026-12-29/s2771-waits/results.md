# S2771: the rule on a builder's waits, asked of past builders (2026-12-29)

`python3 -I waits.py 2026-12-28T21:00 2026-12-29T04:30`, over the runner-started builders' transcripts, printed:

    123 builders, 20 long messages, 20 caught; of 3017 others: 19 calls refused, 7 cut

- **Long** is a message whose calls ran over 300 s, the cache's life. 13 hold a kept wait (a check, the hand-in, `wait-reply`,
  `tail --pid`), which is cut; the other 7 wait on a builder's own script or trial, which a cut would lose, and are refused.
- **Refused though they would have ended within 240 s**: 19 calls. Each costs one short turn, where a long message costs the whole
  context written again. **Cut though they ran past 240 s**: 7, which cost a second ask and lose no run.
- **Limits**: a call's start is taken as the later of its writing and the end of the call before it; a refusal ends the message's later
  calls differently than replayed here.
