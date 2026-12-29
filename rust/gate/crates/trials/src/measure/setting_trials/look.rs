// `measure trials look`: each trial whose span has passed, judged by its sheet's figures over the hours before and after the set. Its line
// goes to the repository ([`record::kept`]) and to the trials' log; the runner tells the session what the log's line has under `tell`.

use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_lane_facts::machine_load;
use karo_text::names::lane_dir;
use serde_json::{json, Map, Value};

use super::record::{self, append, at, look_at, said, text};
use super::sheet::Sheet;
use super::Place;
use crate::measure::how_sure::known::{Figure, Period};
use crate::measure::how_sure::sums::Word;
use crate::measure::how_sure::{compared, held, stamp, too_short, week_before, Compared, Loss};

// The seconds past its look after which a trial that still cannot be read is closed, not judged. GUESS.
// PROCESS: GUESS
const GIVEN_UP_S: f64 = 86_400.0;

// The name of a figure in a trial's line, as `FIGURE=` takes it.
const fn name(figure: Figure) -> &'static str {
    match figure {
        Figure::All => "all",
        Figure::Compiled => "compiled",
        Figure::Documentation => "documentation",
        Figure::Research => "research",
        Figure::Minutes => "minutes",
        Figure::Price => "price",
        Figure::Reds => "reds",
    }
}

type Figures = Vec<(Figure, Result<Compared, String>)>;

// What the figures say of a value: the word, and whether the session is told.
#[derive(Debug, PartialEq, Eq)]
pub struct Verdict {
    pub word: String,
    pub tell: bool,
}

// The word of a figure; one with nothing to compare cannot tell.
fn word(figures: &Figures, figure: Figure) -> Word {
    figures
        .iter()
        .find(|(f, _)| *f == figure)
        .and_then(|(_, c)| c.as_ref().ok())
        .map_or(Word::CannotTell, |c| c.word)
}

// The worst that any of the figures `of` lost.
fn lost(figures: &Figures, of: &[Figure]) -> Loss {
    let each: Vec<Loss> = figures
        .iter()
        .filter(|(f, _)| of.contains(f))
        .filter_map(|(_, c)| c.as_ref().ok().map(|c| c.loss))
        .collect();
    [Loss::Sure, Loss::Possible]
        .into_iter()
        .find(|s| each.contains(s))
        .unwrap_or(Loss::No)
}

// The verdict of a sheet that asks no tasks landed, as that of a model or an effort: the price a finished task judges, whatever kind is put
// first, and a longer compiled task or more reds is written after it and told as a trade is.
// The verdict of any other, with the kinds `first` put first: compiled work's own figures where it is among them, else the total, beside which a squeeze
// is always written and told where no kind was put first. What must not get worse, the price a task and the reds, is written whichever kind was
// put first; it is told where it is sure, and a possible one beside a gain alone, since one evening in five shows one by chance.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind, NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated
pub fn verdict(figures: &Figures, first: &[String]) -> Verdict {
    let by_price = !figures.iter().any(|(f, _)| *f == Figure::All);
    let squeeze = lost(figures, &[Figure::Compiled, Figure::Minutes]);
    let compiled = first.iter().any(|k| k == "compiled");
    let judged = if by_price {
        word(figures, Figure::Price)
    } else if compiled {
        let both = [Figure::Compiled, Figure::Minutes].map(|f| word(figures, f));
        [Word::Worse, Word::CannotTell, Word::Better]
            .into_iter()
            .find(|w| both.contains(w))
            .unwrap_or(Word::Same)
    } else {
        word(figures, Figure::All)
    };
    let mut said = judged.said().to_owned();
    // a total that fell too is a loss, not a squeeze
    let pressed = !by_price && squeeze != Loss::No && (compiled || judged != Word::Worse);
    if pressed {
        said += if squeeze == Loss::Sure {
            ", a squeeze of compiled work"
        } else {
            ", a possible squeeze of compiled work"
        };
    }
    let mut tell = judged == Word::Worse || pressed && (compiled || first.is_empty());
    let beside = if by_price {
        (Figure::Minutes, "longer minutes a compiled task")
    } else {
        (Figure::Price, "a higher price a task")
    };
    for (figure, what) in [beside, (Figure::Reds, "more put out for a red")] {
        match lost(figures, &[figure]) {
            Loss::Sure => {
                said += &format!(", {what}");
                tell = true;
            }
            Loss::Possible => {
                said += &format!(", possibly {what}");
                tell |= judged == Word::Better;
            }
            Loss::No => {}
        }
    }
    Verdict { word: said, tell }
}

