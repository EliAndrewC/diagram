// The rebuilt hamlet phases (feature 444 FR-010, FR-017): each a function here, called stage by stage by the Rust driver ([`driver`]).
//
// Research:
//     phases module - NONE: the extension's own machinery; each phase carries its own claims

mod counts;
mod course;
pub mod driver;
mod field;
mod hem;
mod pyrand;
mod seat;
mod sink;
pub mod spec_check;
mod water_frame;
mod waterward;
