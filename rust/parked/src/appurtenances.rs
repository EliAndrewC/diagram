// The appurtenances stage: what it decides beyond what the seating laid. The communal wells' seats, among the houses (the cluster
// form) or beside the track out (the lane-side form), and a row village's shared wells beside its streets are each a ranked list:
// the caller asks the engine about each seat in turn and draws the first it admits. A dispersed farm's own channel
// ([`farm_water`]) comes as one finished course.
//
// Research:
//     the appurtenances' plumbing - NONE: each rule is claimed at its function or constant

pub mod farm_water;
#[cfg(feature = "python")]
pub mod py;
pub mod wells;

#[cfg(test)]
mod tests;
