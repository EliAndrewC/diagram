// `make how-sure`: two periods of the pool's hand-ins, or two lists of figures, compared, and how sure the difference is.
//
// It prints each side's count and middle, the difference with its range, and one of BETTER, WORSE, THE SAME or CANNOT TELL. The range is
// the wider of two:
// - the blocks of the two sides drawn again ([`sums`]);
// - for periods, how far earlier stretches of the same length stand from each other whatever else was going on ([`known`]). Two
//   neighboring hours are alike, so the blocks of one short period cannot show how much one evening differs from the next.
//
// With no two sides named it is asked before a trial: the difference a run of each length can show, against that known scatter.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{parse_with, Parsed, Spec};
use karo_gate_core::record::repo::git_out;
use karo_lane_facts::machine_load;
use karo_os::iso::{epoch, utc};
use karo_text::layout::common_git_dir;

use super::reply;
use crate::Reply;

pub mod known;
pub mod pool;
pub mod sums;
#[cfg(test)]
mod tests;

use known::{cut, hours, Figure, Known, Period, BLOCK_H, RUNS_H};
use pool::{HandIn, Kind};
use sums::{median, middle, num, range, word, Block, Middle, Range, Word, FEWEST};

const USAGE: &str = "usage: make how-sure MATTERS=<n>|<n>% BEFORE=\"<from>..<to> ...\" AFTER=\"<from>..<to> ...\" [FIGURE=all|compiled|documentation|research|minutes|price|reds] [SCATTER=<from>..<to>] [COUNTS=\"<before> <after>\"]\n   or: make how-sure MATTERS=<n>|<n>% BEFORE=\"<figures>\"|<file> AFTER=\"<figures>\"|<file> [LESS=1]   (a file's line: [<ISO UTC>] <figure>)\n   or, before a trial: make how-sure MATTERS=<n>|<n>% [FIGURE=] [SCATTER=]\n   MATTERS= is the smallest difference that would matter, named before the trial; an end is <N>h ago or an ISO UTC time";

// The days before the first period that the known scatter is read from. GUESS: a week holds each hour of the day and each day.
// PROCESS: GUESS
const KNOWN_DAYS: f64 = 7.0;

// What was asked, but for the two sides.
struct Ask<'a> {
    matters: &'a str,
    counts: Vec<f64>,
    less: bool,
    now: f64,
}

// An end of a period: `<N>h` before now, or an ISO UTC time.
pub(super) fn end(text: &str, now: f64) -> Result<f64, String> {
    let at = match text.strip_suffix('h').map(str::parse::<f64>) {
        Some(Ok(h)) => now - h * 3600.0,
        _ => epoch(text),
    };
    if at > 0.0 {
        Ok(at)
    } else {
        Err(format!("'{text}': <N>h ago or an ISO UTC time"))
    }
}

// `<from>..<to>`. One that ends after now would count the hours to come as empty ones.
fn period(text: &str, now: f64) -> Result<Period, String> {
    let (from, to) = text
        .split_once("..")
        .ok_or_else(|| format!("'{text}': a period is <from>..<to>"))?;
    let (from, to) = (end(from, now)?, end(to, now)?);
    if from < to && to <= now {
        Ok((from, to))
    } else {
        Err(format!(
            "'{text}': a period ends after its start and not after now"
        ))
    }
}

// `MATTERS=`: a number, or a share of the earlier side's middle.
fn matters_of(text: &str, middle: f64) -> Result<f64, String> {
    let read = match text.strip_suffix('%') {
        Some(n) => n.parse().map(|n: f64| n / 100.0 * middle),
        None => text.parse(),
    };
    read.ok()
        .filter(|m: &f64| *m > 0.0 && m.is_finite())
        .ok_or_else(|| format!("MATTERS={text}: a number above 0, or <n>%"))
}

// The blocks that say something of the middle: one with no hand-in is a rate of nothing, but holds no middle value.
fn telling(blocks: &[Block], how: Middle) -> usize {
    blocks
        .iter()
        .filter(|b| how == Middle::Rate || !b.values.is_empty())
        .count()
}

// What is told of two sides, and what it rests on.
struct Told {
    text: String,
    word: Word,
    matters: f64,
    // The range of the blocks drawn again, without the known scatter.
    drawn: Range,
    // The range with it, by which the word is given.
    range: Range,
    // The middle of each side.
    sides: (f64, f64),
}

