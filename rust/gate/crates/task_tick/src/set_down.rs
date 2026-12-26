// `l7r-gate set-down <feature>` - `make set-down F=<feature> WHY="<reason>"`: the feature's work is set down.
//
// It writes one row to `<git common dir>/set-downs.jsonl`, which the guard's `set_down_hooks` reads: a turn may then end with the feature's
// tasks open, until the next `make task-start`. The reason (`SET_DOWN_WHY`) is held to the reason floor (`escape::enough`), as every escape's is. Two things hold it
// back, and `SET_DOWN_OK="<reason>"` escapes both (for the usage cap's wind-down, say), logged by the make target.
//
// - Work that resisted is set down on the arbiter's ruling. While an open task of the feature owes a part B (`approach-owed.json`) and the
//   round arbiter has ruled on nothing since, the set-down is refused and names `make arbiter-ask`, because the arbiter's rules ask first
//   whether more room, within the research, settles it.
// - A goal is worked to the usage cap, so that a session does not stop partway with nobody there to answer it. While the 7-day figure is
//   under the cap (the weekly soft cap, or a goal's own where one is armed), the set-down is refused unless the round arbiter has ruled on
//   a set-down ask since the feature's last task-start.

use std::path::{Path, PathBuf};

use l7r_records::features::{rulings, splitlines};
use l7r_text::layout;
use l7r_text::py_text::{fmt_g, strip};
use l7r_text::pyjson::{dumps, py_str};
use serde_json::{json, Map, Value};

use crate::{git, now_secs, raised, read_strict, reply, utc_text, Reply};
use l7r_records::features::lookup;

// What the environment says: `SET_DOWN_WHY`, `SET_DOWN_OK`, the session, the cap's directory and the home.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// The sortable form of a `%Y-%m-%dT%H:%M:%SZ` stamp: its first 19 characters.
fn utc_key(v: Option<&Value>) -> String {
    let text = v.map_or_else(|| "None".to_owned(), py_str);
    text.chars().take(19).collect()
}

// The repository's common git directory, read from the files by the layout's resolver, since a linked tree's `.git` is a file naming its
// git directory; none where no `.git` stands above `root`. The owed part B and the task starts read here are written there from any tree.
fn git_dir(root: &Path) -> Option<PathBuf> {
    layout::common_dir(root)
}

// A file's lines, "" where it is not a file.
fn lines_of(path: &Path) -> Result<Vec<String>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    Ok(splitlines(&read_strict(path)?)
        .into_iter()
        .map(str::to_owned)
        .collect())
}

// One line as a row: none for a line that is not JSON, which is skipped, and an error for JSON that is no object.
fn row_of(raw: &str) -> Result<Option<Map<String, Value>>, String> {
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(m)) => Ok(Some(m)),
        Ok(other) => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            kind(&other)
        )),
        Err(_) => Ok(None),
    }
}

// Every row of a JSON-lines file, each read by [`row_of`] before any is used.
fn rows(path: &Path) -> Result<Vec<Map<String, Value>>, String> {
    let mut out = Vec::new();
    for raw in lines_of(path)? {
        out.extend(row_of(&raw)?);
    }
    Ok(out)
}

