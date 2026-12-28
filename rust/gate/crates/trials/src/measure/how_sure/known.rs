// The known scatter: how far stretches of the same length stand from each other whatever else was going on, and so how long a trial must run
// before a difference that matters can be told from it.

use super::pool::{HandIn, Kind};
use super::sums::{middle, num, spread, Block, Middle, FEWEST, Z};

// The hours of a block. GUESS: long enough to hold several hand-ins, short enough that a trial of two hours has four.
// PROCESS: GUESS
pub const BLOCK_H: f64 = 0.5;
// The hours of one turn where two values are tried by turns. GUESS: four times a warm-up of half an hour.
// PROCESS: GUESS
const TURN_H: f64 = 2.0;
// The compiled tasks a stretch must hold for its middle minutes to be read into the known scatter: the middle of one or two tasks is those
// tasks' own time, hours for one that was held, and says nothing of the stretch. GUESS.
// PROCESS: GUESS
pub const TELLING_TASKS: usize = 8;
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
    Research,
    Minutes,
    Price,
    Reds,
}

impl Figure {
    // Every figure, in the order `make tasks-landed` prints them.
    // PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind
    pub const EACH: [Self; 7] = [
        Self::All,
        Self::Compiled,
        Self::Documentation,
        Self::Research,
        Self::Minutes,
        Self::Price,
        Self::Reds,
    ];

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
            "research" => Ok(Self::Research),
            "minutes" => Ok(Self::Minutes),
            "price" => Ok(Self::Price),
            "reds" => Ok(Self::Reds),
            other => Err(format!(
                "FIGURE={other}: all, compiled, documentation, research, minutes, price or reds"
            )),
        }
    }

    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::All => "tasks handed in an hour, research sessions ended among them",
            Self::Compiled => "compiled tasks an hour, a .rs or Cargo file changed in a tree that compiles",
            Self::Documentation => "documentation tasks an hour, the other hand-ins",
            Self::Research => "research tasks an hour, by the end of the session the runner started on each",
            Self::Minutes => "minutes from take to hand-in, the middle one of the compiled tasks (less is better)",
            Self::Price => "thousands of tokens a finished task took, weighed by price, the mean of them (less is better)",
            Self::Reds => "tasks of a hundred handed in that promotion put out for a red (less is better)",
        }
    }

    #[must_use]
    pub fn middle(self) -> Middle {
        match self {
            Self::Minutes => Middle::Median,
            Self::Price | Self::Reds => Middle::Mean,
            _ => Middle::Rate,
        }
    }

    // Whether less of it is better.
    #[must_use]
    pub const fn less(self) -> bool {
        matches!(self, Self::Minutes | Self::Price | Self::Reds)
    }

    // The figure over `blocks`; none where it is no rate and they hold fewer than `tasks` of them.
    #[must_use]
    pub fn over(self, blocks: &[Block], tasks: usize) -> Option<f64> {
        let held: usize = blocks.iter().map(|b| b.values.len()).sum();
        middle(blocks, self.middle()).filter(|_| self.middle() == Middle::Rate || held >= tasks)
    }

    // What a hand-in adds to the figure, if it counts for it.
    fn value(self, h: &HandIn) -> Option<f64> {
        match self {
            Self::All => Some(1.0),
            Self::Compiled => (h.kind == Kind::Compiled).then_some(1.0),
            Self::Documentation => (h.kind == Kind::Documentation).then_some(1.0),
            Self::Research => (h.kind == Kind::Research).then_some(1.0),
            Self::Minutes => h.minutes.filter(|_| h.kind == Kind::Compiled),
            Self::Price => h.price.map(|tokens| tokens / 1000.0),
            // a research session hands in no commit that promotion carries
            Self::Reds => (h.kind != Kind::Research).then_some(if h.red { 100.0 } else { 0.0 }),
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
    // and the state of the machine; else of any two. A middle is read from the stretches of `tasks` figures or more; where those are too few,
    // from every stretch, whose scatter is the wider. None where the known hours hold too few.
    fn differ(&self, long: f64, near: bool, tasks: usize) -> Option<f64> {
        self.apart(long, near, tasks)
            .or_else(|| self.apart(long, near, 0))
    }

    fn apart(&self, long: f64, near: bool, tasks: usize) -> Option<f64> {
        // steps of no length would never reach the end (S2673)
        if long <= 0.0 {
            return None;
        }
        let mut middles = Vec::new();
        let mut from = self.over.0;
        while from + long * 3600.0 <= self.over.1 {
            let to = from + long * 3600.0;
            let stretch = cut((from, to), long, self.figure, self.all);
            middles.push(self.figure.over(&stretch, tasks));
            from = to;
        }
        if !near {
            return Some(
                2.0_f64.sqrt() * spread(&middles.into_iter().flatten().collect::<Vec<_>>())?,
            );
        }
        let squares: Vec<f64> = middles
            .windows(2)
            .filter_map(|w| Some((w[1]? - w[0]?).powi(2)))
            .collect();
        (squares.len() >= FEWEST).then(|| (squares.iter().sum::<f64>() / num(squares.len())).sqrt())
    }

    // Half the range of the difference between two sides, from how far stretches as long as the shorter side's periods differ; sides of
    // several periods tell as many differences as the side with fewer has periods. Where a period of theirs holds fewer than
    // [`TELLING_TASKS`], stretches of as few are read, whose middles are as unsure as its own.
    #[must_use]
    pub fn half(&self, before: &[Period], after: &[Period]) -> Option<f64> {
        let long = |ps: &[Period]| ps.iter().map(|p| hours(*p)).sum::<f64>() / num(ps.len());
        let shorter = long(before).min(long(after));
        let mut all: Vec<Period> = before.iter().chain(after).copied().collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let near = all.windows(2).all(|w| w[1].0 - w[0].1 <= shorter * 3600.0);
        let pairs = num(before.len().min(after.len()));
        let held = |p: &Period| cut(*p, hours(*p), self.figure, self.all)[0].values.len();
        let tasks = all.iter().map(held).fold(TELLING_TASKS, usize::min);
        Some(Z * self.differ(shorter, near, tasks)? / pairs.sqrt())
    }

    // The smallest difference that one run of `long` hours a side can show.
    #[must_use]
    pub fn shows(&self, long: f64) -> Option<f64> {
        Some(Z * self.differ(long, true, TELLING_TASKS)?)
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
