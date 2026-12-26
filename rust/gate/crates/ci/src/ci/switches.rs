// The iteration switches: `docs/settings/switches.json` holds `claims`, `port` and `research`. `research` is read by
// `l7r_lane_facts::switches`, which takes a missing or malformed entry as `open`. For the other two:
//
// - No file is the defaults, except in a tree of this project, where the file should be: there it closes as a malformed one does,
//   and says MISSING.
// - A malformed file closes them: `claims` at `clean`, `port` at the last committed state.
//
// Unknown keys are ignored on purpose, so that a block left from a switch that is no more does no harm.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_lane::pool_hold::category;
use l7r_text::layout::{self, Layout, Shape};

use serde_json::{json, Value};

use crate::codeid::stated;

const FILE: &str = "docs/settings/switches.json";
const CLAIMS_STATES: [&str; 2] = ["report", "clean"];
const DEFAULT_CLAIMS: &str = "report";
const PORT_STATES: [&str; 2] = ["rust-only", "integrated"];
const DEFAULT_PORT: &str = "rust-only";
const DEFAULT_RESEARCH: &str = "open";
// The idle timer's entry in its command line.
const IDLE_TIMER_MARK: &str = "--idle-tests";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Axis {
    pub state: String,
    pub why: String,
    pub who: String,
    pub utc: String,
}

impl Axis {
    fn bare(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            ..Self::default()
        }
    }

    fn json(&self) -> Value {
        json!({"state": self.state, "why": self.why, "who": self.who, "utc": self.utc})
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switches {
    // Non-empty when the file was malformed, or missing from a tree of this project: `claims` then reads `clean`, `port` its last
    // committed state and `research` its default. It opens MALFORMED or MISSING.
    pub error: String,
    pub claims: Axis,
    pub port: Axis,
    // `open` or `deferred`.
    pub research: Axis,
}

impl Switches {
    fn defaults() -> Self {
        Self {
            error: String::new(),
            claims: Axis::bare(DEFAULT_CLAIMS),
            port: Axis::bare(DEFAULT_PORT),
            research: Axis::bare(DEFAULT_RESEARCH),
        }
    }
}

// The state of the last committed file, the state in force when the working copy's port entry is malformed.
fn committed_port(root: &Path) -> String {
    let text = l7r_gate_core::record::repo::git_show(root, "HEAD", FILE).unwrap_or_default();
    let data: Value = serde_json::from_str(&text).unwrap_or_default();
    let state = data["port"]["state"].as_str().unwrap_or_default();
    if PORT_STATES.contains(&state) {
        state
    } else {
        DEFAULT_PORT
    }
    .to_owned()
}

// The axes closed: claims `clean`, the port at the last committed state; `label` is MALFORMED or MISSING, `error` its detail.
fn closed(label: &str, error: &str, root: &Path) -> Switches {
    let why = format!("switches.json is {label} ({error}) - failing closed");
    Switches {
        error: format!("{label} - {error}"),
        claims: Axis {
            state: "clean".to_owned(),
            why: why.clone(),
            ..Axis::default()
        },
        port: Axis {
            state: committed_port(root),
            why,
            ..Axis::default()
        },
        research: Axis::bare(DEFAULT_RESEARCH),
    }
}

fn text(raw: &Value, key: &str) -> String {
    raw[key].as_str().unwrap_or_default().to_owned()
}

// An axis, or why its entry is malformed; a missing entry is its default.
fn axis(data: &Value, name: &str, allowed: &[&str; 2], default: &str) -> Result<Axis, String> {
    let Some(raw) = data.get(name) else {
        return Ok(Axis::bare(default));
    };
    if !raw.is_object() {
        return Err(format!("'{name}' is not an object"));
    }
    let state = raw["state"].as_str().unwrap_or_default();
    if !allowed.contains(&state) {
        return Err(format!(
            "{name}.state is {}, not one of ('{}', '{}')",
            raw["state"], allowed[0], allowed[1]
        ));
    }
    Ok(Axis {
        state: state.to_owned(),
        why: text(raw, "why"),
        who: text(raw, "who"),
        utc: text(raw, "utc"),
    })
}

// The research axis through its one reader, which the guard and the tick share.
fn research_axis(root: &Path) -> Axis {
    let r = l7r_lane_facts::switches::research(root);
    Axis {
        state: r.state,
        why: r.why,
        who: r.who,
        utc: r.utc,
    }
}

#[must_use]
pub fn read(root: &Path) -> Switches {
    // a file missing from a tree of this project does not mean "never set", so it closes as a malformed one does, and says so
    // PROCESS: MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile
    if let Some(gone) = l7r_base::settings::missing(root, FILE) {
        return Switches {
            research: research_axis(root),
            ..closed("MISSING", &gone, root)
        };
    }
    let path = root.join(FILE);
    if !path.is_file() {
        return Switches::defaults();
    }
    let data: Value =
        match serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default()) {
            Ok(data) => data,
            Err(why) => return closed("MALFORMED", &why.to_string(), root),
        };
    if !data.is_object() {
        return closed("MALFORMED", "top level is not an object", root);
    }
    // a bad port entry stands at the state in force
    // PROCESS: RESEARCH_CLAIMS_CHECKED.switch_decides
    let claims = axis(&data, "claims", &CLAIMS_STATES, DEFAULT_CLAIMS).unwrap_or_else(|why| Axis {
        state: "clean".to_owned(),
        why: format!("the claims entry is MALFORMED ({why}) - failing closed"),
        ..Axis::default()
    });
    let port = axis(&data, "port", &PORT_STATES, DEFAULT_PORT).unwrap_or_else(|why| Axis {
        state: committed_port(root),
        why: format!("the port entry is MALFORMED ({why}) - the last committed state in force"),
        ..Axis::default()
    });
    Switches {
        error: String::new(),
        claims,
        port,
        research: research_axis(root),
    }
}

