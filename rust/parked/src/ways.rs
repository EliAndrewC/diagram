// The ways: the track out of the frame, its dry exit, and the lane router with the clearance tests every way asks. They stand
// apart from the stages because the homesteads, the track stage, the farms' channels and the lane law all use them.
//
// Research:
//     the ways - NONE: the ways' machinery; each rule's claim is at the unit that keeps it
#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the stage's port, wired into STAGES when whole (feature 444 T30 D1)"
    )
)]

pub use crate::counts::Counts;

pub mod dry_exit;
pub mod gateway;
pub mod route;
pub mod squaring;
pub mod through;
pub mod track;

#[cfg(test)]
mod dry_exit_tests;
#[cfg(test)]
mod gateway_tests;
#[cfg(test)]
mod route_tests;
#[cfg(test)]
mod squaring_tests;
#[cfg(test)]
mod through_tests;
#[cfg(test)]
mod track_tests;
