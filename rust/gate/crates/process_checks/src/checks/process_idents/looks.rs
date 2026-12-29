// The `looks` trigger: a process change that landed is looked at three times against the figures it named, by a tool, so that nobody has to
// remember it. This file holds the trigger's form and says which look is due; `looks/take.rs` finds what stands, runs the figures' commands,
// files what is past its line and records each look in the decision's `measurements/looks.jsonl`.
//
// A trigger names the `task` and the `rule` it serves, and three `figures`: `works`, `unbroken` (the change broke nothing else) and `used`.
// `landed` names the commit where the change landed before its trigger was written: a fix made by hand, or an older change.

use serde_json::Value;

use karo_text::regex;

pub mod asking;
pub mod clock;
pub mod kept;
mod reads;
pub mod scatter;
pub mod take;

pub const KIND: &str = "looks";
// The three figures, by the names a trigger gives them.
pub const FIGURES: [&str; 3] = [WORKS, "unbroken", USED];
// The share of past cases that the change was to catch, in the trigger's own words and then in each look's record.
pub const PAST: &str = "past_cases";
const WORKS: &str = "works";
const USED: &str = "used";

// The tasks landed and the seconds gone by that make each look due (529 FR-012), from the GM's orders of magnitude.
// PROCESS: GUESS
const LOOKS: [(usize, f64); 3] = [(10, 3_600.0), (100, 86_400.0), (1_000, 604_800.0)];
// At this many times its time a look is due however few tasks have landed.
// PROCESS: GUESS
const LATEST: f64 = 3.0;
// A miss of a figure marked `ongoing` is ongoing damage from this many times its line, or from this part of it where it must stay above.
// PROCESS: GUESS
const DAMAGE: f64 = 2.0;

pub(super) fn words<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default().trim()
}

// What the trigger `t` lacks of its form, in words; none where it is whole. `alone` is whether no trigger of another kind stands beside it.
#[must_use]
pub fn form(t: &Value, alone: bool) -> Option<String> {
    if alone {
        return Some(
            "a trigger of another kind beside it, since it is taken out after its third look"
                .to_owned(),
        );
    }
    if words(t, "task").is_empty()
        || !words(t, "rule")
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        || words(t, "rule").is_empty()
    {
        return Some(
            "task: what landed, and rule: the rule of this decision that it serves, bare"
                .to_owned(),
        );
    }
    let hex = |s: &str| s.len() >= 7 && s.chars().all(|c| c.is_ascii_hexdigit());
    if !t["landed"].is_null() && !hex(words(t, "landed")) {
        return Some("landed: a commit in hex, or none".to_owned());
    }
    FIGURES.into_iter().find_map(|name| {
        let f = &t["figures"][name];
        let read = !words(f, "target").is_empty()
            && regex::build(words(f, "figure")).is_ok_and(|r| r.captures_len() > 1)
            && (f["above"].is_number() != f["below"].is_number());
        if !f["clock"].is_null() && !f["clock"].is_boolean() {
            return Some(format!("figures.{name}: clock true, where it is a clock time, or false"));
        }
        let by = name != USED || f["by"].is_null() || matches!(f["by"].as_u64(), Some(1..=3));
        (!by || (!read && words(f, "by_hand").is_empty())).then(|| format!("figures.{name}: target (a make target and its words), figure (a pattern whose first group is the number) and one of above or below, the line it crosses; or by_hand: who reads it and how, with no_command: why no command prints it; `used` may say by: 1, 2 or 3, the look that judges it"))
    })
}

// Whether look `n` (from 1) is due once `tasks` have landed and `gone` seconds have passed.
fn due(n: usize, tasks: usize, gone: f64) -> bool {
    let (count, time) = LOOKS[n - 1];
    gone >= time && (tasks >= count || gone >= LATEST * time)
}

// The look to take now, the latest that is due and after `last`, the last one recorded (0 for none); none where none is.
#[must_use]
pub fn next(last: usize, tasks: usize, gone: f64) -> Option<usize> {
    (last + 1..=LOOKS.len())
        .rev()
        .find(|n| due(*n, tasks, gone))
}

// The least seconds that must pass before the look after `last` can be due, so that no log is read before it.
fn earliest(last: usize) -> Option<f64> {
    LOOKS.get(last).map(|(_, time)| *time)
}

// How a figure stands at a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stands {
    // On the right side of its line.
    Good,
    // The use count before the look that judges it, or a figure a person reads.
    Unjudged,
    // A clock time on a side of its line that the machine's load alone could have put it on (`clock.rs`), or a mean past it by no more than
    // its own scatter (`scatter.rs`).
    CannotTell,
    // Its command gave no number.
    Unread,
    Missed,
    // Missed, marked as ongoing damage, and far past its line.
    Damage,
}

// How the figure `f`, called `name`, stands at look `n` where its command gave `x`.
#[must_use]
pub fn stands(name: &str, f: &Value, n: usize, x: Option<f64>) -> Stands {
    if words(f, "target").is_empty() {
        return Stands::Unjudged;
    }
    let by = f["by"].as_u64().unwrap_or(3);
    if name == USED && (n as u64) < by {
        return Stands::Unjudged;
    }
    let Some(x) = x else {
        return Stands::Unread;
    };
    let (missed, far) = match (f["above"].as_f64(), f["below"].as_f64()) {
        (Some(line), _) => (x > line, x >= DAMAGE * line),
        (_, Some(line)) => (x < line, x <= line / DAMAGE),
        _ => (false, false),
    };
    match (missed, far && f["ongoing"] == true) {
        (false, _) => Stands::Good,
        (true, false) => Stands::Missed,
        (true, true) => Stands::Damage,
    }
}

// The figure's line in words: `above 3`.
fn line(f: &Value) -> String {
    let side = if f["above"].is_number() {
        "above"
    } else {
        "below"
    };
    format!("{side} {}", f[side])
}

// `text`, an `ident.json`, with the `looks` trigger of `task` and `rule` cut out and every other byte as it was; none where it holds none.
#[must_use]
pub fn without(text: &str, task: &str, rule: &str) -> Option<String> {
    let opens = text.match_indices('{').map(|(i, _)| i);
    let (from, to) = opens.skip(1).find_map(|i| {
        let mut all = serde_json::Deserializer::from_str(&text[i..]).into_iter::<Value>();
        let v = all.next()?.ok()?;
        let this = v["kind"] == KIND && words(&v, "task") == task && words(&v, "rule") == rule;
        this.then(|| (i, i + all.byte_offset()))
    })?;
    let (before, after) = (text[..from].trim_end(), &text[to..]);
    // the comma that set it apart goes with it: the one before it, or the one after where it stood first
    Some(match before.strip_suffix(',') {
        Some(kept) => format!("{kept}{after}"),
        None => {
            let rest = after.trim_start().strip_prefix(',').unwrap_or(after);
            format!("{}{}", &text[..from], rest.trim_start())
        }
    })
}

#[cfg(test)]
mod tests;