fn who_am_i(root: &Path) -> String {
    let done = l7r_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["config", "user.name"]),
    );
    let name = done
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default();
    Some(name)
        .filter(|n| !n.is_empty())
        .unwrap_or("unknown".to_owned())
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.thrown_with_reason
// Whether a switch may be thrown in `root`: in the develop branch layout, in the coordinator's tree alone, whose record the sessions
// read. A throw in another tree would be committed there and change nothing for them. Where the registry names no coordinator's tree,
// each tree reads its own record, so a throw is taken in any.
fn thrown_here(root: &Path) -> Result<(), String> {
    let home = Layout::of(root)
        .filter(|l| l.shape() == Shape::Layout)
        .map(|l| l.switch_home());
    match home {
        Some(home) if home != root => Err(format!(
            "nothing written: a switch is thrown in the coordinator's tree, whose {FILE} every session reads, and this tree is {} - run it in {}",
            root.display(),
            home.display()
        )),
        _ => Ok(()),
    }
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.thrown_with_reason
// Set one axis and keep the others. A malformed file is replaced here, because a throw is how it is repaired, and the change is a
// diff that someone reads.
pub fn write(
    root: &Path,
    name: &str,
    state: &str,
    why: &str,
    utc: &str,
) -> Result<Switches, String> {
    if why.trim().is_empty() {
        return Err("a reason is required (REASON=...) - a reason someone will READ is a decision you have to defend".to_owned());
    }
    let allowed = match name {
        "claims" => CLAIMS_STATES,
        "port" => PORT_STATES,
        "research" => l7r_lane_facts::switches::RESEARCH_STATES,
        _ => ["", ""],
    };
    if state.is_empty() || !allowed.contains(&state) {
        return Err(format!("unknown switch {name}={state}"));
    }
    thrown_here(root)?;
    let current = read(root);
    let mut out = if current.error.is_empty() {
        current
    } else {
        Switches::defaults()
    };
    let new = Axis {
        state: state.to_owned(),
        why: why.trim().to_owned(),
        who: who_am_i(root),
        utc: utc.to_owned(),
    };
    match name {
        "claims" => out.claims = new,
        "port" => out.port = new,
        _ => out.research = new,
    }
    let path = root.join(FILE);
    stated(std::fs::create_dir_all(root.join("docs/settings")), FILE)?;
    // the tiers' knobs (`l7r_lane::tiers`) are axes of this file with a reader and a setter of their own, so a throw here has to write
    // each back as it stands, or it would reset every knob to its default
    let mut all = knobs(root);
    all.insert("claims".to_owned(), out.claims.json());
    all.insert("port".to_owned(), out.port.json());
    all.insert("research".to_owned(), out.research.json());
    let body = stated(
        serde_json::to_string_pretty(&Value::Object(all)).map_err(std::io::Error::other),
        FILE,
    )?;
    stated(std::fs::write(path, format!("{body}\n")), FILE)?;
    Ok(out)
}

// The tiers' knobs that `root`'s record holds, each entry as it stands; none where the record does not parse. The knobs are those the
// same tree lists, and every entry is kept where that list does not read, since one dropped would reset its knob.
fn knobs(root: &Path) -> serde_json::Map<String, Value> {
    let text = std::fs::read_to_string(root.join(FILE)).unwrap_or_default();
    let data: Value = serde_json::from_str(&text).unwrap_or_default();
    let list = l7r_lane_facts::knobs::Knobs::of(root);
    let named = |k: &String| list.as_ref().map_or(true, |l| l.has(k));
    let held = data.as_object().cloned().unwrap_or_default();
    held.into_iter().filter(|(k, _)| named(k)).collect()
}

// The tiers' knobs as `make tiers` shows them, the switches shown above them left out, read from the switch record's home that the layout resolver names (the coordinator's
// tree, whichever tree asks), else from `root` where no git directory stands above it.
fn tiers(root: &Path) -> String {
    let home = Layout::of(root).map_or_else(|| root.to_path_buf(), |l| l.switch_home());
    l7r_lane::tiers::describe_knobs(&home)
}

// The line of each category of tasks on hold, with its count and what is at work ([`category::lines`]).
// PROCESS: BUILDER_SCHEDULING_POLICY.category_held
fn on_hold(root: &Path) -> String {
    let common = layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    category::lines(&common, &category::held(&common))
}

fn described(name: &str, a: &Axis, default: &str) -> String {
    if a.state == default && a.why.is_empty() {
        format!("  {name:<7} {:<10} (default)", a.state)
    } else {
        let who = if a.who.is_empty() { "?" } else { &a.who };
        format!(
            "  {name:<7} {:<10} since {} by {who}: {}",
            a.state, a.utc, a.why
        )
    }
}

#[must_use]
pub fn describe(sw: &Switches) -> String {
    let mut head = "switches (docs/settings/switches.json):".to_owned();
    if !sw.error.is_empty() {
        let _ = write!(
            head,
            "\n  {} - claims closed until a `make claims-*`, `make port-*` or `make research-*` rewrites it",
            sw.error
        );
    }
    [
        head,
        described("claims", &sw.claims, DEFAULT_CLAIMS),
        described("port", &sw.port, DEFAULT_PORT),
        described("research", &sw.research, DEFAULT_RESEARCH),
    ]
    .join("\n")
}

// The process table this needs, given by the caller so that a test, not the machine, decides which exit of the walk it reaches.
pub trait Table {
    fn parent(&self, pid: u32) -> Option<u32>;
    fn cmdline(&self, pid: u32) -> String;
}

pub struct LiveTable;

impl Table for LiveTable {
    fn parent(&self, pid: u32) -> Option<u32> {
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        status
            .lines()
            .find_map(|l| l.strip_prefix("PPid:"))
            .and_then(|v| v.trim().parse().ok())
    }

    fn cmdline(&self, pid: u32) -> String {
        let raw = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        String::from_utf8_lossy(&raw).replace('\0', " ")
    }
}

fn ancestors(pid: u32, table: &dyn Table) -> Vec<u32> {
    let (mut out, mut at) = (Vec::new(), pid);
    while at > 1 && out.len() < 64 {
        match table.parent(at) {
            Some(parent) if parent > 0 => {
                out.push(parent);
                at = parent;
            }
            _ => break,
        }
    }
    out
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.own_record
// Does this process descend from the idle timer that wrote `idle-tests.running` in the git common directory? The Makefile runs the
// gate as `idle-done` where it does, so that an unattended gate neither grants nor revokes a push.
pub fn idle_context(top: &Path, pid: u32, table: &dyn Table) -> bool {
    // the git common directory, where the timer writes it: a worktree's `.git` is a file
    let common = layout::common_dir(top).unwrap_or_else(|| top.join(".git"));
    let Some(timer) = std::fs::read_to_string(common.join("idle-tests.running"))
        .ok()
        .and_then(|t| t.trim().parse::<u32>().ok())
    else {
        return false;
    };
    let line = table.cmdline(timer);
    ancestors(pid, table).contains(&timer)
        && line.contains(IDLE_TIMER_MARK)
        && line.contains(" timer ")
}

// `l7r-gate switches show | state AXIS | idle | map-skip WHAT | set AXIS STATE --why W`.
pub fn cli(args: &[String], root: &Path, utc: &str) -> crate::Reply {
    let say = |stdout: String, stderr: String, code: i32| crate::Reply {
        stdout,
        stderr,
        code,
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["show"] => say(
            format!("{}\n{}\n{}", describe(&read(root)), tiers(root), on_hold(root)),
            String::new(),
            0,
        ),
        ["state", "claims"] => say(format!("{}\n", read(root).claims.state), String::new(), 0),
        ["state", "port"] => say(format!("{}\n", read(root).port.state), String::new(), 0),
        ["state", "research"] => say(format!("{}\n", read(root).research.state), String::new(), 0),
        // a map path's skip: its line said and 0 where the map work is off; 1, silent, where it runs
        // PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
        ["map-skip", what] if l7r_lane::map_work::off_at(root) => {
            say(format!("{}\n", l7r_lane::map_work::skipped(what)), String::new(), 0)
        }
        ["map-skip", _] => say(String::new(), String::new(), 1),
        ["idle"] => say(
            format!(
                "{}\n",
                u8::from(idle_context(root, std::process::id(), &LiveTable))
            ),
            String::new(),
            0,
        ),
        ["set", name, state, "--why", why] => match write(root, name, state, why, utc) {
            Ok(sw) => {
                let held = if *name == "research" { on_hold(root) } else { String::new() };
                say(format!("{}\n{held}", describe(&sw)), String::new(), 0)
            }
            Err(why) => say(String::new(), format!("switches: REFUSED - {why}\n"), 1),
        },
        _ => say(
            String::new(),
            "usage: l7r-gate switches show | state AXIS | idle | map-skip WHAT | set AXIS STATE --why W\n"
                .to_owned(),
            2,
        ),
    }
}

fn utc_of(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = l7r_os::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// `l7r-gate switches ...`, refused outside this project's make.
pub fn guarded(
    args: &[String],
    root: &Path,
    procs: &dyn l7r_gate_core::via_make::Procs,
) -> crate::Reply {
    let tree = crate::codeid::gate_tree(root);
    if let Some(text) =
        l7r_gate_core::via_make::refusal(procs, &tree, "l7r.diagram.switches", "switches")
    {
        return crate::Reply {
            stdout: String::new(),
            stderr: text,
            code: 2,
        };
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    cli(args, root, &utc_of(secs))
}

#[cfg(test)]
mod tests;