fn shown(figures: &Figures) -> Value {
    let round = |v: f64| (v * 10.0).round() / 10.0;
    figures
        .iter()
        .map(|(f, c)| {
            let row = match c {
                Ok(c) => json!({"before": round(c.before), "after": round(c.after), "low": round(c.low), "high": round(c.high), "word": c.word.said()}),
                Err(why) => json!({"none": why}),
            };
            (name(*f).to_owned(), row)
        })
        .collect::<Map<_, _>>()
        .into()
}

// The page of a trial's commands over the hours before its set, or after it.
pub fn page(common: &Path, set: &Value, side: &str) -> PathBuf {
    let of = text(set, "trial").replace(':', "").replace('@', "-");
    lane_dir(common).join(format!("trials/{of}-{side}.md"))
}

fn hours(p: Period) -> String {
    format!("{}..{}", stamp(p.0), stamp(p.1))
}

// The hours a page's commands are run over.
pub enum Side {
    Before(Period),
    // With the hours before, for a command that takes both at once.
    After(Period, Period),
}

impl Side {
    const fn name(&self) -> &'static str {
        match self {
            Self::Before(_) => "before",
            Self::After(..) => "after",
        }
    }

    // `command` with its hours filled in; none where it takes both sides and the later is not over.
    fn line(&self, command: &str) -> Option<String> {
        let both = command.contains("<before>");
        let (over, command) = match self {
            Self::Before(_) if both => return None,
            Self::Before(p) => (p, command.to_owned()),
            Self::After(before, p) => {
                let filled = command
                    .replace("<before>", &hours(*before))
                    .replace("<after>", &hours(*p));
                (p, filled)
            }
        };
        let line = command.replace("<from>", &stamp(over.0));
        Some(line.replace("<to>", &stamp(over.1)))
    }
}

// The sheet's commands over a side's hours, each with its output, kept as its page; written once they have all ended. The commands that
// gave no figure.
pub fn kept(place: &Place, sheet: &Sheet, set: &Value, side: &Side) -> Result<Vec<String>, String> {
    let (mut all, mut lacks) = (format!("# {}, {}\n", said(set), side.name()), Vec::new());
    for line in sheet.commands.iter().filter_map(|c| side.line(c)) {
        let (out, ended_well) = place.output(&line);
        let _ = write!(all, "\n## `{line}`\n\n{out}");
        if !ended_well {
            lacks.push(line);
        }
    }
    let page = page(&place.common, set, side.name());
    std::fs::create_dir_all(page.parent().unwrap_or(&page))
        .and_then(|()| std::fs::write(&page, all))
        .map_err(|e| format!("{}: {e}", page.display()))?;
    Ok(lacks)
}

// The counts in force that the sampler moved by itself within `over`, by the lane's log: no set of anyone's, and so no trial.
fn steps(common: &Path, over: Period) -> Vec<Value> {
    let Ok(file) = std::fs::File::open(lane_dir(common).join("lane.jsonl")) else {
        return Vec::new();
    };
    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        // the log is large, so a line is parsed only where it can be one
        .filter(|l| l.contains("-auto\""))
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .filter(|l| l["event"] == "knob" && (over.0..over.1).contains(&at(l)))
        .map(|l| json!({"setting": l["knob"], "from": l["from"], "to": l["to"], "utc": l["utc"]}))
        .collect()
}

// Every other setting set within the trial's span, with what it does to the trial, who says so and why; and what spoils it.
fn changes(rows: &[Value], set: &Value, sheet: &Sheet) -> (Vec<Value>, Vec<String>) {
    let mut spoiled = Vec::new();
    let all = record::changes(rows, set)
        .map(|c| {
            let s = record::stand(rows, set, c, sheet);
            let by = if s.answered { "answered" } else { "the sheet: nobody answered" };
            if s.spoils {
                spoiled.push(format!("{}: {}", said(c), s.why));
            }
            json!({"setting": c["setting"], "from": c["from"], "to": c["to"], "utc": c["utc"], "is": if s.spoils { "spoils" } else { "goes-on" }, "why": s.why, "by": by})
        })
        .collect();
    (all, spoiled)
}

