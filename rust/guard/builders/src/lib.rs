// The guards on the builders and the pool that holds them: a builder's writes, reads, checks and stop, and the coordinator's Stop over an idle
// pool or a stalled lane (501 T94, out of `session`). `l7r_guard` holds every guard's place in the fixed order.

pub mod guards;
