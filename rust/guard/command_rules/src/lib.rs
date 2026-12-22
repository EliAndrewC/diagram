// The guards that judge the call itself: the command's shape and spelling, the make-only rule, the waits, the guard files, a write under
// a running gate, a builder past its context (501 T46, out of `run_state`). `l7r_guard` holds every guard's place in the fixed order.

pub mod guards;
