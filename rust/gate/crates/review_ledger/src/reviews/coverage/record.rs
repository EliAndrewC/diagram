// A note-mark-check reply recorded: each ruling one line of `kind: ruling` in the store of the marks (`note_marks.rs`), naming the mark it
// judged by its time, so that a ruling says nothing of a mark set after it. A reply that breaks its form ([`parse`], [`wrong`]) is
// refused whole and nothing is written, so that no reply is ever half recorded. Among what is refused: an item of its bundle left out,
// ruled twice or not in it; a ruling outside the three, or one with no `WHY`; and a `PARTIAL` with no `LEFT`, or a `LEFT` on any other.
//
// The reply names its bundle (`BUNDLE: <path>`, copied from the bundle), whose `.json` beside it holds the items asked, their evidence and
// the tree's commit: so a reply is checked against what its agent was given, not the marks as they stand when it is recorded.

use std::path::Path;

use serde_json::{json, Value};

use super::super::note_marks;

// The three rulings.
const RULINGS_ALLOWED: [&str; 3] = ["CAPTURED", "PARTIAL", "MISSED"];

// One item's ruling as the reply gives it.
#[derive(Debug, Default)]
struct Ruling {
    item: String,
    verdict: String,
    why: Vec<String>,
    left: Vec<String>,
}

// A line's key and value, its Markdown markup (`#`, `*`, `-`, `>`, backticks) off both ends.
fn keyed(line: &str) -> Option<(&str, &str)> {
    let markup = |c: char| c.is_whitespace() || "#*->`".contains(c);
    let bare = line.trim_matches(markup);
    if let Some(id) = bare.strip_prefix("ITEM ") {
        return Some(("ITEM", id.trim_matches(markup)));
    }
    let (key, value) = bare.split_once(':')?;
    ["BUNDLE", "RULING", "WHY", "LEFT"]
        .contains(&key)
        .then(|| (key, value.trim_matches(markup)))
}

// The reply's bundle path and its rulings in order, or the first line out of form. A WHY or a LEFT runs on over the lines after it, to a
// blank one.
fn parse(reply: &str) -> Result<(String, Vec<Ruling>), String> {
    let mut bundle = None;
    let mut out: Vec<Ruling> = Vec::new();
    let mut open = "";
    for line in reply.lines() {
        match keyed(line) {
            Some(("BUNDLE", path)) => {
                bundle.get_or_insert_with(|| path.to_owned());
                open = "";
            }
            Some(("ITEM", id)) => {
                out.push(Ruling {
                    item: id.to_owned(),
                    ..Ruling::default()
                });
                open = "";
            }
            Some((key, value)) => {
                let Some(cur) = out.last_mut() else {
                    return Err(format!("`{}` stands before any ITEM line", line.trim()));
                };
                open = key;
                match key {
                    "RULING" => value.clone_into(&mut cur.verdict),
                    "WHY" => cur.why.push(value.to_owned()),
                    _ => cur.left.push(value.to_owned()),
                }
            }
            None if line.trim().is_empty() => open = "",
            None => match (open, out.last_mut()) {
                ("WHY", Some(cur)) => cur.why.push(line.trim().to_owned()),
                ("LEFT", Some(cur)) => cur.left.push(line.trim().to_owned()),
                _ => {}
            },
        }
    }
    let bundle = bundle
        .ok_or("the reply has no `BUNDLE: <path>` line - the agent copies it from its bundle")?;
    Ok((bundle, out))
}

// What is wrong with one ruling, or nothing.
fn wrong(r: &Ruling) -> Option<String> {
    let id = &r.item;
    let none = |words: &[String]| words.iter().all(|w| w.trim().is_empty());
    if !RULINGS_ALLOWED.contains(&r.verdict.as_str()) {
        return Some(format!(
            "{id}: `{}` is no ruling - CAPTURED, PARTIAL or MISSED",
            r.verdict
        ));
    }
    if none(&r.why) {
        return Some(format!(
            "{id}: no WHY - the ruling quotes the item's words and the evidence's"
        ));
    }
    match (r.verdict == "PARTIAL", none(&r.left)) {
        (true, true) => Some(format!(
            "{id}: a PARTIAL says LEFT: what the evidence does not speak to"
        )),
        (false, false) => Some(format!(
            "{id}: LEFT belongs to a PARTIAL alone, not to {}",
            r.verdict
        )),
        _ => None,
    }
}

// The reply's rulings added to the store under `common`, or why the reply is refused whole.
pub(super) fn record(common: &Path, reply: &str) -> Result<String, String> {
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
            Some(_) => problems.extend(wrong(r)),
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
    let count = |w: &str| rulings.iter().filter(|r| r.verdict == w).count();
    let said = format!(
        "coverage-checked: {} ruling(s) recorded in {}: {} CAPTURED, {} PARTIAL, {} MISSED\n",
        rulings.len(),
        note_marks::path(common).display(),
        count("CAPTURED"),
        count("PARTIAL"),
        count("MISSED")
    );
    note_marks::add(common, |_| {
        let utc = crate::record::repo::utc_now();
        let line = |r: &Ruling| {
            let asked = item(&r.item).cloned().unwrap_or_default();
            let mut line = json!({
                "kind": "ruling",
                "note": r.item,
                "ruling": r.verdict,
                "why": r.why.join(" "),
                "by": super::AGENT,
                "utc": utc,
                "mark": asked["mark"],
                "evidence": asked["evidence"],
                "commit": data["commit"],
            });
            if !r.left.is_empty() {
                line["left"] = json!(r.left.join(" "));
            }
            line
        };
        Ok((rulings.iter().map(line).collect(), said))
    })
}
