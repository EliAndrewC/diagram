// `make agent-model`: the agents' models and efforts listed, those no one has measured first; and one agent or several set, the row of
// each in [`rows::FILE`] and the `model:` and `effort:` of its file written together, which is all that a change of either is.
//
// - Several agents, their names apart by spaces, take one model, effort and reason, all or none: each refusal is said, nothing written.
// - A set is refused with no reason, with the old row's reason for a new tier, and where it changes nothing. The builder's is refused
//   whole: the lane's runner starts it on what two settings say, and a pinned file would stand over them.
// - A new tier has not been measured, whatever was known of the old: its `tried` is `no` unless `TRIED=` and `WHERE=` say otherwise. A set of
//   the same tier with those two is how a trial or a reading is recorded, or, with `TRIED=no`, the task that will read it.
// - In the coordinator's tree the recipe then commits both files whole, so a set there is refused while either holds an edit of someone's.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.set_by_command
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::repo::git_show;
use karo_gate_core::Reply;
use karo_lane_facts::knobs::{clone_of, common_of, value};

use super::rows::{self, Row, Rows, FILE, LIVE, NO, SESSION, TRIAL};
use super::BUILDER;

// The settings that say what a builder is started on.
const BUILDER_KNOBS: [&str; 2] = ["builder-model", "builder-effort"];

// What a model or an effort is judged by, an agent's or a builder's.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.judged_by_sheet
const SHEET: &str = ".settings/sheets/model-and-effort.md";

// What a set asks: an empty word is one not given.
struct Ask<'a> {
    agent: &'a str,
    model: &'a str,
    effort: &'a str,
    why: &'a str,
    tried: &'a str,
    place: &'a str,
}

// `karo-gate check agent-models [show <agent> | set <agent> <model> <effort> <why> <tried> <where>]`, on the day `today`.
pub(in crate::checks) fn cli(words: &[String], root: &Path, today: &str) -> Reply {
    let words: Vec<&str> = words.iter().map(|w| w.trim()).collect();
    let said = match words.as_slice() {
        [] | ["show", ""] => rows::read(root).map(|all| listed(&all, root)),
        ["show", agents] => rows::read(root).and_then(|all| {
            let one = |agent: &str| {
                let row = all.get(agent);
                let row = row.ok_or_else(|| format!("{agent}: no row in {FILE}"))?;
                Ok(format!("{}\n", line(agent, row)))
            };
            agents.split_whitespace().map(one).collect()
        }),
        ["set", agents, model, effort, why, tried, place] => {
            let ask = |agent| Ask {
                agent,
                model,
                effort,
                why,
                tried,
                place,
            };
            let asks: Vec<Ask<'_>> = agents.split_whitespace().map(ask).collect();
            set(root, today, &asks)
        }
        _ => Err("show <agent>, or set <agent> <model> <effort> <why> <tried> <where>".to_owned()),
    };
    match said {
        Ok(stdout) => Reply {
            stdout,
            stderr: String::new(),
            code: 0,
        },
        Err(why) => Reply {
            stdout: String::new(),
            stderr: format!("agent-model: REFUSED - {why}\n"),
            code: 2,
        },
    }
}

fn line(agent: &str, row: &Row) -> String {
    let tier = format!("{} {}", row.model, row.effort);
    let read = match (row.tried.as_str(), row.place.as_str()) {
        (NO, "") => String::new(),
        (NO, by) => format!(" [to be read by {by}]"),
        (tried, by) => format!(" [{tried} {}, {by}]", row.when),
    };
    format!("  {agent:<22} {tier:<15} {}{read}", row.why)
}

// Every row under what shows its tier, then what the builders' settings say.
fn listed(all: &Rows, root: &Path) -> String {
    let mut out = format!("the agents' models and efforts ({FILE}; make agent-model A=<agent> MODEL= EFFORT= WHY=\"<why>\"):\n");
    let heads = [
        (NO, "not yet measured"),
        (LIVE, "its real runs read"),
        (TRIAL, "tried on recorded cases"),
    ];
    for (tried, head) in heads {
        let these: Vec<String> = all
            .iter()
            .filter(|(_, row)| row.tried == tried)
            .map(|(agent, row)| line(agent, row))
            .collect();
        let _ = writeln!(out, "{head}, {}:\n{}", these.len(), these.join("\n"));
    }
    out += "the builders the lane's runner starts (make tiers SET=<setting>=<value> REASON=\"<why>\"):\n";
    let home = common_of(root).map_or_else(|| root.to_path_buf(), |c| clone_of(&c));
    for name in BUILDER_KNOBS {
        let state = value(&home, name).unwrap_or_else(|why| format!("UNREADABLE - {why}"));
        let _ = writeln!(out, "  {name:<22} {state}");
    }
    let _ = writeln!(
        out,
        "what each is judged by, before a move and after: {SHEET}"
    );
    out
}

