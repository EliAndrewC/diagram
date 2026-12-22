// The guards that read what is running or was run: the gate and its review, the finished run, the watchdog, the builder pool, the
// measurements, and the guards that ask whose run or tree a call touches (494 T41, 501 T46). `l7r_guard` holds every guard's place in
// the fixed order.

pub mod guards;
