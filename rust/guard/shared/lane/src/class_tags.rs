// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE CLASS TAGS OF A TASK'S BOX: whether a task's line says it is a bugfix, blocking, a detection or a measurement. The scheduling policy
// (`l7r_queue::builder_queue::policy`, which re-exports these) ranks by them. They are here, below the queue, so that a crate that only
// reads a task's class does not name the queue and is not recompiled by its edits (519 T26).

// The bugfix class's tag on a task's box, among the bracketed tags after its id.
pub const BUGFIX_TAG: &str = "[bugfix]";
// The blocking class's tag, read as [`BUGFIX_TAG`] is.
pub const BLOCKING_TAG: &str = "[blocking]";
// The detection class's tag: a task closing a gap the session found by hand, read as [`BUGFIX_TAG`] is.
pub const DETECTION_TAG: &str = "[detection]";

// Is a task a process bugfix? Its line carries [`BUGFIX_TAG`] among the bracketed tags right after its id (`- [ ] T85 [P] [bugfix]
// ...`), never one its title only quotes. `title` is the line after the id. By the tag alone: a task building a mechanism is never in
// the class by its subject. The tags are read as `l7r_records::features::waits`' `PERF_TAG` reads them: each `[...]`, a space inside one too, followed by one
// or more spaces or the line's end.
#[must_use]
pub fn bugfix(title: &str) -> bool {
    tagged(title, BUGFIX_TAG)
}

// Is a task blocking? Its line carries [`BLOCKING_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads.
#[must_use]
pub fn blocking(title: &str) -> bool {
    tagged(title, BLOCKING_TAG)
}

// Is a task a detection? Its line carries [`DETECTION_TAG`] among the bracketed tags after its id, read as [`bugfix`] reads: a gap the
// session found by hand, closed so a tool finds the next one.
#[must_use]
pub fn detection(title: &str) -> bool {
    tagged(title, DETECTION_TAG)
}

// Is a task a measurement? Its line is read as one by [`l7r_lane_facts::builder_brief::measurement`], the reading that briefs it
// KIND=measurement: a `[measurement]` or `[measure]` tag, an opening `measure`, `re-measure` or `trace`, or `first measure` or
// `measure first` anywhere. `title` is the line after the id.
#[must_use]
pub fn measurement(title: &str) -> bool {
    l7r_lane_facts::builder_brief::measurement(&format!("- [ ] T {title}")).is_some()
}

// Does `title` carry `mark` (`[word]`) among its leading bracketed tags ([`bugfix`]'s reading)?
// A moved line's old reference, `(moved from 477 T241)` or an earlier move's `(470 T86)`, stands right after the id, before the tags:
// passed over, so a moved task keeps its class.
fn tagged(title: &str, mark: &str) -> bool {
    let mut rest = title;
    if let Some((inside, after)) = rest.strip_prefix('(').and_then(|r| r.split_once(')')) {
        let reference = inside.strip_prefix("moved from ").unwrap_or(inside);
        if l7r_records::features::moved::parse(&format!("{reference}\t{reference}\t-")).is_ok() {
            rest = after.trim_start_matches(' ');
        }
    }
    while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        if !(after.is_empty() || after.starts_with(' ')) {
            return false;
        }
        if mark.get(1..mark.len() - 1) == Some(tag) {
            return true;
        }
        rest = after.trim_start_matches(' ');
    }
    false
}

#[cfg(test)]
mod tests;
