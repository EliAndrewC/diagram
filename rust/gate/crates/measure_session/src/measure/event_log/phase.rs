// `karo-gate measure event-log phase`: how a shell script or a `make` recipe writes `Phase` lines to the event log, so that the time of
// its steps is seen by `make where-time` and `make task-time`. The caller times its steps and can hand many spans over in one call: each
// call starts a process, and a separate call for each suite of a `hooks-test` run took seconds on a loaded host. Each span is written
// through `phase_row` and `append_row_with`, the one writer of such lines.
//
// ```text
// karo-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--feature <F>] [--task <T>] [--nested] [--wide <why>]
//     [--cargo-json <file>] [--tokens-lent <n>] [--kept-why <why>] [--line <line>] [--cpu <s>[,<s>]...] [--finding <line>]... <step>:<t0>:<t1>:<code>[:<name>[:<log>]]...
// ```
//
// - `t0` and `t1` are UTC seconds since the epoch (`date +%s.%N`, bash's `$EPOCHREALTIME`).
// - `--make` defaults to the outermost make above this process (`karo_base::make::outermost_goal`), as the landing's lines read theirs.
// - `--task` files the lines under that task. Without it the writer names the task the builder pool says holds the tree, else the last
//   one started there, which need not be the caller's; `closing-checks.sh` passes its caller's `T=`.
// - `--nested` marks each line `"nested": true`: a step whose span lies inside another recorded step, such as a launcher's tool build
//   under a holder's slot mark (`build-slot.sh`). A reader ties it inside that step and does not count its time a second time
//   (`where_time::columns::ran::tie`).
// - `--wide` puts its words on each line as `wide`: why a tool build was told to take a wide slot (`build_slot_tell` in `build-slot.sh`).
// - `--finding`, repeated, puts its lines on each line as `findings`, in order: the first findings of a red `make static` step
//   (`scripts/gates/static-run.sh`). A call without one writes no `findings`.
// - `--cargo-json`, `--tokens-lent` and `--kept-why` go on the call's last line alone, which is the build's own: `build_slot_phase`
//   writes the span of its wait for a slot first.
// - `--cargo-json <file>` becomes `rebuilt`, the targets cargo compiled, so that what a build cost can be read against what it had to
//   compile. It reads the `compiler-artifact` lines with `"fresh": false` of cargo's `--message-format=json-render-diagnostics` output,
//   in order, once each (a build script named `<its package's directory>/build`). There is no key where the file cannot be read, and `[]`
//   where nothing compiled. The same file gives `units`, each crate compiled with its seconds, features, content and cargo's reason, as a
//   test build's line has them (`karo_gate_rustc_base::why`): the launchers put cargo's log lines after its messages (S1750). No key
//   where there is none.
// - `--tokens-lent <n>` becomes `tokens_lent`: the most compiler tokens the build's jobserver broker lent at once, past its first.
// - `--kept-why <why>` becomes `kept_why`: why the launcher ran no kept build in place of this one (`tools_beside` in `tool-source.sh`),
//   by which `make tool-builds` classes such builds.
// - `--cpu <s>[,<s>]...` becomes `cpu`, the processor seconds each span used, one for each span in its order (`scripts/gates/last-run.sh`).
// - `--line <first kind>,<last kind>,<since>,<left>` goes on the `slot-wait` lines alone, as the fields of the line for a compiler token the build
//   stood in (`karo_gate_rustc_base::line`).

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use karo_event_log::guards::event_log_hooks::{append_row_with, phase_row};
use karo_gate_rustc_base::line::Line;
use karo_text::env::Reader;
use serde_json::Value;

use super::super::reply;
use crate::Reply;

// What a call that cannot be read is answered with.
pub const USAGE: &str = "usage: karo-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--feature <F>] [--task <T>] [--nested] [--wide <why>] [--cargo-json <file>] [--tokens-lent <n>] [--kept-why <why>] [--line <line>] [--cpu <s>[,<s>]...] [--finding <line>]... <step>:<t0>:<t1>:<code>[:<name>[:<log>]]...\n";

// A span read: its step, start, end, exit code, name and kept log.
type Span = (String, SystemTime, SystemTime, i32, String, String);

// One span's `<step>:<t0>:<t1>:<code>[:<name>[:<log>]]`. The log is all that follows the fifth colon: a failed hook suite's kept log,
// relative to the common git directory, which `hookrun.sh` names without a colon or a space.
fn span(word: &str) -> Option<Span> {
    let mut parts = word.splitn(6, ':');
    let step = parts.next().filter(|s| !s.is_empty())?.to_owned();
    let at = |t: Option<&str>| {
        let s: f64 = t?.parse().ok()?;
        (s.is_finite() && s >= 0.0).then(|| UNIX_EPOCH + Duration::from_secs_f64(s))
    };
    let (t0, t1) = (at(parts.next())?, at(parts.next())?);
    let code = parts.next()?.parse().ok()?;
    let mut rest = || parts.next().unwrap_or("").to_owned();
    let (name, log) = (rest(), rest());
    Some((step, t0, t1, code, name, log))
}

