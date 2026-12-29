// WHICH CRATES A COMPILE COMPILED, AND WHY EACH: the `units` of a `build`, `check`, `cover-build` or `lint` line, and of a tool build's
// (`tool-build`, S1750), whose writer is `measure event-log phase`. A line's `compiled` is a count alone and `rebuilt` names alone, so a day's minutes could not be laid to a lost build, to other features, to a file's time or to an edit
// (S1590).
//
// Each unit holds:
// - `crate`, `kind`: the package, and what of it was built (`lib`, `test-lib`, `bin`, as cargo names the unit's files);
// - `secs`: from the time cargo wrote as it began the unit to the time it wrote its fingerprint. Units run beside one another, so they
//   sum to more than the line's span;
// - `served`: true where the shared compiler cache had the crate and nothing was compiled ([`SERVED`]); left out of any other. Its `secs` are
//   those of the asking, and `compiled` counts it, since cargo did not find it fresh;
// - `profile`, `features`: as cargo's message says them;
// - `content`: a workspace crate's own files' digest, so that a crate compiled twice with one content is found by its rows alone;
// - `unit`: cargo's hash of the unit, by which a build made before, and gone since, is known from one never made;
// - `why`: cargo's own reason (`file <path>`, `dep <crate>`, a setting's name), or, where it found no build under that hash, `none`
//   and what stands beside it: `none: features` is a build of the same thing with other features, `none: same` one whose own settings
//   are the same and a dependency's not, `none` alone no other build at all.
// A crate a red compile left unbuilt has its `why` and `"made": false`, with no time.
//
// HOW: cargo tells its reasons only in its log ([`ASK`]), on stderr. [`taken`] takes those lines out, so that a red build reads in
// cargo's own words, and adds each reason to stdout as a line of JSON beside cargo's messages, whose readers pass by a `reason` they do
// not know. The shell launchers of the tool builds put the log's lines after cargo's messages in one file instead (`cargo_log_apart` in
// `scripts/hooks/lib/build-slot.sh`), which [`of_file`] reads. A cargo that words its log otherwise gives no `why`, and nothing else changes.
// PROCESS: GATE_TIME_ATTRIBUTED.units_named

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_base::sha256;
use serde_json::{json, Value};

#[cfg(test)]
mod tests;

// The variable, and its value, by which cargo says why it compiles a unit. Cargo counts neither as a change.
pub const ASK: (&str, &str) = ("CARGO_LOG", "cargo::core::compiler::fingerprint=info");
// The mark in a unit's fingerprint directory that says the shared cache served it: the compiler's wrapper (`rustc`'s `shared.rs`) leaves it
// there before it asks the cache, and the compiler takes it away.
pub const SERVED: &str = "karo-served";
// The module every line of that log names.
const LOG: &str = " cargo::core::compiler::fingerprint: ";
// The `reason` of the lines added to stdout.
const REASON: &str = "karo-why";

// Asks cargo for its reasons where a call reads cargo's messages: a run that starts tests is not asked, since they inherit the variable.
pub fn ask(args: &[String], env: &mut BTreeMap<String, String>) {
    if args.iter().any(|a| a.starts_with("--message-format=json")) {
        env.insert(ASK.0.to_owned(), ASK.1.to_owned());
    }
}

// A run's stdout and stderr, cargo's log lines taken out of its stderr and its reasons added to its stdout.
pub fn taken(mut stdout: String, stderr: &str) -> (String, String) {
    let (mut kept, mut said) = (String::new(), String::new());
    let mut of: Option<(String, String, bool)> = None;
    // an error's causes follow its line, with no mark of the log's own
    let mut causes = false;
    for line in stderr.split_inclusive('\n') {
        if let Some((head, words)) = line.split_once(LOG) {
            causes = words.trim_start().starts_with("err: ");
            if let Some(unit) = unit_of(head, words) {
                of = Some(unit);
            } else if let Some((why, (package, target, test))) =
                reason(words.trim()).and_then(|w| Some((w, of.take()?)))
            {
                let v = json!({"reason": REASON, "package": package, "target": target, "test": test, "why": why});
                said.push_str(&format!("{v}\n"));
            }
        } else if causes && (line == "\n" || line == "Caused by:\n" || line.starts_with("    ")) {
        } else {
            causes = false;
            kept.push_str(line);
        }
    }
    if !said.is_empty() && !stdout.is_empty() && !stdout.ends_with('\n') {
        stdout.push('\n');
    }
    stdout.push_str(&said);
    (stdout, kept)
}

// The units of a file that holds cargo's messages and, among them, the lines of its log.
pub fn of_file(text: &str) -> Vec<Value> {
    let (messages, log): (Vec<&str>, Vec<&str>) = text
        .split_inclusive('\n')
        .partition(|line| line.starts_with('{'));
    units(&taken(messages.concat(), &log.concat()).0)
}