impl Told {
    // How many times as long the sides must be for the drawn range to come inside what matters: it narrows with the root of the blocks.
    fn longer(&self) -> f64 {
        (self.drawn.half() / self.matters).powi(2)
    }
}

fn side_row(side: &str, blocks: &[Block], how: Middle) -> String {
    format!(
        "| {side} | {} | {} | {:.1} |\n",
        blocks.iter().map(|b| b.values.len()).sum::<usize>(),
        telling(blocks, how),
        middle(blocks, how).unwrap_or_default()
    )
}

// The table of the two sides, the difference with its range, and the word. `known` is half the range the known scatter gives.
fn told(
    ask: &Ask,
    name: &str,
    how: Middle,
    (before, after): (&[Block], &[Block]),
    known: Option<f64>,
) -> Result<Told, String> {
    let drawn = range(before, after, how).ok_or("a side holds no figure to compare")?;
    let matters = matters_of(ask.matters, middle(before, how).unwrap_or_default())?;
    let half = known.unwrap_or(0.0);
    let r = Range {
        diff: drawn.diff,
        low: drawn.low.min(drawn.diff - half),
        high: drawn.high.max(drawn.diff + half),
    };
    let fewest = telling(before, how).min(telling(after, how));
    let word = word(r, matters, fewest, ask.less);
    let scatter = known.map_or_else(
        || "The scatter of earlier hours: not known.".to_owned(),
        |h| format!("Two stretches as long, of the known scatter, differ by up to {h:.1}."),
    );
    let mut text = format!(
        "# How sure is it (make how-sure)\n\n{name}\n\n| side | figures | blocks | middle |\n|---|---|---|---|\n{}{}\n\
         Difference {:+.1}, and it may be anything from {:+.1} to {:+.1} (19 times in 20). What would matter, named beforehand: {matters:.1}.\n\
         Blocks drawn again: {:+.1} to {:+.1}. {scatter}\n\n**{}**\n\n",
        side_row("before", before, how),
        side_row("after", after, how),
        r.diff,
        r.low,
        r.high,
        drawn.low,
        drawn.high,
        word.said()
    );
    if fewest < FEWEST {
        let _ = writeln!(
            text,
            "A side has fewer than {FEWEST} blocks: too few for any other word."
        );
    }
    // PROCESS: `SETTING_CHANGED_WITHOUT_TASK.unsure_keeps_higher`
    if word == Word::CannotTell {
        text += "Write it as CANNOT TELL, never as \"no difference\": a difference that matters may be there.\n";
        if let [a, b] = ask.counts[..] {
            let _ = writeln!(text, "Of the two counts keep the higher, {}.", a.max(b));
        }
    }
    Ok(Told {
        text,
        word,
        matters,
        drawn,
        range: r,
        sides: (
            middle(before, how).unwrap_or_default(),
            middle(after, how).unwrap_or_default(),
        ),
    })
}

// A figure that got worse by what matters or more, whatever the total did: compiled tasks fewer or longer, which is a squeeze, a higher price
// a task, or more put out for a red. It is told where the word is unsure too, since one evening's figures are seldom sure.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    No,
    Possible,
    Sure,
}

fn lost(figure: Figure, told: &Told) -> Loss {
    let worse = match figure {
        Figure::Compiled => -told.drawn.diff,
        _ if figure.less() => told.drawn.diff,
        _ => return Loss::No,
    };
    match told.word {
        Word::Worse => Loss::Sure,
        Word::CannotTell if worse >= told.matters => Loss::Possible,
        _ => Loss::No,
    }
}

fn loss(figure: Figure, told: &Told) -> String {
    let worse = told.drawn.diff.abs();
    let how = match figure {
        Figure::Minutes => "more minutes for a compiled task",
        Figure::Price => "thousand tokens more a finished task, by price",
        Figure::Reds => "more of a hundred put out for a red",
        _ => "fewer compiled tasks an hour",
    };
    // what must not get worse is told as a trade, never as a squeeze
    if matches!(figure, Figure::Price | Figure::Reds) {
        return match lost(figure, told) {
            Loss::Sure => format!("IT MUST NOT GET WORSE AND DID, {worse:.1} {how}: tell it beside the total's word, as a trade and no gain.\n"),
            Loss::Possible => format!("IT MUST NOT GET WORSE AND MAY HAVE, {worse:.1} {how}, past the {:.1} that would matter but not sure: tell it as that beside the total's word.\n", told.matters),
            Loss::No => String::new(),
        };
    }
    match lost(figure, told) {
        Loss::Sure => format!("A SQUEEZE of compiled work, {worse:.1} {how}: where the total is not WORSE, tell it as one and as no gain.\n"),
        Loss::Possible => format!("A POSSIBLE SQUEEZE of compiled work, {worse:.1} {how}, past the {:.1} that would matter but not sure: tell it as one beside the total's word. It takes no value back by itself.\n", told.matters),
        Loss::No => String::new(),
    }
}

