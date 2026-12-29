// What a task is worth, read from all that tells it and never from its `benefit:` alone: a task nobody gave a benefit is the one that is
// passed over with nobody seeing it. It is told by its benefit, by the rows of the builder's steps that a reader refused and that name
// the task to take them out, and by the minutes that its title gives over a stated time.
//
// A row whose step was adopted names the task that built the step, so its minutes are what the step costs and no task's to save.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_queue::builder_queue::called_out;
use karo_queue::builder_queue::policy::{benefit, bugfix, detection, measurement, ranks_blocking};
use serde_json::Value;

// From how many minutes a day a waiting task is one that should not be passed over (GUESS, a knob; S2451 has the same).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const FLOOR: f64 = 20.0;
// How many times the started task's minutes a waiting one's must be: less is a difference that no estimate here can tell (GUESS, a knob).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub const TIMES: f64 = 2.0;

fn built(form: &str) -> Regex {
    karo_text::regex::build(form).unwrap_or_else(|e| unreachable!("{e}"))
}

// Minutes or hours that a title gives. One after `in`, `over`, `under` and the like is a stretch or a limit and no cost, and so is one
// that `or more` follows.
static FIGURE: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r"(?x)(?<![\d.,])(?<!\b(?:in|at|by|of)\ )(?<!\b(?:for|the)\ )(?<!\b(?:over|last|past|than|each|to\ a)\ )(?<!\b(?:after|every|under|first)\ )(?<!\bspanning\ )(?<!\bwithin\ )
        (\d[\d,]*(?:\.\d+)?)(?:\ |-)?(minutes?|min|hours?|h)\b(?!\ or\ (?:more|over))",
    )
});
// A second figure of the same unit, given for a day of its own: `531 minutes on 2026-12-26 and 122 on 2026-12-27`.
static AGAIN: LazyLock<Regex> = LazyLock::new(|| {
    built(r"^ on \d{4}-\d\d-\d\d(?:,| and|, and) (\d[\d,]*(?:\.\d+)?) on \d{4}-\d\d-\d\d")
});
// A figure that is a day's already.
static A_DAY: LazyLock<Regex> =
    LazyLock::new(|| built(r"^(?: of [\w' -]{1,40})?(?:/day| (?:a|per|each|every) day)\b"));
// What makes a figure a sum of the days its sentence names, said close behind it: `on 2026-12-26`, `over 2,835 runs on 2026-12-26`, `in two
// days`, `of make wait-reply in all`. Any other is one happening's length, as a run's or a sleep's, and says nothing of a day: 16 of the 23
// tasks that a first reading of the 9 hours to 2026-12-28T14:14Z took for weighty by their titles were such.
static SUMMED: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r"(?x)^[^;:()]{0,60}?\b(?:in\ all\b | together\b
        | (?:on|over)\ \d{4}-\d\d-\d\d
        | (?:in|over|for)\ (?:the\ )?(?:last\ |past\ )?(?:\d+|two|three|four|five|six|seven)\ (?:day|hour)s\b)",
    )
});
// A stretch of days or hours in words or figures.
static STRETCH: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r"\b(?:in|over|for|last|past) (?:the )?(?:last |past )?(\d+|two|three|four|five|six|seven) (day|hour)s\b",
    )
});
// A date, and the days that follow it in short: `2026-12-26 and 27`, `2026-12-20 to 26`. One after `of` is a ruling's or a message's, as
// `the GM's order of 2026-12-23`, and no day of the figures'.
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    built(r"(?<!\bof )\b(\d{4}-\d\d)-(\d\d)(?:( to | and )(?:\d{4}-\d\d-)?(\d\d)\b(?![:\d]))?")
});

fn number(text: &str) -> f64 {
    let small = ["two", "three", "four", "five", "six", "seven"];
    let word = small.iter().zip(2_u8..).find(|(w, _)| **w == text);
    word.map_or_else(
        || text.replace(',', "").parse().unwrap_or(0.0),
        |(_, n)| f64::from(n),
    )
}

// The days that a sentence says its figures are over: a stretch in words, else the dates it names, each once; none where it says neither.
fn days(sentence: &str) -> Option<f64> {
    if let Some(c) = STRETCH.captures(sentence).ok().flatten() {
        let n = number(&c[1]);
        return Some(if &c[2] == "hour" { n / 24.0 } else { n }).filter(|n| *n > 0.0);
    }
    let mut named: BTreeSet<(String, u32)> = BTreeSet::new();
    for c in DATE.captures_iter(sentence).map_while(Result::ok) {
        let day = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
        let first = day(2).unwrap_or_default();
        let last = day(4).unwrap_or(first);
        let ranged = c.get(3).is_some_and(|m| m.as_str() == " to ");
        let all = if ranged { first..=last } else { last..=last };
        named.insert((c[1].to_owned(), first));
        named.extend(all.map(|d| (c[1].to_owned(), d)));
    }
    let n = u32::try_from(named.len()).unwrap_or(u32::MAX);
    (n > 0).then(|| f64::from(n))
}

// The most minutes a day that one sentence of `title` gives, as its own figure over its own days, with how it says it. The largest and
// not the sum: a title gives parts beside their whole.
fn stated(title: &str) -> Option<(f64, String)> {
    let mut best: Option<(f64, String)> = None;
    for sentence in title.split("; ").flat_map(|s| s.split(". ")) {
        let over = days(sentence);
        for c in FIGURE.captures_iter(sentence).map_while(Result::ok) {
            let end = c.get(0).map_or(0, |m| m.end());
            let rest = &sentence[end..];
            let second = AGAIN.captures(rest).ok().flatten();
            let mut n = number(&c[1]) + second.map_or(0.0, |s| number(&s[1]));
            if c[2].starts_with('h') {
                n *= 60.0;
            }
            let own = A_DAY.is_match(rest).unwrap_or(false);
            let over = over.filter(|_| SUMMED.is_match(rest).unwrap_or(false));
            let Some(over) = Some(1.0).filter(|_| own).or(over) else {
                continue;
            };
            let a_day = n / over;
            if best.as_ref().is_none_or(|(b, _)| a_day > *b) {
                best = Some((a_day, format!("its title: {n:.0} min over {over:.1} days")));
            }
        }
    }
    best
}