// The unit a line opens a reason for: its package, its target and whether it is a test build. A build script's run is no compile.
fn unit_of(head: &str, words: &str) -> Option<(String, String, bool)> {
    let unit = words
        .strip_prefix("fingerprint dirty for ")
        .or_else(|| words.strip_prefix("fingerprint error for "))?;
    let package = unit.split(' ').next()?.to_owned();
    let mode = unit.split_once(")/")?.1.split("/TargetInner").next()?;
    let target = head.rsplit_once(" target=\"")?.1.split('"').next()?;
    let test = mode == "Test" || mode.contains("test: true");
    (mode != "RunCustomBuild").then(|| (package, target.to_owned(), test))
}

// A reason in few words: a file by its path, a dependency by its name, an earlier build not found as `none`, anything else as cargo
// names it. None for a line that is no reason.
fn reason(words: &str) -> Option<String> {
    if words.starts_with("err: ") {
        return Some("none".to_owned());
    }
    let mut words = words.strip_prefix("dirty: ")?;
    for outer in ["FsStatusOutdated(", "StaleItem("] {
        words = words.strip_prefix(outer).unwrap_or(words);
    }
    let after = |mark: &str| Some(words.split_once(mark)?.1.split('"').next()?.to_owned());
    let name = words.split([' ', '(', '{']).next().unwrap_or_default();
    let said = match name {
        "StaleDepFingerprint" | "StaleDependency" => after("name: \"").map(|d| format!("dep {d}")),
        "ChangedFile" => after("stale: \"").map(|f| format!("file {f}")),
        "MissingFile" => after("(\"").map(|f| format!("gone {f}")),
        _ => None,
    };
    Some(said.unwrap_or_else(|| name.to_owned()))
}

// The units a compile's `stdout` says cargo built afresh, then those its log gave a reason for and that were not built.
pub fn units(stdout: &str) -> Vec<Value> {
    let lines: Vec<Value> = stdout
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    // two builds of one target in one call are one key here, their reasons given in the log's order
    let mut whys: Vec<&Value> = lines.iter().filter(|v| v["reason"] == REASON).collect();
    let mut out: Vec<Value> = lines
        .iter()
        .filter(|v| v["reason"] == "compiler-artifact" && v["fresh"] == Value::Bool(false))
        .map(|v| {
            let package = package(v);
            let at = whys.iter().position(|w| {
                w["package"] == *package
                    && w["target"] == v["target"]["name"]
                    && w["test"] == v["profile"]["test"]
            });
            built(v, &package, at.map(|i| whys.remove(i)))
        })
        .collect();
    out.extend(whys.iter().map(|w| {
        let kind = if w["test"] == true { "test" } else { "" };
        json!({"crate": w["package"], "kind": kind, "why": w["why"], "made": false})
    }));
    out
}

// An artifact's package: the name in its id, or the last part of its path where the id leaves out a name that is the same.
fn package(v: &Value) -> String {
    let id = v["package_id"].as_str().unwrap_or_default();
    let (path, name) = id.rsplit_once('#').unwrap_or(("", id));
    let own = name.split_once('@').map_or(path, |(n, _)| n);
    own.rsplit('/').next().unwrap_or(own).to_owned()
}

// One unit built, from cargo's message on it and the reason given for it.
fn built(v: &Value, package: &str, why: Option<&Value>) -> Value {
    let mut unit = json!({
        "crate": package,
        "kind": v["target"]["kind"][0],
        "profile": format!("opt {}", v["profile"]["opt_level"].as_str().unwrap_or("?")),
        "features": v["features"],
    });
    let mut said = why.and_then(|w| w["why"].as_str()).map(str::to_owned);
    if let Some(print) = Print::of(v, package) {
        unit["kind"] = json!(print.kind);
        unit["unit"] = json!(print.hash);
        if let Some(secs) = print.secs() {
            unit["secs"] = json!(secs);
        }
        if print.served() {
            unit["served"] = json!(true);
        }
        if said.as_deref() == Some("none") {
            said = Some(print.beside());
        }
    }
    if let Some(said) = said {
        unit["why"] = json!(said);
    }
    // an outside crate's files are cargo's own and do not change
    let own = v["package_id"].as_str().unwrap_or_default();
    let dir = v["manifest_path"].as_str().map(Path::new);
    if let Some(dir) = dir
        .and_then(Path::parent)
        .filter(|_| own.starts_with("path+"))
    {
        let mut text = String::new();
        digest(dir, dir, &mut text);
        unit["content"] = json!(sha256::hex(text.as_bytes())[..12]);
    }
    unit
}

