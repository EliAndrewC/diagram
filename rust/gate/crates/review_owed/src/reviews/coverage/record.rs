// A coverage-check reply recorded: each ruling one line of `docs/process/coverage-rulings.jsonl`, its `id` the next `CR-<n>`. A reply
// that breaks its form ([`parse`], [`wrong`]) is refused whole and nothing is written, so that no reply is ever half recorded. Among
// what is refused: an item of its bundle left out, ruled twice or not in it; a ruling outside the three, or one with no `WHY`; a
// `PARTIAL` that says neither `DISTINCT` nor `ONE`; and a concern that is not quoted from the item's words.
//
// The reply names its bundle (`BUNDLE: <path>`, copied from the bundle), whose `.json` beside it holds the items asked, their
// idents, their words and the ledger's commit: so a reply is checked against what its agent was given, not the ledger as it stands
// when it is recorded.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::quoted::flat;
use serde_json::{json, Value};

use super::RULINGS;

// The three rulings.
const RULINGS_ALLOWED: [&str; 3] = ["CAPTURED", "PARTIAL", "MISSED"];

// One item's ruling as the reply gives it.
#[derive(Debug, Default)]
struct Ruling {
    item: String,
    verdict: String,
    why: Vec<String>,
    split: Option<String>,
    concerns: Vec<String>,
}

// A line's key and value, its Markdown markup (`#`, `*`, `-`, `>`, backticks) off both ends.
fn keyed(line: &str) -> Option<(&str, &str)> {
    let markup = |c: char| c.is_whitespace() || "#*->`".contains(c);
    let bare = line.trim_matches(markup);
    if let Some(id) = bare.strip_prefix("ITEM ") {
        return Some(("ITEM", id.trim_matches(markup)));
    }
    let (key, value) = bare.split_once(':')?;
    ["BUNDLE", "RULING", "WHY", "SPLIT", "CONCERN"]
        .contains(&key)
        .then(|| (key, value.trim_matches(markup)))
}

// The reply's bundle path and its rulings in order, or the first line out of form.
fn parse(reply: &str) -> Result<(String, Vec<Ruling>), String> {
    let mut bundle = None;
    let mut out: Vec<Ruling> = Vec::new();
    let mut in_why = false;
    for line in reply.lines() {
        match keyed(line) {
            Some(("BUNDLE", path)) => {
                bundle.get_or_insert_with(|| path.to_owned());
                in_why = false;
            }
            Some(("ITEM", id)) => {
                out.push(Ruling {
                    item: id.to_owned(),
                    ..Ruling::default()
                });
                in_why = false;
            }
            Some((key, value)) => {
                let Some(cur) = out.last_mut() else {
                    return Err(format!("`{}` stands before any ITEM line", line.trim()));
                };
                in_why = key == "WHY";
                match key {
                    "RULING" => value.clone_into(&mut cur.verdict),
                    "WHY" => cur.why.push(value.to_owned()),
                    "SPLIT" => cur.split = Some(value.to_owned()),
                    _ => cur.concerns.push(value.trim_matches('"').to_owned()),
                }
            }
            None if in_why && !line.trim().is_empty() => {
                if let Some(cur) = out.last_mut() {
                    cur.why.push(line.trim().to_owned());
                }
            }
            None => in_why = in_why && !line.trim().is_empty(),
        }
    }
    let bundle = bundle
        .ok_or("the reply has no `BUNDLE: <path>` line - the agent copies it from its bundle")?;
    Ok((bundle, out))
}

// What is wrong with one ruling against its item's words, or nothing.
fn wrong(r: &Ruling, words: &str) -> Option<String> {
    let id = &r.item;
    if !RULINGS_ALLOWED.contains(&r.verdict.as_str()) {
        return Some(format!(
            "{id}: `{}` is no ruling - CAPTURED, PARTIAL or MISSED",
            r.verdict
        ));
    }
    if r.why.iter().all(|w| w.trim().is_empty()) {
        return Some(format!(
            "{id}: no WHY - the ruling quotes the item's words and the decision's"
        ));
    }
    if r.verdict != "PARTIAL" {
        return (r.split.is_some() || !r.concerns.is_empty()).then(|| {
            format!(
                "{id}: SPLIT and CONCERN belong to a PARTIAL alone, not to {}",
                r.verdict
            )
        });
    }
    match r.split.as_deref() {
        Some("ONE") if !r.concerns.is_empty() => Some(format!("{id}: a PARTIAL of ONE concern quotes no CONCERN - DISTINCT, if the passage holds several")),
        Some("ONE") => None,
        Some("DISTINCT") if r.concerns.len() < 2 => Some(format!("{id}: a DISTINCT PARTIAL quotes two concerns or more, one CONCERN line each")),
        Some("DISTINCT") => {
            // compared as `check process-coverage` compares a split child's anchor: blockquote marks dropped
            let whole = flat(words);
            r.concerns
                .iter()
                .find(|c| !whole.contains(&flat(c)))
                .map(|c| format!("{id}: the concern \"{c}\" is not quoted from the item's words - quote them whole, no ellipsis (a split child's anchor, plan D3)"))
        }
        _ => Some(format!("{id}: a PARTIAL says SPLIT: DISTINCT (the passage holds distinct concerns, each quoted) or SPLIT: ONE (one concern partly spoken to)")),
    }
}