// What a side's hand-ins were, so that a reader sees whether the work was alike.
fn alike(side: &str, periods: &[Period], all: &[HandIn]) -> String {
    let mine: Vec<&HandIn> = all
        .iter()
        .filter(|h| periods.iter().any(|p| p.0 <= h.at && h.at < p.1))
        .collect();
    let compiled: Vec<&&HandIn> = mine.iter().filter(|h| h.kind == Kind::Compiled).collect();
    let minutes: Vec<f64> = compiled.iter().filter_map(|h| h.minutes).collect();
    format!(
        "- {side}: {:.1} hours; {} of {} tasks were compiled ones, the middle one {} minutes after its take\n",
        periods.iter().map(|p| hours(*p)).sum::<f64>(),
        compiled.len(),
        mine.len(),
        median(&minutes).map_or_else(|| "-".to_owned(), |m| format!("{m:.1}")),
    )
}

pub(super) fn stamp(at: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "seconds since the epoch, after it"
    )]
    let secs = at.max(0.0) as u64;
    utc(secs)
}

// Every name the settings' record has had: a search of the history finds a commit by the name it had then.
const RECORD_NAMES: [&str; 3] = [
    karo_text::settings_file::SWITCHES,
    ".settings/switches.json",
    "docs/settings/switches.json",
];

// The commits that touched the settings between two times, of this tree's history and staging's, each as git's `format` shows it.
pub(super) fn settings_moved(root: &Path, (from, to): Period, format: &str) -> String {
    let format = format!("--format={format}");
    let (since, until) = (
        format!("--since={}", stamp(from)),
        format!("--until={}", stamp(to)),
    );
    let mut words = vec![
        "log",
        "--branches=staging",
        "HEAD",
        &since,
        &until,
        &format,
        "--",
    ];
    words.extend(RECORD_NAMES);
    git_out(root, &words)
}

// What the word cannot say: whether the work was alike, and what else changed.
fn beside(root: &Path, before: &[Period], after: &[Period], all: &[HandIn]) -> String {
    let every = || before.iter().chain(after);
    let span = (
        every().map(|p| p.0).fold(f64::INFINITY, f64::min),
        every().map(|p| p.1).fold(0.0, f64::max),
    );
    let moved = Some(settings_moved(root, span, "- %cI %s"))
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| "- none\n".to_owned());
    let load = |of: &[Period]| machine_load::over(&common_git_dir(root), of);
    let busy = machine_load::compared(load(before).as_ref(), load(after).as_ref());
    format!(
        "\n## Say beside it: was the work alike, and what else changed\n\n{}{}\n{busy}\n\n\
         Settings committed from the first start to the last end (say of each whether it bears on the figure, and the same of the code that landed):\n\n{moved}\n\
         Where the sides are not alike, or something else changed, try the two values by turns.\n",
        alike("before", before, all),
        alike("after", after, all),
    )
}

// The hand-ins of the log that fall in any of `periods`, each marked as compiled or not.
pub(super) fn held(root: &Path, periods: &[Period]) -> Result<Vec<HandIn>, String> {
    let mut all = pool::read(&common_git_dir(root))?;
    all.retain(|h| periods.iter().any(|p| p.0 <= h.at && h.at < p.1));
    pool::mark(root, &mut all);
    pool::researched_for(&super::home().join(".claude/projects"), &mut all);
    Ok(all)
}

// The hours the known scatter is read from: those named, or the week before `first`.
fn scatter(p: &Parsed, now: f64, first: f64) -> Result<Period, String> {
    match p.text("--scatter", "") {
        "" => Ok(week_before(first)),
        named => period(named, now),
    }
}

// The blocks of a side's periods.
fn blocks(ps: &[Period], figure: Figure, all: &[HandIn]) -> Vec<Block> {
    ps.iter()
        .flat_map(|p| cut(*p, BLOCK_H, figure, all))
        .collect()
}

