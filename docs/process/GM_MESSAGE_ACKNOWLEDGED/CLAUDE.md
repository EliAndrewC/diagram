A message the GM types while the coordinating session works is told to the session, to be acknowledged in one line

- `mid_turn_message_told`: on the first tool call after such a message reaches the session, a notice gives its time and opening words, and
  asks for one line of text that acknowledges it before the next call, if no line has yet. It is said once a message. Of several that
  came since the session was last woken, the newest alone is told. A message that starts a turn, and a background task's
  notification, get no notice. Told to the coordinating session alone, as `TOOL_CALLS_BATCHED.wake_turns_noticed` tells it apart.
- `text_is_no_bar`: a line written since the message does not silence the notice. A session whose line did acknowledge it goes on.

It is a notice and refuses nothing, so it has no escape.
