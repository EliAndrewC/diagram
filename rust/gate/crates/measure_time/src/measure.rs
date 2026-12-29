// The modules sit under `measure`, and what they read of the crates below stands beside them, so that a path such as `crate::measure::events`
// is the same in every crate of the reports.

pub mod figures;
pub mod prompt_head;
pub mod spent;
pub mod task_time;

use karo_gate_core::measure::reply;
use karo_gate_measure_where::measure::{events, regressions, shared, where_time};
use karo_gate_trials::measure::model_trial;
