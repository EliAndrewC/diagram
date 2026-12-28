// A setting's sheet (`.settings/sheets/<setting>.md`, or `general.md`) as the trial tool reads it: the figures that judge a value with
// the smallest difference that matters, the commands, the hours until the look, and the settings that affect a trial.

use std::path::Path;

use l7r_lane_facts::knobs;
use l7r_lane_facts::knobs::list::{Place, SHEETS};

use crate::measure::how_sure::known::Figure;

// The sheet of a setting with none of its own.
pub const GENERAL: &str = "general";
const AFFECTS: &str = "## Other settings that do affect a trial of it";
// The part of a figure that does not judge a value and must not get worse.
const NOT_WORSE: &str = "must not get worse";
const LOOK_AFTER: &str = "Look after: ";

#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    // Each figure a value is judged by, and each that must not get worse, with the smallest difference that matters, as `MATTERS=` takes it.
    pub judged: Vec<(Figure, String)>,
    // Every command of the table, once, its hours open as `<from>` and `<to>`, or as `<before>` and `<after>`.
    pub commands: Vec<String>,
    // The hours from the set to the look.
    pub hours: f64,
    // The settings that affect a trial, each with the reason.
    pub affects: Vec<(String, String)>,
}

// The figure a row's first cell names.
fn figure(cell: &str) -> Option<Figure> {
    [
        ("tasks landed an hour, in all", Figure::All),
        ("compiled tasks landed an hour", Figure::Compiled),
        ("documentation tasks landed an hour", Figure::Documentation),
        ("research tasks landed an hour", Figure::Research),
        ("middle minutes of a compiled task", Figure::Minutes),
        ("price of a finished task", Figure::Price),
        ("reds of a hundred handed in", Figure::Reds),
    ]
    .into_iter()
    .find_map(|(name, f)| cell.starts_with(name).then_some(f))
}

// `counts from`'s first word: a number, or a share as `20%`.
fn matters(cell: &str) -> Option<String> {
    let word = cell.split_whitespace().next()?;
    let number: f64 = word.trim_end_matches('%').parse().ok()?;
    (number > 0.0).then(|| word.to_owned())
}

// The settings named under [`AFFECTS`]: "- `<setting>`: <reason>", a reason going on over the lines after it.
fn affects(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let section = text.split_once(AFFECTS).map_or("", |(_, rest)| rest);
    let mut open = false;
    for line in section.lines().skip(1).take_while(|l| !l.starts_with('#')) {
        let named = line
            .strip_prefix("- `")
            .and_then(|l| l.split_once("`: "))
            .map(|(name, why)| (name.to_owned(), why.to_owned()));
        if let Some(row) = named {
            out.push(row);
            open = true;
        } else if line.trim().is_empty() {
            open = false;
        } else if let Some((_, why)) = out.last_mut().filter(|_| open) {
            *why = format!("{why} {}", line.trim());
        }
    }
    out
}

impl Sheet {
    // The sheet that `text` is.
    //
    // # Errors
    //
    // A row, or the line of the hours, that the tool cannot read.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut sheet = Self {
            judged: Vec::new(),
            commands: Vec::new(),
            hours: 0.0,
            affects: affects(text),
        };
        for line in text.lines().filter(|l| l.starts_with('|')) {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let [_, name, part, command, counts, _] = cells[..] else {
                continue;
            };
            if !matches!(part, "judged by" | NOT_WORSE | "explains") {
                continue;
            }
            let command = command
                .split('`')
                .nth(1)
                .filter(|c| c.starts_with("make "))
                .ok_or_else(|| format!("the row \"{name}\" names no make command"))?;
            if !sheet.commands.iter().any(|c| c == command) {
                sheet.commands.push(command.to_owned());
            }
            if part != "explains" {
                let judged = figure(name).zip(matters(counts));
                sheet.judged.push(judged.ok_or_else(|| format!("the row \"{name}\" is to be reckoned by a figure make how-sure does not reckon, or its difference \"{counts}\" does not begin with a number"))?);
            }
        }
        sheet.hours = text
            .lines()
            .find_map(|l| l.strip_prefix(LOOK_AFTER))
            .and_then(|l| l.split_whitespace().next()?.parse().ok())
            .filter(|h: &f64| *h > 0.0)
            .ok_or_else(|| format!("no line \"{LOOK_AFTER}<n> hours\""))?;
        if !text.contains("| judged by |") {
            return Err("no row is \"judged by\"".to_owned());
        }
        Ok(sheet)
    }

    // The sheet `setting` is judged by in `tree`, with its page's name: its own where its place says so, else the general one.
    //
    // # Errors
    //
    // A page that is not there or does not read.
    pub fn of(tree: &Path, setting: &str) -> Result<(String, Self), String> {
        let own = matches!(
            knobs::knob(tree, setting).map(|k| k.place),
            Ok(Some(Place::Sheet))
        );
        let name = if own { setting } else { GENERAL };
        let page = format!("{SHEETS}/{name}.md");
        let text = std::fs::read_to_string(tree.join(&page)).map_err(|e| format!("{page}: {e}"))?;
        let sheet = Self::read(&text).map_err(|why| format!("{page}: {why}"))?;
        Ok((name.to_owned(), sheet))
    }

    // Why a change of `setting` spoils a trial, by the sheet; none where the sheet does not name it.
    #[must_use]
    pub fn affected_by(&self, setting: &str) -> Option<&str> {
        self.affects
            .iter()
            .find(|(name, _)| name == setting)
            .map(|(_, why)| why.as_str())
    }
}
