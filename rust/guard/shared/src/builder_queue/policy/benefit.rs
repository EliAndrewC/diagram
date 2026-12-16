// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
// A PERFORMANCE TASK'S EXPECTED BENEFIT (461 T220; the GM 2026-11-30: "you are appropriately prioritizing these efficiency /
// performance tasks according to how important they are, i.e. how much benefit they are expected to grant?"): a field on the
// task's line, [`FORM`], which [`super::rank`] orders `[perf]` work by, the larger first, an unestimated task after every estimated
// one. `make task-add` asks a performance task for it (`BENEFIT=`, the task crate's `task_add`), and writes it after the line's
// leading tags ([`tagged`]).
//
// WHY: on 2026-11-29/30 four builder slots went to claims-walk passes and two to task-time instruction cuts, each under a minute a
// run, while lane stalls that cost 30-60 min each (464 T82, T59) waited - the class put every performance task level, and the
// feature's name and the boxes' order decided among them.
// GUARD_EDIT_OK: feature 461 T220 - a new operation, the benefit field the scheduling policy ranks performance work by

// The field's opening, as written on a task's line.
pub const OPEN: &str = "[benefit: ";
// The field's form, as a refusal names it.
pub const FORM: &str = "[benefit: <n> min/day, <source>] or [benefit: <n> turns/day, <source>] - <n> a number, <source> the record of a measured figure (a docs/records/measurements/ path, a task) or GUESS";
// The value an unknown benefit is written with (`BENEFIT_OK=`'s filing): the field present, read as unestimated.
pub const UNKNOWN: &str = "unknown, GUESS";
// Minutes of the session's wall clock one turn costs, to rank `turns/day` beside `min/day` (GUESS, a knob: unmeasured; a turn of
// the coordinating session is a notice read and a few calls). Changing it reorders only turns-estimated work against minutes.
pub const MINUTES_PER_TURN: f64 = 1.0;

// GUARD_EDIT_OK: feature 461 T248 - the line under which a perf estimate ranks after the bugfix class
// THE LINE A PERFORMANCE TASK MUST CLEAR TO RANK ABOVE A BUGFIX (461 T248), in minutes a day: a `[perf]` task whose estimate is
// under it ranks after the bugfix class, before work of no class; at or over it, and unestimated, it stays in its class. GUESS, a
// knob (`docs/process/audits/perf-over-bugfix-line.md`): on 2026-11-30 the policy ranked 462 T614 (0.5 min/day) above 464 T143, a bugfix
// that refused every landing; the open estimates that day were 0.5 and 0.2 min/day, and a stalled landing costs 30-60 min.
pub const PERF_OVER_BUGFIX_MIN: f64 = 5.0;

// Is `benefit` (a [`Benefit::milli`] value) under [`PERF_OVER_BUGFIX_MIN`]?
#[must_use]
pub fn under_line(milli: u64) -> bool {
    // the line is a small whole number of minutes, well inside u64's thousandths
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive constant of a few minutes"
    )]
    let line = (PERF_OVER_BUGFIX_MIN * 1000.0).round() as u64;
    milli < line
}

// An estimate as read.
#[derive(Debug, Clone, PartialEq)]
pub struct Benefit {
    // The number as written.
    pub n: f64,
    // `min/day` or `turns/day`.
    pub turns: bool,
    // The record it comes from, or `GUESS`.
    pub source: String,
}

impl Benefit {
    // Minutes a day, turns at [`MINUTES_PER_TURN`].
    #[must_use]
    pub fn minutes(&self) -> f64 {
        if self.turns {
            self.n * MINUTES_PER_TURN
        } else {
            self.n
        }
    }

    // Its rank's value: thousandths of a minute a day, so work compares as whole numbers.
    #[must_use]
    pub fn milli(&self) -> u64 {
        // a negative or non-finite estimate is refused by `value`, so the cast never truncates a sign
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0..=1e15 just above, well inside u64"
        )]
        let milli = (self.minutes() * 1000.0).round().clamp(0.0, 1e15) as u64;
        milli
    }

    // As a reader is told it: `45 min/day`.
    #[must_use]
    pub fn said(&self) -> String {
        format!(
            "{} {}/day",
            self.n,
            if self.turns { "turns" } else { "min" }
        )
    }
}

// The field's inside, `<n> min/day, <source>` or `<n> turns/day, <source>`, as an estimate; `unknown, ...` is none, and so is
// any other text, with why.
//
// # Errors
// What is wrong with it, naming [`FORM`].
pub fn value(inside: &str) -> Result<Benefit, String> {
    let bad = |why: &str| Err(format!("`{inside}`: {why}; the form is {FORM}"));
    let Some((figure, source)) = inside.split_once(',') else {
        return bad("no `, <source>` after the figure");
    };
    let source = source.trim();
    if source.is_empty() {
        return bad("its source is empty");
    }
    let Some((n, unit)) = figure.trim().split_once(' ') else {
        return bad("no unit after the number");
    };
    let Some(n) = n.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0) else {
        return bad("its figure is no number of 0 or more");
    };
    let turns = match unit.trim() {
        "min/day" => false,
        "turns/day" => true,
        _ => return bad("its unit is neither min/day nor turns/day"),
    };
    Ok(Benefit {
        n,
        turns,
        source: source.to_owned(),
    })
}

// The estimate a task's line carries: its first [`OPEN`] field, read by [`value`]; none where it has none or the field is
// `unknown` or malformed (a title that only quotes the form is unestimated, never ranked by it).
#[must_use]
pub fn of(title: &str) -> Option<Benefit> {
    let (_, rest) = title.split_once(OPEN)?;
    let (inside, _) = rest.split_once(']')?;
    value(inside).ok()
}

// `title` with the field `[benefit: <inside>]` written after its leading bracketed tags (`[perf] [bugfix] ...`); a title that
// carries a field already is returned as it is.
#[must_use]
pub fn tagged(title: &str, inside: &str) -> String {
    if title.contains(OPEN) {
        return title.to_owned();
    }
    let mut at = 0;
    let mut rest = title;
    while let Some(after) = rest
        .strip_prefix('[')
        .and_then(|r| r.split_once(']'))
        .map(|(_, a)| a)
    {
        if !(after.is_empty() || after.starts_with(' ')) {
            break;
        }
        let next = after.trim_start_matches(' ');
        at += rest.len() - next.len();
        rest = next;
    }
    let (head, tail) = title.split_at(at);
    let head = head.trim_end();
    let field = format!("{OPEN}{inside}]");
    match (head.is_empty(), tail.is_empty()) {
        (true, _) => format!("{field} {tail}").trim_end().to_owned(),
        (false, true) => format!("{head} {field}"),
        (false, false) => format!("{head} {field} {tail}"),
    }
}