fn kind(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

// Python's truth of a JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

// The directory of the feature named `name`, open or closed. Where it stands nowhere, the path it would have, which reads as holding
// nothing.
fn dir_of(root: &Path, name: &str) -> PathBuf {
    l7r_gate_core::spec_dir::dir(root, name)
}

// Whether the feature's open boxes, the GM's review left out, are all tasks of a parked stage no row has resumed
// ([`l7r_tree_walk::parked::held_task`]). That is a stop the GM asked for (`F449/request.md`, "2026-11-21, stop before the parked
// hamlet stages (T244)"), so no arbiter ruling or usage cap holds it back. A feature with no open box, or one that cannot be read, is
// not that stop.
fn parked_stop(root: &Path, feature: &str) -> bool {
    // the whole open tasks, lines and files
    let d = dir_of(root, feature);
    let Some(text) = d
        .join("tasks.md")
        .is_file()
        .then(|| l7r_records::features::tasks::open_text(&d).ok())
        .flatten()
    else {
        return false;
    };
    let common = git_dir(root).unwrap_or_default();
    let open: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .filter(|t| !t.starts_with("GM review"))
        .map(|t| t.split_once(' ').map_or("", |(_, title)| title))
        .collect();
    !open.is_empty()
        && open
            .iter()
            .all(|t| l7r_tree_walk::parked::held_task(root, &common, t).is_some())
}

// Why the feature may not be set down yet - an open task owes a part B the round arbiter has not ruled on since - or none.
// PROCESS: TASK_APPROACH_ANSWERED.set_down_waits_ruling
fn unruled(root: &Path, feature: &str) -> Result<Option<String>, String> {
    // `except (OSError, ValueError)`: unreadable, not UTF-8 or not JSON reads as nothing owed; no git directory, nothing owed
    let owed = git_dir(root)
        .and_then(|gd| std::fs::read(gd.join("approach-owed.json")).ok())
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let Some(owed) = owed else {
        return Ok(None);
    };
    let items: Vec<Value> = match owed {
        Value::Array(a) => a,
        // a dict iterates its keys and a string its characters, none of them a row
        Value::Object(_) | Value::String(_) => Vec::new(),
        other => {
            return Err(format!(
                "TypeError: '{}' object is not iterable",
                kind(&other)
            ))
        }
    };
    let d = dir_of(root, feature);
    // the whole open tasks, lines and files
    let tasks = if l7r_records::features::spec_dir::has_tasks(&d) {
        crate::open_tasks::whole(&d)?
    } else {
        String::new()
    };
    let open: Vec<&Map<String, Value>> = items
        .iter()
        .filter_map(Value::as_object)
        .filter(|r| r.get("feature").is_some_and(|f| f == feature))
        .filter(|r| {
            r.get("part")
                .filter(|p| truthy(p))
                .map_or_else(|| "B".to_owned(), py_str)
                == "B"
        })
        .filter(|r| {
            let task = r.get("task").map_or_else(|| "None".to_owned(), py_str);
            let head = format!("- [ ] {task} ");
            // a tooling task owes no part B, one charged before that was so included
            // PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain
            tasks
                .lines()
                .any(|l| l.starts_with(&head) && !l7r_gate_plan::plan::tooling_line(l))
        })
        .collect();
    // `max` keeps the first of equal keys
    let Some(last) = open.iter().copied().reduce(|best, r| {
        if utc_key(r.get("utc")) > utc_key(best.get("utc")) {
            r
        } else {
            best
        }
    }) else {
        return Ok(None);
    };
    let since = utc_key(last.get("utc"));
    for raw in splitlines(&rulings::text(&d)) {
        let Some(row) = row_of(raw)? else {
            continue;
        };
        if utc_key(row.get("utc")) >= since {
            return Ok(None);
        }
    }
    let said = |k: &str| last.get(k).map_or_else(|| "None".to_owned(), py_str);
    Ok(Some(format!(
        "set-down: refused - {} at {} owes {} a part B, and the round arbiter has ruled on nothing since. Work that resisted is set down on its ruling, which asks first whether more room within the research settles it: make arbiter-ask SUBJECT=set-down-{} WHY=\"<what resisted, the routes measured, the room knob and its ceiling>\" FILES=\"<the cohort record>\", then make set-down again (escape: SET_DOWN_OK=\"<reason>\", e.g. the usage cap's wind-down)",
        said("trigger"),
        said("utc"),
        said("task"),
        said("task")
    )))
}

// The feature's last task-start stamp in this clone, "" where none.
fn since_start(root: &Path, feature: &str) -> Result<String, String> {
    let mut last = String::new();
    // no git directory: no file (`lines_of` reads a path that is no file as none), never a relative `task-starts.jsonl`
    let starts = git_dir(root)
        .map(|gd| gd.join("task-starts.jsonl"))
        .unwrap_or_default();
    // a start and its `make task-unstart` read as no start
    let live = l7r_records::features::marks::live_starts(&lines_of(&starts)?.join("\n"));
    for raw in live.lines() {
        let Some(row) = row_of(raw)? else {
            continue;
        };
        if row.get("feature").is_some_and(|f| f == feature) {
            last = last.max(utc_key(row.get("utc")));
        }
    }
    Ok(last)
}

// A JSON number (a bool among them, as `isinstance(x, (int, float))` takes one) as a float.
fn number(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        Value::Number(n) => n.as_f64(),
        _ => None,
    }
}