// What the session is told.
fn told(set: &Value, first: &[String], word: &str, figures: &Figures) -> String {
    let put = if first.is_empty() {
        "no kind put first".to_owned()
    } else {
        format!("{} put first", first.join(" and "))
    };
    let mut parts = Vec::new();
    for (f, c) in figures {
        if let Ok(c) = c {
            parts.push(format!("{} {:.1} to {:.1}", name(*f), c.before, c.after));
        }
    }
    format!(
        "the trial of {}, set {}: {word} ({put}; tasks an hour, a compiled task's minutes, a task's price in thousands of tokens and the reds of a hundred handed in, {}). Nothing is set back by itself: keep the value, or set it with its reason. All of it: make trials SET={}",
        said(set),
        text(set, "utc"),
        parts.join(", "),
        text(set, "setting")
    )
}

// One trial judged: its line.
fn judged(place: &Place, rows: &[Value], set: &Value, now: f64) -> Result<Value, String> {
    let (_, sheet) = Sheet::of(&place.tree, text(set, "setting"))?;
    let (before, after) = (record::before(rows, set, &sheet), record::after(set));
    let first = record::first(rows, set);
    let all = held(&place.tree, &[before, after, week_before(before.0)])?;
    let figures: Figures = sheet
        .judged
        .iter()
        .map(|(f, matters)| (*f, compared(&all, *f, matters, (before, after))))
        .collect();
    let (changes, spoiled) = changes(rows, set, &sheet);
    let verdict = verdict(&figures, &first);
    let unread = (!spoiled.is_empty())
        .then(|| format!("spoiled by {}", spoiled.join("; ")))
        .or_else(|| too_short(before, after));
    let (word, why, tell) = if let Some(why) = unread {
        ("NOT JUDGED".to_owned(), why, None)
    } else {
        let tell = verdict
            .tell
            .then(|| told(set, &first, &verdict.word, &figures));
        (verdict.word, String::new(), tell)
    };
    let mut lacks = Vec::new();
    if !page(&place.common, set, "before").is_file() {
        lacks = kept(place, &sheet, set, &Side::Before(before))?;
    }
    lacks.extend(kept(place, &sheet, set, &Side::After(before, after))?);
    // said and not judged by: the load a setting brings is part of what its trial is to show
    let load = machine_load::beside(&place.common, before, after);
    let tell = tell.map(|t| format!("{t} {load}"));
    Ok(json!({
        "trial": set["trial"], "setting": set["setting"], "from": set["from"], "to": set["to"], "set": set["utc"], "looked": stamp(now),
        "why_set": set["why"], "first": first, "others": set["others"], "before": hours(before), "after": hours(after),
        "figures": shown(&figures), "changes": changes, "steps": steps(&place.common, (before.0, after.1)), "lacks": lacks, "load": load, "rests_on": super::settled::rests_on(place, set, after), "word": word, "why": why, "tell": tell,
    }))
}

// The line of a trial put in the repository's log, once.
fn in_the_repository(place: &Place, line: &Value) -> Result<(), String> {
    let file = record::kept(&place.tree);
    if record::lines(&file)
        .iter()
        .any(|l| l["trial"] == line["trial"])
    {
        return Ok(());
    }
    append(&file, line)
}

// Every trial due at `now` looked at, each by itself; what was found, and what could not be read. The log's line is written last, so a
// look cut short is taken again.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
pub fn look(place: &Place, now: f64) -> (String, String) {
    let log = record::log(&place.common);
    let rows = record::lines(&log);
    let (mut out, mut failed) = (String::new(), String::new());
    for set in record::open(&rows).filter(|s| look_at(s) <= now) {
        let line = judged(place, &rows, set, now).or_else(|why| {
            // one that no later look can read either is not asked for ever
            if now - look_at(set) < GIVEN_UP_S {
                return Err(why);
            }
            Ok(json!({"trial": set["trial"], "setting": set["setting"], "from": set["from"], "to": set["to"], "set": set["utc"], "looked": stamp(now), "first": set["first"], "word": "NOT JUDGED", "why": why}))
        });
        let done = line.and_then(|line| {
            in_the_repository(place, &line)?;
            let mut last = line.clone();
            last["event"] = json!("look");
            last["utc"] = json!(stamp(now));
            append(&log, &last)?;
            Ok(line)
        });
        match done {
            Ok(line) => {
                let _ = writeln!(out, "{}: {}", said(set), text(&line, "word"));
            }
            Err(why) => {
                let _ = writeln!(
                    failed,
                    "trials: {} set {} has no look: {why}",
                    said(set),
                    stamp(at(set))
                );
            }
        }
    }
    (out, failed)
}
