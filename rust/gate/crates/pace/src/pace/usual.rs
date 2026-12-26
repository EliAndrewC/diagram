// THE USUAL TIME OF A CRATE: the median of its builds by others in the day before the look and the hours it covers, those of the same kind (its
// library, or its tests) and profile. A task's builds are held against it, so that one that tested a single large crate is not called slow for
// the crate's size, and what is left is the hour's load or a change that made the crate slower.
//
// A day slow from end to end is its own usual and is not seen here: promotion's compile minutes a change have a fixed limit for that.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::HashMap;

use super::lines::{Line, Unit};

// The fewest builds by others that tell what is usual.
// PROCESS: GUESS
const FEWEST: usize = 3;

// Each crate, kind and profile, with the seconds of each of its builds and the line that built it.
pub struct Usual<'a>(HashMap<(&'a str, &'a str, &'a str), Vec<(f64, &'a Line)>>);

impl<'a> Usual<'a> {
    // Of every crate that `lines` compiled.
    #[must_use]
    pub fn of(lines: &'a [Line]) -> Self {
        let mut all: HashMap<_, Vec<_>> = HashMap::new();
        for l in lines.iter().filter(|l| l.is("build")) {
            for (u, secs) in l.compiled() {
                all.entry(u.sort()).or_default().push((secs, l));
            }
        }
        for builds in all.values_mut() {
            builds.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        Self(all)
    }

    // The usual seconds of `u`, without the lines that are `own`; none where fewer than [`FEWEST`] others built it.
    #[must_use]
    pub fn secs(&self, u: &Unit, own: impl Fn(&Line) -> bool) -> Option<f64> {
        let builds = self.0.get(&u.sort())?.iter();
        let others: Vec<f64> = builds.filter(|(_, l)| !own(l)).map(|(s, _)| *s).collect();
        (others.len() >= FEWEST).then(|| others[others.len() / 2])
    }
}