// The JSON object a file holds, `{}` where it cannot be read, is not JSON or is no object.
fn load(path: &Path) -> Map<String, Value> {
    match std::fs::read(path)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
    {
        Some(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

// The field `key` of a value read from a cap's file: an object's field, none for a value absent or empty, an error for any other.
fn get<'v>(v: Option<&'v Value>, key: &str) -> Result<Option<&'v Value>, String> {
    match v {
        Some(Value::Object(m)) => Ok(m.get(key)),
        Some(other) if truthy(other) => Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            kind(other)
        )),
        _ => Ok(None),
    }
}

// Why the feature may not be set down while the 7-day figure is under the cap (a goal's armed cap where one is armed, else the account's
// weekly soft cap, `usage_cap.py cap`, 90% by default and never reached where it is off), or none. Both are read fresh at each call,
// because the cap may be changed while a session works: the cap from `caps.json` as it stands now, and the figure only while its week
// lasts, since past `seven_day_resets_at` it is last week's and decides nothing.
// PROCESS: FEATURE_RUN_UNATTENDED.set_down_held
fn under_cap(root: &Path, feature: &str, env: Env) -> Result<Option<String>, String> {
    let sid = env("CLAUDE_CODE_SESSION_ID").unwrap_or_default();
    let cap_dir = env("USAGE_CAP_DIR").filter(|d| !d.is_empty()).map_or_else(
        || PathBuf::from(env("HOME").unwrap_or_default()).join(".claude/usage-cap"),
        PathBuf::from,
    );
    let safe: String = sid
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let latest = if sid.is_empty() {
        Map::new()
    } else {
        load(&cap_dir.join(format!("latest-{safe}.json")))
    };
    let Some(pct) = number(latest.get("seven_day")) else {
        return Ok(None);
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "the clock as Python's time.time() float"
    )]
    let now = now_secs() as f64;
    if number(latest.get("seven_day_resets_at")).is_some_and(|r| now > r) {
        return Ok(None);
    }
    // a reading comes from a session's own file, so there is a session here
    let budget = load(&cap_dir.join(format!("budget-{safe}.json")));
    let uuid = get(latest.get("account"), "uuid")?
        .filter(|u| truthy(u))
        .map_or_else(String::new, py_str);
    let caps = load(&cap_dir.join("caps.json"));
    let own = caps.get(&uuid);
    // `cap off` is read before the number, as the hook reads it: no figure reaches it
    let soft = if get(own, "off")?.is_some_and(truthy) {
        Some(f64::INFINITY)
    } else {
        number(get(own, "cap")?)
    };
    let cap = number(budget.get("cap")).or(soft).unwrap_or(90.0);
    if pct >= cap {
        return Ok(None);
    }
    let since = since_start(root, feature)?;
    // read line by line, so that a row that is no object raises only where no ruling stands before it
    for raw in splitlines(&rulings::text(&dir_of(root, feature))) {
        let Some(row) = row_of(raw)? else {
            continue;
        };
        let trigger = row.get("trigger").map_or_else(String::new, py_str);
        if trigger.starts_with("ask:set-down") && utc_key(row.get("utc")) >= since {
            return Ok(None);
        }
    }
    Ok(Some(format!(
        "set-down: refused - the weekly cap is {} and the 7-day figure is {}%: a goal is worked to the cap, and the GM may be asleep. Take the next open task; a stop for any other reason goes to the round arbiter: make arbiter-ask SUBJECT=set-down-{} WHY=\"<what blocks every open task, the routes measured>\", then make set-down again (escape: SET_DOWN_OK=\"<reason>\")",
        l7r_base::soft_cap::cap_said(cap),
        fmt_g(pct),
        feature.split('-').next().unwrap_or("")
    )))
}

