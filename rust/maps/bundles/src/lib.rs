// What the maps and their research add to the round arbiter's work: the map project's program `karo-maps-bundles`, whose verbs
// `.settings/project/bundles.toml` lists. The arbiter, which is any project's, starts each at the top of the tree it judges, with an
// object of JSON on its input (`rust/gate/crates/arbiter/src/arbiter/project.rs` says what each holds), and takes what it prints. The hook
// that counts a page check's rounds asks `subject-blocks` in the same way. An exit other than 0 is a failure, said on its error output.

use std::io::Read;
use std::path::Path;

use karo_gate_core::record::repo::Fail;
use karo_gate_core::Reply;
use karo_maps_record::pages::subject_blocks;
use l7r_gate_bundle::record::bundle::subject::subject_files;
use l7r_gate_claims::claims;
use l7r_gate_owed::record::owed::{answer, Named};
use serde_json::Value;

pub mod cause;
pub mod question;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-bundles";

// The command line `bundles <verb>`, asked about the tree it is started in; its usage for any other, by which the build that is kept is
// known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let verb = match args {
        [area, verb] if area == "bundles" => verb,
        _ => "",
    };
    let root = std::env::current_dir().unwrap_or_default();
    Some(run(&root, verb, &mut std::io::stdin()))
}

// A verb's work: what it prints of the tree at the root, given the object on its input.
type Verb = fn(&Path, &Value) -> Result<String, Fail>;

const VERBS: [(&str, Verb); 8] = [
    ("subject-files", |root, on| {
        Ok(subject_files(root, text(on, "subject")).join("\n"))
    }),
    ("subject-blocks", |root, on| {
        let blocks = |s: String| (s.clone(), Value::from(subject_blocks(root, &s)));
        let all = texts(on, "subjects").into_iter().map(blocks);
        Ok(Value::Object(all.collect()).to_string())
    }),
    ("unit-files", |root, on| Ok(sheets(root, text(on, "unit")))),
    ("round-cause", |root, on| {
        cause::section(root, on).map(|parts| parts.join("\n"))
    }),
    ("question", |root, on| {
        question::sections(root, &texts(on, "texts")).map(|parts| parts.join("\n"))
    }),
    ("question-unstated", |_, on| {
        let named = |f: &Value| (text(f, "name").to_owned(), text(f, "text").to_owned());
        let files = on.get("files").and_then(Value::as_array);
        let files: Vec<_> = files.into_iter().flatten().map(named).collect();
        Ok(question::refusal(text(on, "why"), &files))
    }),
    ("accept-round", accept_round),
    ("accept-review", |root, on| {
        accept_review(root, text(on, "review"), text(on, "trigger"))
    }),
];

fn run(root: &Path, verb: &str, input: &mut dyn Read) -> Reply {
    let told = |stdout: String, stderr: String, code| Reply {
        stdout,
        stderr,
        code,
    };
    let Some((_, work)) = VERBS.iter().find(|(v, _)| *v == verb) else {
        let verbs: Vec<&str> = VERBS.iter().map(|(v, _)| *v).collect();
        let usage = format!("usage: {NAME} bundles {}\n", verbs.join("|"));
        return told(String::new(), usage, 2);
    };
    let on = serde_json::from_reader(input).map_err(|e| format!("its input is no JSON: {e}"));
    match on.and_then(|on| work(root, &on)) {
        Ok(said) => told(said, String::new(), 0),
        Err(why) => told(String::new(), format!("{why}\n"), 1),
    }
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn texts(v: &Value, k: &str) -> Vec<String> {
    let all = v.get(k).and_then(Value::as_array).into_iter().flatten();
    all.filter_map(Value::as_str).map(str::to_owned).collect()
}

// The folders of the sheet that a review unit, `<check>--<sheet>`, judged, from the one pool walk.
fn sheets(root: &Path, unit: &str) -> String {
    let name = unit.split_once("--").map_or(unit, |p| p.1);
    let walk = l7r_gate_pool::walk(root);
    let live = walk.in_tree(l7r_gate_pool::LIVE).filter(|m| m.name == name);
    let dirs: Vec<String> = live.map(l7r_gate_pool::Map::rel).collect();
    dirs.join("\n")
}

// An accept on a round's cap answers the check's units on its subject, a pop-up's or a question's, at today's words, so that the record no
// longer owes them: each unit answered, a line each.
fn accept_round(root: &Path, on: &Value) -> Result<String, Fail> {
    let (check, subject) = (text(on, "check"), text(on, "subject"));
    let (kind, name) = subject.split_once(':').unwrap_or((subject, ""));
    if !matches!(kind, "modal" | "q") || check.is_empty() || name.is_empty() {
        return Ok(String::new());
    }
    let checks: &[&str] = if check == "modal-research" {
        &["modal-accuracy", "modal-references", "modal-gaps"]
    } else {
        std::slice::from_ref(&check)
    };
    let named = Named {
        q: if kind == "modal" { "" } else { name },
        notes: "",
        key: "",
        kind: if kind == "modal" { name } else { "" },
    };
    let mut done = Vec::new();
    for c in checks {
        done.extend(answer(root, c, text(on, "result"), "", &named, "")?);
    }
    Ok(done.join("\n"))
}

// `make claims-accept` for the claims that `review`, `claims:<key>;<key>`, names: what it prints, a refusal as the failure it is.
fn accept_review(root: &Path, review: &str, trigger: &str) -> Result<String, Fail> {
    let keys = review.strip_prefix("claims:").unwrap_or(review);
    let root = root.to_string_lossy();
    let args = [
        "--root",
        &root,
        "accept",
        "--keys",
        keys,
        "--trigger",
        trigger,
    ];
    let done = claims::cli(&args.map(str::to_owned));
    let said = done.stdout + &done.stderr;
    if done.code == 0 {
        Ok(said)
    } else {
        Err(said.trim().to_owned())
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