// The command: each span a line, exit 0. A span it cannot read, a `--tokens-lent` that is no count, a `--line` that is none, a `--cpu` that is not one number of seconds for each span, or a missing `--root` or `--src` is
// the usage and exit 2, with nothing written.
pub fn cli(args: &[String], env: &Reader) -> Reply {
    let (mut root, mut src, mut make, mut feature, mut task, mut spans) =
        (None, None, None, None, None, Vec::new());
    let (mut wide, mut cargo_json, mut lent, mut kept_why, mut line, mut cpu) =
        (None, None, None, None, None, None);
    let mut nested = false;
    let mut findings: Vec<Value> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--nested" => {
                nested = true;
                continue;
            }
            "--finding" => {
                let Some(line) = it.next() else {
                    return reply(String::new(), USAGE.to_owned(), 2);
                };
                findings.push(Value::from(line.as_str()));
                continue;
            }
            "--root" => &mut root,
            "--src" => &mut src,
            "--make" => &mut make,
            "--feature" => &mut feature,
            "--task" => &mut task,
            "--wide" => &mut wide,
            "--cargo-json" => &mut cargo_json,
            "--tokens-lent" => &mut lent,
            "--kept-why" => &mut kept_why,
            "--line" => &mut line,
            "--cpu" => &mut cpu,
            word => {
                let Some(s) = span(word) else {
                    return reply(
                        String::new(),
                        format!("phase: cannot read {word:?}\n{USAGE}"),
                        2,
                    );
                };
                spans.push(s);
                continue;
            }
        };
        *slot = it.next().cloned();
    }
    let (Some(root), Some(src)) = (root, src) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let Some(mut build) = build_fields(cargo_json.as_deref(), lent.as_deref()) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let Some(line) = line.map_or(Some(Line::default()), |w| Line::read(&w)) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let Some(cpu) = cpu_of(cpu.as_deref(), spans.len()) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    build.extend(kept_why.map(|w| ("kept_why".to_owned(), Value::from(w))));
    let make = make.unwrap_or_else(|| {
        karo_base::make::outermost_goal(Path::new("/proc"), std::process::id()).unwrap_or_default()
    });
    let root = Path::new(&root);
    let last = spans.len().saturating_sub(1);
    for (i, (step, t0, t1, code, name, log)) in spans.into_iter().enumerate() {
        let mut row = phase_row(&src, &step, (t0, t1), code, &make, root);
        for (key, value) in [
            ("name", name),
            ("log", log),
            ("task", task.clone().unwrap_or_default()),
            ("wide", wide.clone().unwrap_or_default()),
        ] {
            if !value.is_empty() {
                row.insert(key.into(), Value::from(value));
            }
        }
        if nested {
            row.insert("nested".into(), Value::Bool(true));
        }
        if !findings.is_empty() {
            row.insert("findings".into(), Value::Array(findings.clone()));
        }
        if let Some(s) = cpu.get(i) {
            row.insert("cpu".into(), Value::from(*s));
        }
        if step == "slot-wait" {
            row.extend(line.fields());
        }
        if i == last {
            row.extend(build.clone());
        }
        let _ = append_row_with(root, feature.as_deref(), row, env);
    }
    reply(String::new(), String::new(), 0)
}

// The processor seconds `said` gives each of `spans` spans, to a hundredth, none where nothing is said; None where it is not one number of
// seconds for each.
fn cpu_of(said: Option<&str>, spans: usize) -> Option<Vec<f64>> {
    let Some(said) = said else {
        return Some(Vec::new());
    };
    let read = |w: &str| {
        let s: f64 = w.parse().ok()?;
        (s.is_finite() && s >= 0.0).then(|| (s * 100.0).round() / 100.0)
    };
    let all: Option<Vec<f64>> = said.split(',').map(read).collect();
    all.filter(|a| a.len() == spans)
}

// The build's own fields: `rebuilt`, `drive` and `units` from cargo's JSON file, where it can be read, and `tokens_lent`; None where the count is not a whole
// number.
fn build_fields(cargo_json: Option<&str>, lent: Option<&str>) -> Option<Vec<(String, Value)>> {
    let mut out = Vec::new();
    if let Some(text) = cargo_json.and_then(|p| std::fs::read_to_string(p).ok()) {
        out.push(("rebuilt".to_owned(), Value::from(rebuilt(&text))));
        out.extend(drive(&text).map(|d| ("drive".to_owned(), Value::from(d))));
        let units = karo_gate_rustc_base::why::of_file(&text);
        if !units.is_empty() {
            out.push(("units".to_owned(), Value::Array(units)));
        }
    }
    if let Some(n) = lent {
        out.push((
            "tokens_lent".to_owned(),
            Value::from(n.parse::<u64>().ok()?),
        ));
    }
    Some(out)
}

// The drive cargo wrote to, by the first artifact it names; none where it names none.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.build_names_drive
fn drive(text: &str) -> Option<String> {
    let read = |l: &str| serde_json::from_str::<Value>(l).ok();
    let mut all = text.lines().filter_map(read);
    let first = all.find_map(|v| Some(v["filenames"].get(0)?.as_str()?.to_owned()))?;
    Some(karo_lane_facts::builds_outside::drive(Path::new(&first)))
}

// The targets cargo compiled, in order, once each: every `compiler-artifact` line with `"fresh": false`. A build script (kind
// `custom-build`) is named by its package's directory and `/build`, since cargo names it `build-script-build` in every package. A line
// that is not JSON is passed over.
pub(super) fn rebuilt(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v["reason"] != "compiler-artifact" || v["fresh"] != false {
            continue;
        }
        let target = &v["target"];
        let script = target["kind"]
            .as_array()
            .is_some_and(|k| k.iter().any(|x| x == "custom-build"));
        let name = if script {
            let dir = v["manifest_path"]
                .as_str()
                .map(Path::new)
                .and_then(Path::parent);
            let dir = dir
                .and_then(Path::file_name)
                .and_then(|d| d.to_str())
                .unwrap_or("?");
            format!("{dir}/build")
        } else {
            target["name"].as_str().unwrap_or("?").to_owned()
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

#[cfg(test)]
mod tests;