// One figure of two periods, as `make how-sure` reckons it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Compared {
    pub word: Word,
    pub before: f64,
    pub after: f64,
    pub low: f64,
    pub high: f64,
    pub loss: Loss,
}

// The week before `first`, which the known scatter is read from.
pub(super) fn week_before(first: f64) -> Period {
    (first - KNOWN_DAYS * 86_400.0, first)
}

// Why two sides cannot be compared: one of them is shorter than a block. A setting set again within its warm-up has no hours before it.
pub(super) fn too_short(before: Period, after: Period) -> Option<String> {
    let least = hours(before).min(hours(after));
    (least < BLOCK_H).then(|| {
        let (long, block) = (least * 60.0, BLOCK_H * 60.0);
        format!("one side is {long:.0} minutes long, under the {block:.0} of a block")
    })
}

// `figure` of the two periods among the hand-ins `all`, which hold the week before the first too; `matters` as `MATTERS=` takes it.
pub(super) fn compared(
    all: &[HandIn],
    figure: Figure,
    matters: &str,
    (before, after): (Period, Period),
) -> Result<Compared, String> {
    if let Some(why) = too_short(before, after) {
        return Err(why);
    }
    let known = Known {
        over: week_before(before.0),
        figure,
        all,
    };
    let ask = Ask {
        matters,
        counts: Vec::new(),
        less: figure.less(),
        now: after.1,
    };
    let sides = (
        &blocks(&[before], figure, all)[..],
        &blocks(&[after], figure, all)[..],
    );
    let half = known.half(&[before], &[after]);
    let told = told(&ask, figure.said(), figure.middle(), sides, half)?;
    Ok(Compared {
        word: told.word,
        before: told.sides.0,
        after: told.sides.1,
        low: told.range.low,
        high: told.range.high,
        loss: lost(figure, &told),
    })
}

// Two sides of periods.
fn periods(p: &Parsed, ask: &mut Ask, root: &Path) -> Result<String, String> {
    let figure = Figure::of(p.text("--figure", "all"))?;
    let read = |flag: &str| {
        p.text(flag, "")
            .split_whitespace()
            .map(|t| period(t, ask.now))
            .collect::<Result<Vec<_>, _>>()
    };
    let (before, after) = (read("--before")?, read("--after")?);
    let mut asked: Vec<Period> = before.iter().chain(&after).copied().collect();
    let first = asked.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let over = scatter(p, ask.now, first)?;
    asked.push(over);
    let all = held(root, &asked)?;
    let known = Known {
        over,
        figure,
        all: &all,
    };
    ask.less |= figure.less();
    let name = format!(
        "{}; the known scatter: {} to {}",
        figure.said(),
        stamp(over.0),
        stamp(over.1)
    );
    let sides = (
        &blocks(&before, figure, &all)[..],
        &blocks(&after, figure, &all)[..],
    );
    let half = known.half(&before, &after);
    let mut told = told(ask, &name, figure.middle(), sides, half)?;
    told.text += &loss(figure, &told);
    if told.word == Word::CannotTell {
        let longest = |ps: &[Period]| ps.iter().map(|p| hours(*p)).sum::<f64>();
        let least = longest(&before).max(longest(&after)) * told.longer();
        told.text += &known.needed(told.matters, least);
    }
    Ok(told.text + &pool::unpriced(&all) + &beside(root, &before, &after, &all))
}

// Before a trial: what a run of each length can show.
fn beforehand(p: &Parsed, ask: &Ask, root: &Path) -> Result<String, String> {
    let figure = Figure::of(p.text("--figure", "all"))?;
    let over = scatter(p, ask.now, ask.now)?;
    let all = held(root, &[over])?;
    let known = Known {
        over,
        figure,
        all: &all,
    };
    let own = middle(&cut(over, BLOCK_H, figure, &all), figure.middle())
        .ok_or("the known hours hold no such hand-in")?;
    let matters = matters_of(ask.matters, own)?;
    let mut text = format!(
        "# What a trial can show (make how-sure)\n\n{}; {} to {}: {own:.1}\n\n| hours a side | the smallest difference it can show |\n|---|---|\n",
        figure.said(),
        stamp(over.0),
        stamp(over.1)
    );
    for h in RUNS_H {
        let shown = known.shows(h).map_or_else(
            || "too few such stretches".to_owned(),
            |d| format!("{d:.1}"),
        );
        let _ = writeln!(text, "| {h:.0} | {shown} |");
    }
    Ok(text + "\n" + &known.needed(matters, 0.0) + &pool::unpriced(&all))
}

