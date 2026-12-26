// The known scatter: how far stretches of the same length stand from each other whatever else was going on, and so how long a trial must run
// before a difference that matters can be told from it.

use super::pool::HandIn;
use super::sums::{middle, num, spread, Block, Middle, FEWEST, Z};

// The hours of a block. GUESS: long enough to hold several hand-ins, short enough that a trial of two hours has four.
// PROCESS: GUESS
pub const BLOCK_H: f64 = 0.5;
// The hours of one turn where two values are tried by turns. GUESS: four times a warm-up of half an hour.
// PROCESS: GUESS
const TURN_H: f64 = 2.0;
// The lengths of run asked of the known scatter.
// PROCESS: NONE
pub const RUNS_H: [f64; 7] = [1.0, 2.0, 4.0, 8.0, 12.0, 24.0, 48.0];

// Two times, in seconds since the epoch.
pub type Period = (f64, f64);

#[must_use]
pub fn hours(p: Period) -> f64 {
    (p.1 - p.0) / 3600.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Figure {
    All,
    Compiled,
    Documentation,
    Minutes,
}

impl Figure {
    // The figure `FIGURE=` names.
    //
    // # Errors
    //
    // It names none.
    pub fn of(text: &str) -> Result<Self, String> {
        match text {
            "all" => Ok(Self::All),
            "compiled" => Ok(Self::Compiled),
            "documentation" => Ok(Self::Documentation),
            "minutes" => Ok(Self::Minutes),
            other => Err(format!(
                "FIGURE={other}: all, compiled, documentation or minutes"
            )),
        }
    }

    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::All => "hand-ins an hour",
            Self::Compiled => "hand-ins an hour that change a .rs or Cargo file",
            Self::Documentation => "hand-ins an hour that change no .rs or Cargo file",
            Self::Minutes => "minutes from take to hand-in, the middle one of the hand-ins that change a .rs or Cargo file (less is better)",
        }
    }

    #[must_use]
    pub fn middle(self) -> Middle {
        if self == Self::Minutes {
            Middle::Median
        } else {
            Middle::Rate
        }
    }

    // What a hand-in adds to the figure, if it counts for it.
    fn value(self, h: &HandIn) -> Option<f64> {
        match self {
            Self::All => Some(1.0),
            Self::Compiled => h.compiled.then_some(1.0),
            Self::Documentation => (!h.compiled).then_some(1.0),
            Self::Minutes => h.minutes.filter(|_| h.compiled),
        }
    }
}

// A period cut into equal blocks of about `block_h` hours, at least one, each holding what its hand-ins add to the figure.
#[must_use]
pub fn cut(p: Period, block_h: f64, figure: Figure, all: &[HandIn]) -> Vec<Block> {
    let mut n = 1_usize;
    while num(n) + 0.5 <= hours(p) / block_h {
        n += 1;
    }
    let long = (p.1 - p.0) / num(n);
    let mut blocks = vec![
        Block {
            hours: long / 3600.0,
            values: Vec::new()
        };
        n
    ];
    for h in all.iter().filter(|h| p.0 <= h.at && h.at < p.1) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a block's place in the period, at or after its start"
        )]
        let at = ((h.at - p.0) / long) as usize;
        blocks[at.min(n - 1)].values.extend(figure.value(h));
    }
    blocks
}

pub struct Known<'a> {
    pub over: Period,
    pub figure: Figure,
    pub all: &'a [HandIn],
}

impl Known<'_> {
    // The standard deviation of the difference between two stretches of `long` hours: `near`, of neighbors, which share the hour of the day
    // and the state of the machine; else of any two. None where the known hours hold too few.
    fn differ(&self, long: f64, near: bool) -> Option<f64> {
        let mut middles = Vec::new();
        let mut from = self.over.0;
        while from + long * 3600.0 <= self.over.1 {
            let to = from + long * 3600.0;
            let stretch = cut((from, to), long, self.figure, self.all);
            middles.extend(middle(&stretch, self.figure.middle()));
            from = to;
        }
        if !near {
            return Some(2.0_f64.sqrt() * spread(&middles)?);
        }
        let squares: Vec<f64> = middles.windows(2).map(|w| (w[1] - w[0]).powi(2)).collect();
        (squares.len() >= FEWEST).then(|| (squares.iter().sum::<f64>() / num(squares.len())).sqrt())
    }

    // Half the range of the difference between two sides, from how far stretches as long as the shorter side's periods differ; sides of
    // several periods tell as many differences as the side with fewer has periods.
    #[must_use]
    pub fn half(&self, before: &[Period], after: &[Period]) -> Option<f64> {
        let long = |ps: &[Period]| ps.iter().map(|p| hours(*p)).sum::<f64>() / num(ps.len());
        let shorter = long(before).min(long(after));
        let mut all: Vec<Period> = before.iter().chain(after).copied().collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let near = all.windows(2).all(|w| w[1].0 - w[0].1 <= shorter * 3600.0);
        let pairs = num(before.len().min(after.len()));
        Some(Z * self.differ(shorter, near)? / pairs.sqrt())
    }

    // The smallest difference that one run of `long` hours a side can show.
    #[must_use]
    pub fn shows(&self, long: f64) -> Option<f64> {
        Some(Z * self.differ(long, true)?)
    }

    // How long a trial must run to show `matters`, and no less than the `least` hours a side that a trial's own blocks ask for.
    #[must_use]
    pub fn needed(&self, matters: f64, least: f64) -> String {
        let one = RUNS_H
            .iter()
            .find(|h| **h >= least && self.shows(**h).is_some_and(|d| d <= matters))
            .map_or_else(
                || "no single run of up to 48 hours a side is known to be enough".to_owned(),
                |h| format!("one run of {h:.0} hours a side"),
            );
        let turns = self.shows(TURN_H).map_or_else(
            || "how many turns it takes is not known".to_owned(),
            |d| {
                let n = (d / matters)
                    .powi(2)
                    .max(least / TURN_H)
                    .ceil()
                    .max(num(FEWEST));
                format!(
                    "the two values by turns, {n:.0} turns of {TURN_H:.0} hours each ({:.0} hours a side)",
                    n * TURN_H
                )
            },
        );
        format!("To show a difference of {matters:.1}: {one}; or {turns}.\n")
    }
}