// The highest `CR-<n>` the rulings file holds, 0 for none.
fn highest(text: &str) -> usize {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("id")?.as_str()?.strip_prefix("CR-")?.parse().ok())
        .max()
        .unwrap_or(0)
}

// The reply's rulings appended to the rulings file, or why the reply is refused whole.
pub(super) fn record(root: &Path, reply: &str, today: &str) -> Result<String, String> {
    let (bundle, rulings) = parse(reply)?;
    let data_path = Path::new(&bundle).with_extension("json");
    let data: Value = std::fs::read_to_string(&data_path)
        .map_err(|e| {
            format!(
                "{} cannot be read ({e}) - the reply's BUNDLE line names the bundle it answers",
                data_path.display()
            )
        })
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))?;
    let Some(items) = data.get("items").and_then(Value::as_array) else {
        return Err(format!("{} is no bundle's record", data_path.display()));
    };
    let item = |id: &str| items.iter().find(|i| i["id"] == id);
    let mut problems = Vec::new();
    for (n, r) in rulings.iter().enumerate() {
        match item(&r.item) {
            None => problems.push(format!("{} is not an item of {bundle}", r.item)),
            Some(_) if rulings[..n].iter().any(|e| e.item == r.item) => {
                problems.push(format!("{} is ruled twice", r.item));
            }
            Some(i) => problems.extend(wrong(r, i["words"].as_str().unwrap_or_default())),
        }
    }
    for i in items {
        let id = i["id"].as_str().unwrap_or_default();
        if !rulings.iter().any(|r| r.item == id) {
            problems.push(format!("no ruling for {id}, an item of {bundle}"));
        }
    }
    if !problems.is_empty() {
        return Err(format!("the reply is refused whole, nothing recorded:\n  {}\nAsk the agent again for the item(s) named, or mend the reply's form, and run it again.", problems.join("\n  ")));
    }
    let path = root.join(RULINGS);
    let before = std::fs::read_to_string(&path).unwrap_or_default();
    let first = highest(&before) + 1;
    let mut lines = String::new();
    for (n, r) in rulings.iter().enumerate() {
        let concerns = if r.split.as_deref() == Some("DISTINCT") {
            r.concerns.clone()
        } else {
            Vec::new()
        };
        let line = json!({
            "id": format!("CR-{:03}", first + n),
            "item": r.item,
            "idents": item(&r.item).map_or(Value::Null, |i| i["idents"].clone()),
            "ruling": r.verdict,
            "why": r.why.join(" "),
            "concerns": concerns,
            "date": today,
            "ledger_commit": data["ledger_commit"],
        });
        lines.push_str(&l7r_base::pyjson::dumps(&line, None, false));
        lines.push('\n');
    }
    let sep = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    std::fs::write(&path, format!("{before}{sep}{lines}"))
        .map_err(|e| format!("{RULINGS} cannot be written: {e}"))?;
    let count = |w: &str| rulings.iter().filter(|r| r.verdict == w).count();
    let distinct = rulings
        .iter()
        .filter(|r| r.split.as_deref() == Some("DISTINCT"))
        .count();
    let last = first + rulings.len() - 1;
    let mut said = format!(
        "coverage-checked: {} ruling(s) recorded (CR-{first:03} to CR-{last:03}) in {RULINGS}: ",
        rulings.len()
    );
    let _ = writeln!(
        said,
        "{} CAPTURED, {} PARTIAL ({distinct} on distinct concerns - a split the session may record in the ledger, plan D3), {} MISSED",
        count("CAPTURED"),
        count("PARTIAL"),
        count("MISSED")
    );
    Ok(said)
}
