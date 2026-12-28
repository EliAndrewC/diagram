// The arithmetic of `make how-sure`: two sides cut into blocks, the range of their difference, and the word it bears out.
//
// - What happens in one hour bears on the next, so whole blocks of time are drawn again, never single hand-ins: drawing those one by one
//   would claim far more independent cases than there are.
// - A handful of blocks drawn again shows too little scatter. The range is widened for it twice: by sqrt(n / (n - 1)) for each side, and
//   by Student's t of the smaller side over the normal's 1.96.

// One block of time (or one figure of a list that carries no times).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Block {
    pub hours: f64,
    pub values: Vec<f64>,
}

// What is told of a side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Middle {
    // How many an hour.
    Rate,
    // The middle value.
    Median,
    // The sum over the count: what one costs where a few cost most of it, and a share.
    Mean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    Better,
    Worse,
    Same,
    CannotTell,
}

impl Word {
    #[must_use]
    pub const fn said(self) -> &'static str {
        match self {
            Self::Better => "BETTER",
            Self::Worse => "WORSE",
            Self::Same => "THE SAME",
            Self::CannotTell => "CANNOT TELL",
        }
    }
}

// The difference (after less before) and the range it may lie in, 19 times in 20.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub diff: f64,
    pub low: f64,
    pub high: f64,
}

impl Range {
    #[must_use]
    pub fn half(self) -> f64 {
        (self.high - self.low) / 2.0
    }
}

// Under this many blocks a side, no word but CANNOT TELL. GUESS: three blocks widen the range over twice, and say little of what a
// fourth would hold.
// PROCESS: GUESS
pub const FEWEST: usize = 4;
// 19 times in 20 of the normal curve.
// PROCESS: NONE
pub const Z: f64 = 1.96;
// How often the blocks are drawn: the range's ends move by about 2% from one seed to another.
// PROCESS: NONE
const DRAWS: usize = 4000;

#[must_use]
#[expect(clippy::cast_precision_loss, reason = "a count, far under 2^52")]
pub fn num(n: usize) -> f64 {
    n as f64
}

// The middle value; none of an empty list.
#[must_use]
pub fn median(values: &[f64]) -> Option<f64> {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    (n > 0).then(|| (v[(n - 1) / 2] + v[n / 2]) / 2.0)
}

fn middle_of<'a>(blocks: impl Iterator<Item = &'a Block>, middle: Middle) -> Option<f64> {
    let (mut hours, mut values) = (0.0, Vec::new());
    for b in blocks {
        hours += b.hours;
        values.extend_from_slice(&b.values);
    }
    match middle {
        Middle::Rate => (hours > 0.0).then(|| num(values.len()) / hours),
        Middle::Median => median(&values),
        Middle::Mean => {
            (!values.is_empty()).then(|| values.iter().sum::<f64>() / num(values.len()))
        }
    }
}

#[must_use]
pub fn middle(blocks: &[Block], how: Middle) -> Option<f64> {
    middle_of(blocks.iter(), how)
}

// Student's t at 19 times in 20, for `df` degrees of freedom; between two rows, the wider.
fn t_of(df: usize) -> f64 {
    // PROCESS: NONE
    const ROWS: [(usize, f64); 14] = [
        (60, 2.00),
        (30, 2.04),
        (20, 2.09),
        (15, 2.13),
        (12, 2.18),
        (10, 2.23),
        (8, 2.31),
        (7, 2.36),
        (6, 2.45),
        (5, 2.57),
        (4, 2.78),
        (3, 3.18),
        (2, 4.30),
        (1, 12.71),
    ];
    ROWS.iter()
        .find(|(n, _)| df >= *n)
        .map_or(12.71, |(_, t)| *t)
}

// A repeatable stream of numbers (xorshift64*): the same figures give the same range on every run.
struct Draws(u64);

impl Draws {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let drawn = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33;
        usize::try_from(drawn).unwrap_or(0) % n.max(1)
    }
}

// One side drawn again: how far its middle comes from the side's own, widened for its few blocks.
fn drawn(blocks: &[Block], own: f64, how: Middle, draws: &mut Draws) -> Option<f64> {
    let n = blocks.len();
    let picked: Vec<&Block> = (0..n).map(|_| &blocks[draws.below(n)]).collect();
    let few = (num(n) / num(n.saturating_sub(1).max(1))).sqrt();
    Some((middle_of(picked.into_iter(), how)? - own) * few)
}

// The difference and its range by drawing the blocks again; none where a side holds nothing to take a middle of.
#[must_use]
pub fn range(before: &[Block], after: &[Block], how: Middle) -> Option<Range> {
    let (a, b) = (middle(before, how)?, middle(after, how)?);
    let mut draws = Draws(0x9E37_79B9_7F4A_7C15);
    let wide = t_of(before.len().min(after.len()).saturating_sub(1)) / Z;
    let mut off: Vec<f64> = (0..DRAWS)
        .filter_map(|_| {
            let (x, y) = (
                drawn(before, a, how, &mut draws),
                drawn(after, b, how, &mut draws),
            );
            Some((y? - x?) * wide)
        })
        .collect();
    off.sort_by(f64::total_cmp);
    let at = |share: usize| off.get(off.len() * share / 1000).copied().unwrap_or(0.0);
    let diff = b - a;
    Some(Range {
        diff,
        low: diff + at(25),
        high: diff + at(975),
    })
}

// How far the values stand from their mean, as a standard deviation; none under [`FEWEST`].
#[must_use]
pub fn spread(values: &[f64]) -> Option<f64> {
    let n = num(values.len());
    let mean = values.iter().sum::<f64>() / n;
    let squares: f64 = values.iter().map(|v| (v - mean).powi(2)).sum();
    (values.len() >= FEWEST).then(|| (squares / (n - 1.0)).sqrt())
}

// The word. `matters` is the smallest difference that would, named before the trial.
#[must_use]
pub fn word(r: Range, matters: f64, fewest: usize, less_is_better: bool) -> Word {
    if fewest < FEWEST {
        Word::CannotTell
    } else if r.low >= -matters && r.high <= matters {
        Word::Same
    } else if r.low <= 0.0 && r.high >= 0.0 {
        Word::CannotTell
    } else if (r.low > 0.0) == less_is_better {
        Word::Worse
    } else {
        Word::Better
    }
}
