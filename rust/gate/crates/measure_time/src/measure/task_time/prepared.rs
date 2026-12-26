// The lines of a report, read into files and prepared there, so that no list of a window's lines is ever held (S1796). [`super::load`] is
// the same reading into two lists, for a reader of a short window.
//
// Each log's lines are sorted and written as one stretch ([`read`]). The stretches are then read back as one, the stream's merged by
// time, the set-aside lines' log by log, and written again as the report reads them ([`Written::prepared`]): retagged a few thousand at
// a time, those that no table reads left out.

use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

use super::super::events::{is, or_s, s, t_of, Event, Raised, Stored, Stretch, Writing};
use super::super::where_time::columns;
use super::{book, log_lines, window_of};

// How many lines are held while they are retagged. GUESS, a knob.
// PROCESS: NONE
const HELD: usize = 4_096;

// A change made to lines before any table reads them.
pub(super) type Change<'a> = &'a dyn Fn(&mut [Event]);

// The logs' lines as they are written, each log's stretch in time order.
pub(super) struct Written {
    lines: Stored,
    stream: Vec<Stretch>,
    aside: Vec<Stretch>,
    // Every session a line of the stream names.
    pub(super) sids: Vec<String>,
    window: (f64, f64),
}

// The lines the report reads.
pub(super) struct Prepared {
    // Every log's lines inside the window, each tagged with its log's `feature`, in time order.
    pub(super) stream: Stored,
    // The lines set aside from the stream, but for those that only the runs read ([`runs_alone`]).
    pub(super) aside: Vec<Event>,
    // The window, in seconds since the epoch.
    pub(super) window: (f64, f64),
}

// Reads the lines [`super::load`] names into a file.
//
// # Errors
//
// As [`super::load`], or the file cannot be written.
pub(super) fn read(
    logs: &[(String, PathBuf)],
    since: &str,
    until: &str,
) -> Result<Written, Raised> {
    let mut w = Writing::new()?;
    let (mut stream, mut aside) = (Vec::new(), Vec::new());
    let (mut sids, mut last) = (BTreeSet::new(), f64::NEG_INFINITY);
    for log in logs {
        let (lines, apart) = log_lines(log, since, until)?;
        for e in &lines {
            let sid = s(e, "sid");
            if !sids.contains(&sid) {
                sids.insert(sid);
            }
        }
        for e in lines.iter().chain(&apart) {
            last = last.max(t_of(e)?);
        }
        stream.push(w.put(&lines)?);
        aside.push(w.put(&apart)?);
    }
    Ok(Written {
        lines: w.done()?,
        stream,
        aside,
        sids: sids.into_iter().collect(),
        window: window_of(since, until, last)?,
    })
}

// `lines`, each changed by `change`, written to a file: those `keep` takes, in their order.
fn rewritten(
    mut lines: impl Iterator<Item = Event>,
    change: Change,
    mut keep: impl FnMut(&Event) -> bool,
) -> Result<Stored, Raised> {
    let mut w = Writing::new()?;
    loop {
        let mut held: Vec<Event> = lines.by_ref().take(HELD).collect();
        if held.is_empty() {
            return w.done();
        }
        change(&mut held);
        held.retain(&mut keep);
        w.put(&held)?;
    }
}

// Whether no table of the times reads the line `p`: a `Phase` line of the Rust tools that is booked to no category and counted as no run (a
// format pass, a word on the build slots), of no check whose lines are booked by the union of all their spans (the correctness tier's and
// the lane's runs').
fn unread(p: &Event) -> bool {
    runs_alone(p) && columns::category(p).is_none() && columns::ran::kind(p).is_none()
}

// Whether the runs alone read the line `p`, to tie it to the run that holds it: a `Phase` line of the Rust tools that is no lint and of
// no check whose lines are booked by the union of all their spans.
fn runs_alone(p: &Event) -> bool {
    is(p, "ev", "Phase")
        && is(p, "src", "rust")
        && !is(p, "step", "lint")
        && !is(p, "make", book::tier::CHECK_GOAL)
        && p.get(book::lane::TAG).is_none()
}

impl Written {
    // The lines as the report reads them, the stream's changed by `on_stream` and the set-aside ones by `on_aside`; and every set-aside
    // line in a file, for the runs.
    //
    // # Errors
    //
    // A file cannot be written or read back.
    pub(super) fn prepared(
        self,
        on_stream: Change,
        on_aside: Change,
    ) -> Result<(Prepared, Stored), Raised> {
        let stream = rewritten(self.lines.merged(&self.stream), on_stream, |_| true)?;
        let apart = self.aside.iter().flat_map(|a| self.lines.stretch(*a));
        // a landing's `464:T12` is of the feature that the first line of that number names (`own_key`), so each feature's first line stays
        let mut features = HashSet::new();
        let mut aside = Vec::new();
        let every = rewritten(apart, on_aside, |p| {
            if unread(p) {
                return false;
            }
            if features.insert(or_s(p, "feature")) || !runs_alone(p) {
                aside.push(p.clone());
            }
            true
        })?;
        self.lines.whole()?;
        aside.shrink_to_fit();
        let window = self.window;
        Ok((
            Prepared {
                stream,
                aside,
                window,
            },
            every,
        ))
    }
}

#[cfg(test)]
#[path = "prepared_tests.rs"]
mod tests;