// The row the ask makes of `old`.
fn asked(old: Option<&Row>, ask: &Ask<'_>, today: &str) -> Result<Row, String> {
    let blank = Row::default();
    let was = old.unwrap_or(&blank);
    let or = |given: &str, kept: &str| if given.is_empty() { kept } else { given }.to_owned();
    let mut row = Row {
        model: or(ask.model, &was.model),
        effort: or(ask.effort, &was.effort),
        why: ask.why.to_owned(),
        ..Row::default()
    };
    if ask.why.is_empty() {
        return Err("WHY=\"<why>\" is required".to_owned());
    }
    if row.same_tier(was) && ask.tried.is_empty() {
        return Err(format!(
            "{} is on {} {} already; to record a trial or a reading of it, give TRIED={TRIAL}|{LIVE} WHERE=<its record>; to name the task that will read it, TRIED={NO} WHERE=<the task>",
            ask.agent, was.model, was.effort
        ));
    }
    if !row.same_tier(was) && was.why == row.why {
        return Err(format!(
            "WHY= is the old row's reason of {}, for another model or effort: say why it moves",
            ask.agent
        ));
    }
    row.tried = or(ask.tried, NO);
    ask.place.clone_into(&mut row.place);
    if row.tried != NO {
        today.clone_into(&mut row.when);
    }
    row.wrong().map_or(Ok(row), Err)
}

// An agent file's text with `row`'s two keys in its frontmatter, in the places they had or at its end, or without them where the row says
// the session's; none where it has no frontmatter.
fn pinned(text: &str, row: &Row) -> Option<String> {
    let (head, body) = text.strip_prefix("---\n")?.split_once("\n---")?;
    let mut lines: Vec<String> = head.lines().map(str::to_owned).collect();
    for (key, to) in [("model", &row.model), ("effort", &row.effort)] {
        let at = lines
            .iter()
            .position(|l| l.split_once(':').is_some_and(|(k, _)| k.trim() == key));
        let new = (to != SESSION).then(|| format!("{key}: {to}"));
        match (at, new) {
            (Some(i), Some(new)) => lines[i] = new,
            (Some(i), None) => drop(lines.remove(i)),
            (None, Some(new)) => lines.push(new),
            (None, None) => {}
        }
    }
    Some(format!("---\n{}\n---{body}", lines.join("\n")))
}

// One agent's file, its new text and its new row, or why it is not set.
fn one(
    root: &Path,
    today: &str,
    all: &Rows,
    ask: &Ask<'_>,
) -> Result<(String, String, Row), String> {
    if ask.agent == BUILDER {
        return Err(format!("a builder starts on what two settings say: make tiers SET={}=<value> REASON=\"<why>\", or SET={}= (make tiers lists what each takes)", BUILDER_KNOBS[0], BUILDER_KNOBS[1]));
    }
    let file = format!(".claude/agents/{}.md", ask.agent);
    let text = std::fs::read_to_string(root.join(&file))
        .map_err(|_| format!("no agent {:?}: there is no {file}", ask.agent))?;
    let row = asked(all.get(ask.agent), ask, today)?;
    let new = pinned(&text, &row)
        .ok_or_else(|| format!("{file} has no frontmatter: open it with a `---` block"))?;
    Ok((file, new, row))
}

fn set(root: &Path, today: &str, asks: &[Ask<'_>]) -> Result<String, String> {
    if asks.is_empty() {
        return Err("A=\"<agent> ...\" is required".to_owned());
    }
    let mut all = rows::read(root)?;
    let (mut said, mut texts, mut wrong) = (Vec::new(), BTreeMap::new(), Vec::new());
    let old = all.clone();
    for ask in asks {
        match one(root, today, &old, ask) {
            Ok((file, new, row)) => {
                said.push(line(ask.agent, &row));
                texts.insert(file, new);
                all.insert(ask.agent.to_owned(), row);
            }
            // a reason that names no agent holds for each of them, and is said once
            Err(why) if wrong.contains(&why) => {}
            Err(why) => wrong.push(why),
        }
    }
    if !wrong.is_empty() {
        return Err(wrong.join("\n  "));
    }
    texts.insert(FILE.to_owned(), rows::written(&all));
    let edited =
        |f: &&String| git_show(root, "HEAD", f) != std::fs::read_to_string(root.join(f)).ok();
    let home = common_of(root).map(|c| clone_of(&c));
    if home.is_some_and(|h| h == root) {
        let held: Vec<&str> = texts.keys().filter(edited).map(String::as_str).collect();
        if !held.is_empty() {
            let held = held.join(" ");
            return Err(format!("{held} holds an uncommitted edit, which this set would commit with its own: commit it first (make file-staged MSG=\"<why>\" FILES=\"{held}\")"));
        }
    }
    for (file, text) in &texts {
        std::fs::write(root.join(file), text).map_err(|e| format!("{file}: {e}"))?;
    }
    let files: Vec<&str> = texts.keys().map(String::as_str).collect();
    Ok(format!("{}\nwritten: {}\na session reads its agents' files as it starts: one at work keeps the old model until it is restarted; an agent the lane's runner starts takes the new one at once\njudged by {SHEET}\n", said.join("\n"), files.join(" ")))
}

#[cfg(test)]
mod tests;
