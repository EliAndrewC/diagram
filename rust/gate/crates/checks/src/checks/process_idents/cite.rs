//! The citations (plan D9), read by the claims crate's `process::cite` since feature 479 T15 moved the reader there, so the process
//! claims read the very citations this check reads (plan D14): re-exported under the names this check's modules use.

pub(super) use l7r_gate_claims::claims::process::cite::{of, read, Citation, CITED};