// The minutes a day of the refused steps that name each task, by its id, from the text of `builder-steps.json`; none where it cannot be read.
pub fn rows(text: &str) -> BTreeMap<String, f64> {
    static ID: LazyLock<Regex> = LazyLock::new(|| built(r"\b(?:S\d+[a-z]?|F\d+\.T\d+[a-z]?)\b"));
    let read: Value = serde_json::from_str(text).unwrap_or_default();
    let mut out: BTreeMap<String, f64> = BTreeMap::new();
    for step in read["steps"].as_array().into_iter().flatten() {
        if step["judged"]["verdict"] != "refuse" {
            continue;
        }
        let said = ["task", "approved"].map(|k| step[k].as_str().unwrap_or_default());
        let said = said.join(" ");
        let named: BTreeSet<&str> = ID
            .find_iter(&said)
            .map_while(Result::ok)
            .map(|m| m.as_str())
            .collect();
        for id in named {
            *out.entry(id.to_owned()).or_default() += step["minutes_day"].as_f64().unwrap_or(0.0);
        }
    }
    out
}

// What is known of a task from every text of it: its line as it stood and its line now.
#[derive(Debug, Default)]
pub struct Known {
    // the class that the queue puts first whatever its minutes, where it has one
    raised: Option<Weight>,
    bug: bool,
    // a measurement, by its tag or its opening verb, or by its file's `type:`, which the queue does not read
    pub measures: bool,
    // the most minutes a day anything gives it, and where that was read
    minutes: Option<(f64, String)>,
    // the days of what the GM said that its title gives
    called: Vec<String>,
}

impl Known {
    fn gives(&mut self, told: Option<(f64, String)>) {
        if let Some((n, from)) = told {
            if self.minutes.as_ref().is_none_or(|(b, _)| n > *b) {
                self.minutes = Some((n, from));
            }
        }
    }

    // `line` read too, a task's line after its id.
    pub fn read(&mut self, line: &str) {
        let title = line.lines().next().unwrap_or_default();
        if ranks_blocking(title) {
            self.raised = Some(Weight::First);
        } else if detection(title) {
            self.raised = self.raised.or(Some(Weight::Detection));
        }
        self.bug |= bugfix(title);
        self.measures |= measurement(title);
        self.gives(benefit::of(title).map(|b| (b.minutes(), format!("its benefit, {}", b.source))));
        self.gives(stated(title));
        let called = called_out::dates(title).into_iter().map(str::to_owned);
        self.called.extend(called);
    }

    // The refused steps that name it, `minutes` a day together.
    pub fn step(&mut self, minutes: f64) {
        self.gives(Some((minutes, "the refused steps that name it".to_owned())));
    }

    // Its weight at `at`, epoch seconds.
    pub fn at(&self, at: f64) -> Weight {
        let minutes = self.minutes.as_ref().map(|(n, _)| Weight::Minutes(*n));
        if self.raised == Some(Weight::First) {
            Weight::First
        } else if self.called.iter().any(|d| called_out::is_fresh(d, at)) {
            Weight::Called
        } else {
            self.raised.or(minutes).unwrap_or(Weight::Untold)
        }
    }

    // Whether it is a bug whose harm nothing tells at `at`. No field of a filing says that a bug lost work or gave a wrong result unseen, and
    // a program reading the text found 5 of 8 such (S2456), so these are counted and never weighed.
    pub fn harm_untold(&self, at: f64) -> bool {
        self.bug && self.at(at) < Weight::Detection
    }

    // Its weight as a line of the report says it, with where it was read.
    pub fn said(&self, weight: Weight) -> String {
        match (weight, &self.minutes) {
            (Weight::First, _) => "it blocks other work".to_owned(),
            (Weight::Detection, _) => "it closes a gap found by hand".to_owned(),
            (Weight::Called, _) => "the GM called it out".to_owned(),
            (_, Some((n, from))) => format!("{n:.0} min/day ({from})"),
            _ => "worth untold".to_owned(),
        }
    }
}

// How much a task weighs, the least first.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Weight {
    Untold,
    Minutes(f64),
    // `[detection]`: a gap in the tools that a session found by hand
    Detection,
    Called,
    // `[blocking]`, and a bug that names a stopped lane, runner or landing
    First,
}

impl Weight {
    // Whether a waiting task of this weight should have gone before one of weight `started`, by the queue's own order: what blocks others
    // first, then what the GM named, then `[detection]`. Where nothing the GM named waits the queue puts `[detection]` before blocking work,
    // and where something does the start is bad by that, so blocking work is not held against such a start.
    pub fn outweighs(self, started: Self) -> bool {
        let less = match started {
            Self::Untold => 0.0,
            Self::Minutes(n) => n,
            Self::Detection => return self == Self::Called,
            Self::Called | Self::First => return false,
        };
        match self {
            Self::Untold => false,
            Self::Minutes(n) => n >= FLOOR && n >= TIMES * less,
            Self::Detection | Self::Called | Self::First => true,
        }
    }

    // Whether the queue starts it though a builder holds its files.
    pub fn is_urgent(self) -> bool {
        matches!(self, Self::Detection | Self::First)
    }
}

#[cfg(test)]
mod tests;
