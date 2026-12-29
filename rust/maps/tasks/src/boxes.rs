// THE RESEARCH BOXES of a `research: physical` task, as it is ticked. It is told `{"task", "text", "lines"}`, the task, its line and block,
// and the lines of it that hold boxes; it answers `{"open", "held", "lines", "answered"}`: why the task may not be ticked with its boxes as
// they are, and why not even where the tick ticks them (`BOXES=1`); each line ticked; and whether a box stands answered in place of a tick.
//
// Without the refusal only the gate's research-box test sees an open box, after the push, on the next landing.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.boxes_answered

use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_maps_shared::research_boxes::{self, NONE_OWED};
use karo_maps_shared::switches::{research, DEFERRED_ANSWER};
use karo_records::features::splitlines;
use karo_text::py_text::SPACE_CLASS;
use serde_json::{json, Value};

use crate::{input, raised, re, reply, toplevel_or_dot, word, Reply};

static PHYSICAL: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"^[{SPACE_CLASS}]+research:[{SPACE_CLASS}]*physical\b"
    ))
});

// Why `task` may not be ticked: a `research: physical` task with a research box unticked, unless this tick ticks them (`ticks`).
//
// A box answered `deferred: UNRESEARCHED` on its line is no refusal while the research switch is `deferred` (`research_deferred`,
// `karo_maps_shared::switches`). While it is `open` the answer is refused, `BOXES=1` or not, since that does not tick an answered box and the
// standing rule (the scan `research-boxes`, `rust/maps/checks`) accepts it whatever the switch says.
//
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.box_none_owed
// A check's box answered `none owed: <why>` (`karo_maps_shared::research_boxes`) is no refusal, whatever the switch says.
fn refusal(told: &Told, ticks: bool, research_deferred: bool) -> String {
    let Told { task, text, lines } = told;
    let physical = |l: &&str| PHYSICAL.is_match(l).unwrap_or(false);
    if !splitlines(text).iter().any(physical) {
        return String::new();
    }
    let deferred = |l: &String| l.contains("- [ ]") && l.contains(DEFERRED_ANSWER);
    if lines.iter().any(deferred) && !research_deferred {
        return format!("{task} answers a research box `{DEFERRED_ANSWER}`, but the research switch is open - run the research pass and tick the box (BOXES=1), or, if the GM defers research, make research-deferred REASON=\"<the GM's words>\" first (make switches shows it)");
    }
    if ticks || !lines.iter().any(|l| research_boxes::unanswered(l)) {
        return String::new();
    }
    let answer = if research_deferred {
        format!("; the research switch is deferred, so a box may instead be answered `{DEFERRED_ANSWER}` on its line, the decision drawn UNRESEARCHED onto make research-backlog")
    } else {
        String::new()
    };
    format!("{task} is a `research: physical` task with a research box unticked - verify each, then tick with BOXES=1 (make tick F=<n> T={task} BOXES=1 NOTE=..., or make land ... BOXES=1); a check of the record that had nothing to read is answered on its own box, `- [ ] <check> confirmed  {NONE_OWED} <why>`{answer}")
}

struct Told {
    task: String,
    text: String,
    lines: Vec<String>,
}

fn told(stdin: &mut dyn Read) -> Result<Told, String> {
    let v = input(stdin)?;
    let lines = v["lines"].as_array().ok_or("the input names no `lines`")?;
    let lines = lines.iter().filter_map(Value::as_str).map(str::to_owned);
    Ok(Told {
        task: word(&v, "task")?,
        text: word(&v, "text")?,
        lines: lines.collect(),
    })
}

pub(crate) fn boxes(cwd: &Path, stdin: &mut dyn Read) -> Reply {
    let told = told(stdin).and_then(|t| Ok((t, toplevel_or_dot(cwd)?)));
    let (told, root) = match told {
        Ok(told) => told,
        Err(why) => return raised(crate::NAME, String::new(), "", &why),
    };
    let deferred = research(&root).deferred();
    let lines = told.lines.iter();
    let said = json!({
        "open": refusal(&told, false, deferred),
        "held": refusal(&told, true, deferred),
        "lines": lines.clone().map(|l| research_boxes::ticked(l)).collect::<Vec<_>>(),
        "answered": lines.clone().any(|l| research_boxes::holds_answer(l)),
    });
    reply(format!("{said}\n"), String::new(), 0)
}

#[cfg(test)]
mod tests;
