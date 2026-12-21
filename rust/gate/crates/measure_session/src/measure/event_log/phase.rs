// `l7r-gate measure event-log phase`: the shell's door to the ONE Phase writer (feature 451 T153; the GM 2026-11-22: "we want everything
// measured so we know where our time goes, especially for compiling, running tests, and generating maps"). Only the checks' wrapper
// (T05) and `make land` (T06) wrote `Phase` lines, so a hook suite, `make record`, `make quick`, `make preflight` and `make cohort`
// were invisible to `make where-time`. A recipe or `hookrun.sh` times its own step and hands the spans here, one call for many (a
// `hooks-test` run's 57 suites are one process after the fan-out, not 57: one call a suite cost 6.9 s on a loaded host, measured
// 2026-11-20 for `hookrun.sh --jobs`), each written through `phase_row` and `append_row_with`. It feeds the task time breakdown
// (`make task-time`, 451 T243).
//
// ```text
// l7r-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--feature <F>] [--task <T>] [--nested] [--wide <why>]
//     [--cargo-json <file>] [--tokens-lent <n>] [--kept-why <why>] [--finding <line>]... <step>:<t0>:<t1>:<code>[:<name>[:<log>]]...
// ```
//
// `t0` and `t1` are UTC seconds since the epoch (`date +%s.%N`, bash's `$EPOCHREALTIME`); `--make` defaults to the outermost make above
// this process (`l7r_base::make::outermost_goal`), as the landing's lines read theirs. `--task` files the lines under that task, where
// the writer's own chain would read the tree's marks (451 T286: `closing-checks.sh`'s launch line carries its caller's `T=`, as the
// call's `PreToolUse` line does: of 464 `make closing-checks` calls in 451's log, the Phase lines their session wrote before its next
// such call named only other tasks after 198, measured 2026-11-27 - in a pool tree the chain read the tree's previous task).
// `--nested` marks each line `"nested": true` (461 T219): a launcher's tool build under a holder's slot mark (`build-slot.sh`), a
// test that ran a tree's launcher, whose span its holder's own step already holds - so a reader ties it inside that step and never
// counts it loose beside it (`where_time::columns::ran::tie`).
// `--wide` puts its words on each line of the call as `wide`: why a tool build was told to take a wide slot (497 T46, `build-slot.sh`'s
// `build_slot_tell`).
// `--finding` (repeated) puts its lines on each line of the call as `findings`, in order (468 T29: a red `make static` step's first
// findings, `scripts/gates/static-run.sh`, one call a step); a call without one writes no `findings`.
// `--cargo-json <file>` and `--tokens-lent <n>` go on the call's LAST line alone, the build's own (`build_slot_phase` writes its
// `slot-wait` span first), as `rebuilt` and `tokens_lent` (499 T55): `rebuilt` the targets cargo compiled, each `compiler-artifact`
// line of its `--message-format=json-render-diagnostics` output with `"fresh": false`, in order, once each (a build script named
// `<its package's directory>/build`; no key where the file cannot be read, `[]` where nothing compiled), and `tokens_lent` the most
// compiler tokens the build's jobserver broker held past its first at once. WHY: 499 T50 had to estimate both for the 208 builder-tree
// l7r-gate builds of 2026-12-20 (44,208 s) from reflogs, task diffs and a one-hour census that saw 9 of them
// (`docs/records/measurements/2026-12-20/499-t50-gate-build-seconds/results.md`).
// `--kept-why <why>` goes on the LAST line alone too, as `kept_why` (499 T84): why the launcher ran no kept build in place of this one
// (`tool-source.sh`'s `tools_beside`), which `make tool-builds` classes its leftovers by. WHY: 25 of 2026-12-19/20's 33 builds with only
// a built-on crate edited built though a kept build of their HEAD stood, and no log said which ask had failed.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use l7r_base::env::Reader;
use l7r_event_log::guards::event_log_hooks::{append_row_with, phase_row};
use serde_json::Value;

use super::super::reply;
use crate::Reply;

// The usage.
pub const USAGE: &str = "usage: l7r-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--feature <F>] [--task <T>] [--nested] [--wide <why>] [--cargo-json <file>] [--tokens-lent <n>] [--kept-why <why>] [--finding <line>]... <step>:<t0>:<t1>:<code>[:<name>[:<log>]]...\n";

// A span read: its step, start, end, exit code, name and kept log.
type Span = (String, SystemTime, SystemTime, i32, String, String);

// One span's `<step>:<t0>:<t1>:<code>[:<name>[:<log>]]`, the log the rest after the fifth colon: a failed hook suite's kept log,
// relative to the common git directory (451 T414), which `hookrun.sh` names without a colon or a space.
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

// The command: each span a line, exit 0; a span it cannot read, a `--tokens-lent` not a count, or no `--root` or `--src`, the usage
// and exit 2, nothing written.
pub fn cli(args: &[String], env: &Reader) -> Reply {
    let (mut root, mut src, mut make, mut feature, mut task, mut spans) =
        (None, None, None, None, None, Vec::new());
    let (mut wide, mut cargo_json, mut lent, mut kept_why) = (None, None, None, None);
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
    build.extend(kept_why.map(|w| ("kept_why".to_owned(), Value::from(w))));
    let make = make.unwrap_or_else(|| {
        l7r_base::make::outermost_goal(Path::new("/proc"), std::process::id()).unwrap_or_default()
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
        if i == last {
            row.extend(build.clone());
        }
        let _ = append_row_with(root, feature.as_deref(), row, env);
    }
    reply(String::new(), String::new(), 0)
}

// The build's own fields (499 T55): `rebuilt` from cargo's JSON file, where it can be read, and `tokens_lent`; None where the count
// is not a whole number.
fn build_fields(cargo_json: Option<&str>, lent: Option<&str>) -> Option<Vec<(String, Value)>> {
    let mut out = Vec::new();
    if let Some(text) = cargo_json.and_then(|p| std::fs::read_to_string(p).ok()) {
        out.push(("rebuilt".to_owned(), Value::from(rebuilt(&text))));
    }
    if let Some(n) = lent {
        out.push((
            "tokens_lent".to_owned(),
            Value::from(n.parse::<u64>().ok()?),
        ));
    }
    Some(out)
}

// The targets cargo compiled, in order, once each: every `compiler-artifact` line with `"fresh": false`, a target by its name and a
// build script (kind `custom-build`, named `build-script-build` in every package) by its package's directory and `/build`. A line that
// is not JSON (none is, but cargo's own) is passed over.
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
