// The citations, read by the claims crate's `process::cite`, so that the process claims and this check read the very same ones:
// re-exported under the names this check's modules use.

pub(super) use l7r_gate_claims::claims::process::cite::{of, read, Citation, CITED};