// Each file of the crate at `dir` and its digest, a crate that stands inside it left out.
fn digest(top: &Path, dir: &Path, out: &mut String) {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .collect();
    found.sort();
    for path in found {
        if !path.is_dir() {
            let id = sha256::hex(&std::fs::read(&path).unwrap_or_default());
            let name = path.strip_prefix(top).unwrap_or(&path).display();
            out.push_str(&format!("{id} {name}\n"));
        } else if !path.join("Cargo.toml").exists() && !path.ends_with("target") {
            digest(top, &path, out);
        }
    }
}

// A unit's fingerprint: its directory, its hash, and its kind as cargo names the files there.
struct Print {
    dir: PathBuf,
    hash: String,
    kind: String,
}

impl Print {
    // The fingerprint of the unit a message names. A program's file bears no hash where cargo put it for use, so the package's newest
    // fingerprint of that kind is its.
    fn of(v: &Value, package: &str) -> Option<Self> {
        let file = Path::new(v["filenames"][0].as_str()?);
        let name = v["target"]["name"].as_str()?;
        let stem = file.file_stem()?.to_str()?;
        let test = if v["profile"]["test"] == true {
            "test-"
        } else {
            ""
        };
        let hashed = |s: &str| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit());
        let given = [stem, file.parent()?.file_name()?.to_str()?]
            .into_iter()
            .filter_map(|s| Some(s.rsplit_once('-')?.1.to_owned()))
            .find(|h| hashed(h));
        let prints = file
            .ancestors()
            .map(|a| a.join(".fingerprint"))
            .find(|p| p.is_dir())?;
        if let Some(hash) = given {
            let dir = prints.join(format!("{package}-{hash}"));
            let kind = kind(&dir)?;
            return Some(Self { dir, hash, kind });
        }
        let kind = format!("{test}bin-{name}");
        let (_, dir) = same(&prints, package, &kind)
            .filter_map(|d| Some((time(&d.join(&kind))?, d)))
            .max()?;
        let hash = dir.to_str()?.rsplit_once('-')?.1.to_owned();
        Some(Self { dir, hash, kind })
    }

    // How long the unit took; none where a file is gone.
    fn secs(&self) -> Option<f64> {
        let at = |name: &str| -> Option<SystemTime> { time(&self.dir.join(name)) };
        let took = at(&self.kind)?.duration_since(at("invoked.timestamp")?);
        Some((took.ok()?.as_secs_f64() * 100.0).round() / 100.0)
    }

    // Whether the cache served it: its mark was left since cargo began the unit. An older one is of a build before, since a build that goes
    // without the wrapper takes none away.
    fn served(&self) -> bool {
        let at = |name: &str| time(&self.dir.join(name));
        let mark = at(SERVED).zip(at("invoked.timestamp"));
        mark.is_some_and(|(mark, begun)| mark >= begun)
    }

    // What the builds of the same thing that stand beside this one were given otherwise: the fewest settings any of them differs by.
    fn beside(&self) -> String {
        let read = |dir: &Path| -> Option<Value> {
            let text = std::fs::read_to_string(dir.join(format!("{}.json", self.kind))).ok()?;
            serde_json::from_str(&text).ok()
        };
        let parts = |dir: &Path| dir.to_str()?.rsplit_once('-').map(|(p, _)| p.to_owned());
        let package = parts(&self.dir)
            .and_then(|p| Some(p.rsplit('/').next()?.to_owned()))
            .unwrap_or_default();
        let (Some(own), Some(prints)) = (read(&self.dir), self.dir.parent()) else {
            return "none".to_owned();
        };
        let differs = |other: &Value| -> Vec<&str> {
            ["features", "profile", "rustflags", "rustc", "compile_kind"]
                .into_iter()
                .filter(|k| own[k] != other[k])
                .collect()
        };
        same(prints, &package, &self.kind)
            .filter(|d| *d != self.dir)
            .filter_map(|d| Some(differs(&read(&d)?)))
            .min_by_key(Vec::len)
            .map_or_else(
                || "none".to_owned(),
                |d| match d.as_slice() {
                    [] => "none: same".to_owned(),
                    d => format!("none: {}", d.join(", ")),
                },
            )
    }
}

// The kind of a fingerprint's directory: the one name there that has a `.json` beside it.
fn kind(dir: &Path) -> Option<String> {
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let name = e.file_name().into_string().ok()?;
        name.strip_suffix(".json").map(str::to_owned)
    })
}

// The fingerprints of `package` that are of `kind`.
fn same<'a>(prints: &Path, package: &'a str, kind: &'a str) -> impl Iterator<Item = PathBuf> + 'a {
    std::fs::read_dir(prints)
        .into_iter()
        .flatten()
        .flatten()
        .filter(move |e| {
            let name = e.file_name().into_string().unwrap_or_default();
            name.rsplit_once('-').is_some_and(|(p, _)| p == package)
        })
        .map(|e| e.path())
        .filter(move |d| d.join(format!("{kind}.json")).is_file())
}

fn time(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}
