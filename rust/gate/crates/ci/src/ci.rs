// What a push asks of the gate: the route, a gated push's local conditions, the credential, and whether the idle timer runs it.

pub mod config;
pub mod features;
pub mod gated;
pub mod idle;

#[cfg(test)]
pub use karo_gate_core::ci::fixtures;
