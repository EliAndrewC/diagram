// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE CLASS TAGS OF A TASK'S BOX: whether a task's line says it is a bugfix, blocking, a detection or a measurement. The scheduling policy
// (`karo_queue::builder_queue::policy`, which re-exports these) ranks by them. They are here, below the queue, so that a crate that only
// reads a task's class does not name the queue and is not recompiled by its edits (519 T26).

pub mod severity;
pub mod status_line;

// The bugfix class's tag on a task's box, among the bracketed tags after its id.
pub const BUGFIX_TAG: &str = "[bugfix]";
// The blocking class's tag, read as [`BUGFIX_TAG`] is.
pub const BLOCKING_TAG: &str = "[blocking]";
// The detection class's tag: a task closing a gap the session found by hand, read as [`BUGFIX_TAG`] is.
pub const DETECTION_TAG: &str = "[detection]";

// Is a task a process bugfix? Its line carries [`BUGFIX_TAG`] among the bracketed tags right after its id (`- [ ] T85 [P] [bugfix]
// ...`), never one its title only quotes. `title` is the line after the id. By the tag alone: a task building a mechanism is never in
// the class by its subject. The tags are read by [`karo_records::features::line_tags::tagged`], a moved task's too.
#[must_use]
pub fn bugfix(title: &str) -> bool {
    karo_records::features::line_tags::tagged(title, BUGFIX_TAG)
}

// Is a task blocking? Its line carries [`BLOCKING_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads.
#[must_use]
pub fn blocking(title: &str) -> bool {
    karo_records::features::line_tags::tagged(title, BLOCKING_TAG)
}

// Is a task a detection? Its line carries [`DETECTION_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads: a gap the
// session found by hand, closed so a tool finds the next one.
#[must_use]
pub fn detection(title: &str) -> bool {
    karo_records::features::line_tags::tagged(title, DETECTION_TAG)
}

// Is a task a measurement? Its line is read as one by [`karo_lane_facts::builder_brief::measurement`], the reading that briefs it
// KIND=measurement: a `[measurement]` or `[measure]` tag, an opening `measure`, `re-measure` or `trace`, or `first measure` or
// `measure first` anywhere in a line with no kind tag. `title` is the line after the id.
#[must_use]
pub fn measurement(title: &str) -> bool {
    karo_lane_facts::builder_brief::measurement(&format!("- [ ] T {title}")).is_some()
}

#[cfg(test)]
mod tests;
