// What the cohort's readers share with the rest of the gate: git's answer, a record's value read as Python reads it, and the
// port switch.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

// `git <args>`: whether it succeeded, and its stdout.
#[must_use]
pub fn git(root: &Path, args: &[&str]) -> (bool, String) {
    let done = l7r_base::spawn::output(Command::new("git").arg("-C").arg(root).args(args));
    done.map_or((false, String::new()), |o| {
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    })
}

// `int(v)`: a number, or a numeric string, else 0.
#[must_use]
pub fn int(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(0)
}

// `str(rec.get(key))`: the record's value as text, `None` when absent, because a record's `utc` is compared as text.
#[must_use]
pub fn text(rec: &Value, key: &str) -> String {
    match rec.get(key) {
        None | Some(Value::Null) => "None".to_owned(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

// Python's truth of a JSON value.
#[must_use]
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "seed counts, far inside f64's exact range"
)]
#[must_use]
pub fn percent(part: usize, whole: usize) -> f64 {
    100.0 * part as f64 / whole.max(1) as f64
}

// The switches' file, whose `port` entry is the port switch: at `rust-only` the hamlet reviews are set aside, at `integrated`
// they are owed.
pub const SWITCHES: &str = "docs/settings/switches.json";
const PORT_STATES: [&str; 2] = ["rust-only", "integrated"];

fn port_state(text: &str) -> Option<String> {
    let data: Value = serde_json::from_str(text).ok()?;
    if !data.is_object() {
        return None;
    }
    let got = if truthy(&data["port"]) {
        data["port"].get("state")?.as_str()?
    } else {
        "rust-only"
    };
    PORT_STATES.contains(&got).then(|| got.to_owned())
}

// The port switch; a malformed entry closes to the last committed file's state, the state in force. A file missing from a tree
// of this project is read the same way, not as a switch never set, and said on stderr whichever command asked. It stands here,
// below the cohort and the reviews, since both ask it.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile
#[must_use]
pub fn port_mode(root: &Path) -> String {
    let now = if let Some(gone) = l7r_base::settings::missing(root, SWITCHES) {
        eprintln!("port switch: {gone} - the last committed state in force");
        String::new()
    } else {
        let Ok(now) = std::fs::read_to_string(root.join(SWITCHES)) else {
            return "rust-only".to_owned();
        };
        now
    };
    port_state(&now)
        .or_else(|| {
            let (ok, committed) = git(root, &["show", &format!("HEAD:{SWITCHES}")]);
            port_state(&committed).filter(|_| ok)
        })
        .unwrap_or_else(|| "rust-only".to_owned())
}

#[cfg(test)]
mod tests;