// A side given as figures, or as a file of them: a line is a figure, or an ISO UTC time and a figure. The figures of one half hour are
// one block; a figure with no time is a block of its own.
fn listed(text: &str) -> Result<Vec<Block>, String> {
    let whole = std::fs::read_to_string(text)
        .unwrap_or_else(|_| text.to_owned())
        .replace(',', " ");
    let mut blocks: Vec<(Option<f64>, Block)> = Vec::new();
    let mut at = None;
    for word in whole.split_whitespace() {
        if epoch(word) > 0.0 {
            at = Some((epoch(word) / (BLOCK_H * 3600.0)).floor());
            continue;
        }
        let value = word
            .parse()
            .map_err(|_| format!("'{word}': a figure, or a file of them"))?;
        match blocks.iter_mut().find(|(t, _)| at.is_some() && *t == at) {
            Some((_, b)) => b.values.push(value),
            None => blocks.push((
                at,
                Block {
                    hours: BLOCK_H,
                    values: vec![value],
                },
            )),
        }
        at = None;
    }
    Ok(blocks.into_iter().map(|(_, b)| b).collect())
}

// Two lists of figures.
fn lists(p: &Parsed, ask: &Ask) -> Result<String, String> {
    let (before, after) = (
        listed(p.text("--before", ""))?,
        listed(p.text("--after", ""))?,
    );
    let better = if ask.less { "less" } else { "more" };
    let name = format!("figures given by hand, {better} is better");
    let mut told = told(ask, &name, Middle::Median, (&before, &after), None)?;
    // two or three blocks have no scatter to reckon from
    if before.len().min(after.len()) < FEWEST {
        let _ = writeln!(
            told.text,
            "Take {FEWEST} figures a side at least, and ask again."
        );
    } else if told.word == Word::CannotTell {
        let more = num(before.len().max(after.len())) * told.longer();
        let _ = writeln!(
            told.text,
            "To show a difference of {:.1}: about {:.0} blocks a side, at this scatter.",
            told.matters,
            more.ceil().max(num(FEWEST))
        );
    }
    told.text += "\nSay beside it whether the cases were alike and what else changed between the two. A figure with no time is taken as independent of the others.\n";
    Ok(told.text)
}

fn counts_of(text: &str) -> Result<Vec<f64>, String> {
    let read: Result<Vec<f64>, _> = text.split_whitespace().map(str::parse).collect();
    read.ok()
        .filter(|c| c.is_empty() || c.len() == 2)
        .ok_or_else(|| format!("COUNTS={text}: the count before and the count after"))
}

// `karo-gate measure how-sure --matters M [--before S --after S] [--figure F] [--scatter P] [--counts "A B"] [--less] [--root R]`.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let specs = [
        Spec::value("--matters"),
        Spec::value("--before"),
        Spec::value("--after"),
        Spec::value("--figure"),
        Spec::value("--scatter"),
        Spec::value("--counts"),
        Spec::flag("--less"),
        Spec::value("--root"),
    ];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{USAGE}\n{why}\n"), 2),
    };
    let (before, after) = (p.text("--before", ""), p.text("--after", ""));
    if p.text("--matters", "").is_empty() || before.is_empty() != after.is_empty() {
        let why = "how-sure: MATTERS= is needed, and both of BEFORE= and AFTER= or neither";
        return reply(String::new(), format!("{USAGE}\n{why}\n"), 2);
    }
    let root = Path::new(p.text("--root", "."));
    let said = counts_of(p.text("--counts", "")).and_then(|counts| {
        let mut ask = Ask {
            matters: p.text("--matters", ""),
            counts,
            less: p.on("--less"),
            now,
        };
        if before.is_empty() {
            beforehand(&p, &ask, root)
        } else if before.contains("..") && !Path::new(before).is_file() {
            periods(&p, &mut ask, root)
        } else {
            lists(&p, &ask)
        }
    });
    match said {
        Ok(text) => reply(text, String::new(), 0),
        Err(why) => reply(String::new(), format!("how-sure: {why}\n"), 1),
    }
}