// `l7r-gate set-down <feature>` from `cwd`, the process's environment read.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

// `l7r-gate set-down <feature>` from `cwd`, `env` what the environment says.
fn cli_with(args: &[String], cwd: &Path, env: Env) -> Reply {
    let why = env("SET_DOWN_WHY").unwrap_or_default();
    let why = strip(&why);
    if args.len() != 1 || !l7r_base::escape::enough(why) {
        return reply(
            String::new(),
            "usage: make set-down F=<feature> WHY=\"<why it stops here, two words and eight characters or more>\"\n"
                .to_owned(),
            2,
        );
    }
    let (code, out) = git(cwd, &["rev-parse", "--show-toplevel"]);
    if code != Some(0) {
        return raised(
            "set-down",
            String::new(),
            "",
            "subprocess.CalledProcessError: git rev-parse --show-toplevel failed",
        );
    }
    let root = PathBuf::from(strip(&String::from_utf8_lossy(&out)));
    let feature = &args[0];
    let hit = match lookup::feature(lookup::At::Tree(&root), feature) {
        Ok(f) => f.name,
        Err(why) => return reply(String::new(), format!("set-down: {why}\n"), 2),
    };
    let hit = &hit;
    let parked = parked_stop(&root, hit);
    if !parked && strip(&env("SET_DOWN_OK").unwrap_or_default()).is_empty() {
        let why_not = match unruled(&root, hit) {
            Ok(None) => under_cap(&root, hit, env),
            other => other,
        };
        match why_not {
            Ok(Some(refusal)) => return reply(String::new(), format!("{refusal}\n"), 2),
            Ok(None) => {}
            Err(why) => return raised("set-down", String::new(), "", &why),
        }
    }
    let common = git_dir(cwd).ok_or(std::io::Error::other(
        "subprocess.CalledProcessError: git rev-parse --git-common-dir failed",
    ));
    // PROCESS: SESSION_SET_DOWN_CHECKED.open_work_told
    let mut row = json!({"feature": hit, "why": why, "utc": utc_text(now_secs())});
    if parked {
        row["ruling"] = json!(
            "the GM, F449/request.md, \"2026-11-21, stop before the parked hamlet stages (T244)\""
        );
    }
    let written = common
        .and_then(|c| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(Path::new(&c).join("set-downs.jsonl"))
        })
        .and_then(|mut f| {
            std::io::Write::write_all(&mut f, format!("{}\n", dumps(&row, None, true)).as_bytes())
        });
    if let Err(e) = written {
        return raised("set-down", String::new(), "", &e.to_string());
    }
    let cleared = clear_mark(
        &git_dir(cwd).unwrap_or_default(),
        // the top level read above, never a second git that may fail into "."
        &root,
        hit,
    )
    .map_or_else(String::new, |t| {
        format!("; its started-task mark ({t}) cleared")
    });
    let stop = if parked {
        format!(
            "; every open task is a parked hamlet stage, the stop the GM asked for (feature 449 T244) - talk with him before any starts.\n{}",
            l7r_tree_walk::parked::RULING
        )
    } else {
        String::new()
    };
    reply(format!("set-down: {hit} set down ({why}){cleared}; a turn may end with its tasks open until the next make task-start{stop}\n"), String::new(), 0)
}

// The started-task mark goes with its feature. A mark names a task being worked, and the push's holding box (`open-features --holding`)
// holds a push that carries its edits, so a mark left behind by a feature set down would refuse other work's landings.
//
// The marks of this feature that this tree wrote, and the main worktree's `active-task` where it names this feature (the older form, which
// held one mark for the whole repository; `features::marks::clear`), are removed after the set-down's row is written. Another feature's,
// another worktree's, or one that cannot be read, stay as they are, and a failed clear fails nothing. The next `make task-start` writes one
// again. Returns the task the mark named, or none.
fn clear_mark(common: &Path, top: &Path, feature: &str) -> Option<String> {
    l7r_records::features::marks::clear(common, top, feature)
}

#[cfg(test)]
mod tests;
