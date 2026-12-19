# SESSION_SET_DOWN_CHECKED: a stopped session with work open is checked again after an idle wait

## The decision

After a session's Stop, a background idle check waits and looks again, and a session that has stopped with its feature's work open and nothing of its own, nor a builder the lane's runner started, still running is told to go on or set the feature down; the check, not a Stop that waits on running work, says the block (feature 385 T70; 451 T183).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `IDLE_SECS`, `L7R_IDLE_CHECK_SECS` (shared `guards/set_down_hooks/idle.rs`) | 300 s | GUESS (451 T183) | the GM's "a cron that fires every 5 minutes"; the idle check's wakes against the session's real idle spans |
