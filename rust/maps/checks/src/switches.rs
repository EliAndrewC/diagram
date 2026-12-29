// The iteration switches `claims`, `port` and `research`: `.settings/switches.toml` holds each that differs from its default. `research` is read by
// `karo_maps_shared::switches`, which takes a missing or malformed entry as `open`. For the other two:
//
// - No file, and a file without the entry, is the defaults, except in a tree of this project, where the file should be: there it closes as a malformed one does,
//   and says MISSING.
// - A malformed file closes them: `claims` at `clean`, `port` at the last committed state.
//
// Unknown keys are ignored on purpose, so that a block left from a switch that is no more does no harm.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use karo_lane::pool_hold::category;
use karo_text::layout::{self, Layout, Shape};
use karo_text::settings_file::{self, committed, entries, SWITCHES};

use serde_json::{json, Map, Value};

use karo_gate_core::codeid::{gate_tree, stated};
use karo_gate_core::Reply;

const CLAIMS_STATES: [&str; 2] = ["report", "clean"];
const DEFAULT_CLAIMS: &str = "report";
const PORT_STATES: [&str; 2] = ["rust-only", "integrated"];
const DEFAULT_PORT: &str = "rust-only";
const DEFAULT_RESEARCH: &str = "open";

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

    fn entry(&self) -> Map<String, Value> {
        let all = [
            ("state", &self.state),
            ("why", &self.why),
            ("who", &self.who),
            ("utc", &self.utc),
        ];
        all.map(|(k, v)| (k.to_owned(), json!(v)))
            .into_iter()
            .collect()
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
    let data = committed(SWITCHES, |p| {
        karo_gate_core::record::repo::git_show(root, "HEAD", p)
    })
    .unwrap_or_default();
    let port = data.get("port").cloned().unwrap_or_default();
    let state = port["state"].as_str().unwrap_or_default();
    if PORT_STATES.contains(&state) {
        state
    } else {
        DEFAULT_PORT
    }
    .to_owned()
}

// The axes closed: claims `clean`, the port at the last committed state; `label` is MALFORMED or MISSING, `error` its detail.
fn closed(label: &str, error: &str, root: &Path) -> Switches {
    let why = format!("the switch record is {label} ({error}) - failing closed");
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
fn axis(
    data: &Map<String, Value>,
    name: &str,
    allowed: &[&str; 2],
    default: &str,
) -> Result<Axis, String> {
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
    let r = karo_maps_shared::switches::research(root);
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
    let file = SWITCHES;
    if let Some(gone) = karo_project::settings::missing(root, file) {
        return Switches {
            research: research_axis(root),
            ..closed("MISSING", &gone, root)
        };
    }
    let path = root.join(file);
    if !path.is_file() {
        return Switches::defaults();
    }
    let data = match entries(&std::fs::read_to_string(&path).unwrap_or_default()) {
        Ok(data) => data,
        Err(why) => return closed("MALFORMED", &why, root),
    };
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
    let done = karo_os::spawn::output(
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
            "nothing written: a switch is thrown in the coordinator's tree, whose {} every session reads, and this tree is {} - run it in {}",
            SWITCHES,
            root.display(),
            home.display()
        )),
        _ => Ok(()),
    }
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.thrown_with_reason
// Set one axis and keep the others and the tiers' knobs, which are entries of the same file; thrown to its default, its entry is taken
// out. A malformed file is replaced here, because a throw is how it is repaired, and the change is a diff that someone reads.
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
        "research" => karo_maps_shared::switches::RESEARCH_STATES,
        _ => ["", ""],
    };
    if state.is_empty() || !allowed.contains(&state) {
        return Err(format!("unknown switch {name}={state}"));
    }
    thrown_here(root)?;
    let new = Axis {
        state: state.to_owned(),
        why: why.trim().to_owned(),
        who: who_am_i(root),
        utc: utc.to_owned(),
    };
    let default = match name {
        "claims" => DEFAULT_CLAIMS,
        "port" => DEFAULT_PORT,
        _ => DEFAULT_RESEARCH,
    };
    let entry = Some(new.entry()).filter(|_| state != default);
    let path = root.join(SWITCHES);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let set = |text: &str| settings_file::with(text, name, entry.as_ref());
    let body = set(&text).or_else(|_| set(""))?;
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    stated(folder.and_then(|()| std::fs::write(&path, body)), SWITCHES)?;
    Ok(read(root))
}

// The tiers' knobs as `make tiers` shows them, the switches shown above them left out, read from the switch record's home that the layout resolver names (the coordinator's
// tree, whichever tree asks), else from `root` where no git directory stands above it.
fn tiers(root: &Path) -> String {
    let home = Layout::of(root).map_or_else(|| root.to_path_buf(), |l| l.switch_home());
    karo_lane::tiers::describe_knobs(&home)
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
    let mut head = "switches (.settings/switches.toml):".to_owned();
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

// `karo-gate switches show | state AXIS | map-skip WHAT | set AXIS STATE --why W`.
pub fn cli(args: &[String], root: &Path, utc: &str) -> Reply {
    let say = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["show"] => say(
            format!(
                "{}\n{}\n{}",
                describe(&read(root)),
                tiers(root),
                on_hold(root)
            ),
            String::new(),
            0,
        ),
        ["state", "claims"] => say(format!("{}\n", read(root).claims.state), String::new(), 0),
        ["state", "port"] => say(format!("{}\n", read(root).port.state), String::new(), 0),
        ["state", "research"] => say(format!("{}\n", read(root).research.state), String::new(), 0),
        // a map path's skip: its line said and 0 where the map work is off; 1, silent, where it runs
        // PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped
        // PROCESS: HELD_CODE_LEFT_UNCHECKED.held_steps_skipped
        ["map-skip", what] if crate::map_work::off_at(root) => say(
            format!("{}\n", crate::map_work::skipped(what)),
            String::new(),
            0,
        ),
        ["map-skip", _] => say(String::new(), String::new(), 1),
        ["set", name, state, "--why", why] => match write(root, name, state, why, utc) {
            Ok(sw) => {
                let held = if *name == "research" {
                    on_hold(root)
                } else {
                    String::new()
                };
                say(format!("{}\n{held}", describe(&sw)), String::new(), 0)
            }
            Err(why) => say(String::new(), format!("switches: REFUSED - {why}\n"), 1),
        },
        _ => say(
            String::new(),
            "usage: karo-gate switches show | state AXIS | map-skip WHAT | set AXIS STATE --why W\n"
                .to_owned(),
            2,
        ),
    }
}

fn utc_of(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// `karo-gate switches ...`, refused outside this project's make.
pub fn guarded(args: &[String], root: &Path, procs: &dyn karo_gate_core::via_make::Procs) -> Reply {
    let tree = gate_tree(root);
    if let Some(text) =
        karo_gate_core::via_make::refusal(procs, &tree, "l7r.diagram.switches", "switches")
    {
        return Reply {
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
