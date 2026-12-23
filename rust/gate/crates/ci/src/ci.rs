// What a push asks of the gate: the route, a gated push's local conditions, and the iteration switches.

pub mod config;
pub mod features;
pub mod gated;
pub mod switches;
pub mod via_make;

#[cfg(test)]
pub use l7r_gate_core::ci::fixtures;
