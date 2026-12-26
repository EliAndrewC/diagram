// `l7r-gate record check record|glossary` and `l7r-gate record check <name> --inputs <tree> ... [--code <file> ...] --
// <command ...>`: run a check, or replay its last PASS while nothing it reads has changed, since the record's build takes seconds. A pass
// is kept by the content of every file under the input trees (tracked by the index's blob id, changed or untracked by its bytes, the
// ignored left out), the code that checks, and the command; a FAILING run is never kept. Each run is one usage-log row, `memo_check` its
// tool, `passed` or `refused` - none for a run that ended in an error. `L7R_CACHE_OFF` set to anything but `0` or nothing runs the check
// and keeps nothing.
//
// The two presets are the Makefile's `CHECK=1` and the push's rows; each runs its check in this process (the record's build, the
// glossary's check). The general form runs its command as a child process.
//
// The kept file is `<git common dir>/l7r-cache/memo-<name>.json`, `{"key": ..., "out": ..., "err": ...}`. The code's part of the key is
// this program's path, inode, size and time, and the bytes of the `--code` files and of the project modules they import. The record's
// check keys today's UTC date too: its refusals read the date - a row's upload is pending for seven days - so a pass kept on one day
// could be replayed past a row's window, letting through a record the check now refuses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{said, Run};
use crate::{re, Error};

// The usage log's name for every run, which `scripts/tool-registry.json` lists: the row `l7r-gate log usage` would write, written in
// process. `check tool-signals` reads the name here.
pub const USAGE_LOG_TOOL: &str = "memo_check";
pub const USAGE: &str = "usage: l7r-gate record check record|glossary, or <name> --inputs <tree> ... [--code <file> ...] -- <command ...>\n";
// The input trees both presets read.
const PRESET_INPUTS: [&str; 2] = ["research", "l7r/diagram/interactive/assets"];

// What a call asks: a preset by its name, or the general form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Preset(String),
    General {
        name: String,
        inputs: Vec<String>,
        code: Vec<String>,
        command: Vec<String>,
    },
}

// The arguments read: a preset's name alone, or a name, `--inputs` (one or more), `--code`, `--` and a command; none for anything else.
#[must_use]
pub fn parse(args: &[String]) -> Option<Call> {
    if let [name] = args {
        if name == "record" || name == "glossary" {
            return Some(Call::Preset(name.clone()));
        }
    }
    let cut = args.iter().position(|a| a == "--")?;
    if args[0].starts_with("--") {
        return None;
    }
    let (mut inputs, mut code) = (Vec::new(), Vec::new());
    let mut current: Option<&str> = None;
    for a in &args[1..cut] {
        match a.as_str() {
            flag @ ("--inputs" | "--code") => current = Some(flag),
            _ if current? == "--inputs" => inputs.push(a.clone()),
            _ => code.push(a.clone()),
        }
    }
    let command = args[cut + 1..].to_vec();
    (!inputs.is_empty() && !command.is_empty()).then(|| Call::General {
        name: args[0].clone(),
        inputs,
        code,
        command,
    })
}

fn git_z(root: &Path, args: &[String]) -> Vec<String> {
    let out = l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args));
    out.ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split('\0')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn hash_file(path: &Path) -> String {
    std::fs::read(path).map_or_else(
        |_| "gone".to_owned(),
        |d| l7r_gate_core::codeid::git_blob_id(&d),
    )
}

// Every tracked file under the prefixes by its index blob id, a file the work tree changed and one git neither tracks nor ignores by its
// bytes' blob id ("gone" where it cannot be read).
#[must_use]
pub fn content_ids(root: &Path, prefixes: &[String]) -> BTreeMap<String, String> {
    // both names of what is in the map data's folder, since git sees a link at the old one once it has moved
    let asked = l7r_text::map_data::both(prefixes);
    let with = |head: &[&'static str]| -> Vec<String> {
        head.iter()
            .map(|h| (*h).to_owned())
            .chain(std::iter::once("--".to_owned()))
            .chain(asked.iter().cloned())
            .collect()
    };
    let mut ids = BTreeMap::new();
    for rec in git_z(root, &with(&["ls-files", "-s", "-z"])) {
        let (meta, path) = rec.split_once('\t').unwrap_or((rec.as_str(), ""));
        let parts: Vec<&str> = meta.split_whitespace().collect();
        if parts.len() == 3 && !path.is_empty() {
            ids.insert(path.to_owned(), parts[1].to_owned());
        }
    }
    let mut moved = git_z(root, &with(&["diff", "--name-only", "-z"]));
    let under: Vec<&str> = asked.iter().map(String::as_str).collect();
    moved.extend(l7r_base::untracked::under(root, &under));
    for path in moved {
        let id = hash_file(&root.join(&path));
        ids.insert(path, id);
    }
    ids
}

static IMPORT: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^[ \t]*import[ \t]+([^#\n]+)"));
static FROM: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^[ \t]*from[ \t]+([A-Za-z_][\w.]*)[ \t]+import[ \t]+(\([^)]*\)|[^#\n]+)")
});

// The names a Python module imports: each `import a.b`, and each `from m import x` as `m` and `m.x` (a relative import left out). Read
// from the text and not parsed: an import a docstring quotes is counted too, which only makes the key cover a file too many, but a name
// after a comment inside a parenthesized import is missed.
fn import_names(text: &str) -> Vec<String> {
    let text = text.replace("\\\n", " ");
    let alias = |a: &str| a.split_whitespace().next().unwrap_or("").to_owned();
    let mut out = Vec::new();
    for c in IMPORT.captures_iter(&text).map_while(Result::ok) {
        out.extend(c[1].split(',').map(alias).filter(|a| !a.is_empty()));
    }
    for c in FROM.captures_iter(&text).map_while(Result::ok) {
        let module = c[1].to_owned();
        let names: Vec<String> = c[2]
            .trim_matches(['(', ')'])
            .split(',')
            .map(alias)
            .filter(|a| !a.is_empty())
            .collect();
        out.push(module.clone());
        out.extend(names.iter().map(|n| format!("{module}.{n}")));
    }
    out
}

// `path` and every project file it imports, transitively - a name beside it, in one of the five folders below, named from its own, or
// under the repository by its dotted name; the standard library and installed packages resolve to nothing.
pub fn imported_files(path: &Path, repo: &Path, seen: &mut BTreeSet<PathBuf>) {
    let path = crate::resolve(path);
    if seen.contains(&path) || !path.is_file() {
        return;
    }
    seen.insert(path.clone());
    let parent = path.parent().unwrap_or(Path::new("/")).to_path_buf();
    let dirs: Vec<PathBuf> = std::iter::once(parent.clone())
        .chain(
            [
                "../hooks/lib",
                "../reviews",
                "../record",
                "../measure",
                "../gates",
            ]
            .iter()
            .map(|d| parent.join(d)),
        )
        .collect();
    let repo_real = crate::resolve(repo);
    for name in import_names(&crate::read(&path).unwrap_or_default()) {
        let parts: Vec<&str> = name.split('.').collect();
        let mut candidates: Vec<PathBuf> = if parts.len() == 1 {
            dirs.iter().map(|d| d.join(format!("{name}.py"))).collect()
        } else {
            Vec::new()
        };
        let nested: PathBuf = parts.iter().collect();
        candidates.push(repo.join(&nested).with_extension("py"));
        candidates.push(repo.join(&nested).join("__init__.py"));
        if let Some(c) = candidates
            .into_iter()
            .find(|c| c.is_file() && crate::resolve(c).starts_with(&repo_real))
        {
            imported_files(&c, repo, seen);
        }
    }
}

// The checking code's key: the program, and each `--code` file with the project modules it imports, by their bytes.
#[must_use]
pub fn code_key(repo: &Path, program: &str, code: &[PathBuf]) -> String {
    let mut files = BTreeSet::new();
    for c in code {
        imported_files(c, repo, &mut files);
    }
    let mut text = program.to_owned();
    for f in files {
        text.push('\x1f');
        text.push_str(&l7r_base::sha256::hex(
            &std::fs::read(&f).unwrap_or_default(),
        ));
    }
    text
}

// Whether `L7R_CACHE_OFF` is set to anything but empty or `0`.
#[must_use]
pub fn off() -> bool {
    off_of(std::env::var("L7R_CACHE_OFF").ok().as_deref())
}

// [`off`] for the variable's value `value`, none where it is unset.
#[must_use]
pub fn off_of(value: Option<&str>) -> bool {
    !matches!(value, None | Some("" | "0"))
}

// One check's kept pass: where it lives, none with the cache off or outside a repository, and its key.
pub struct Memo {
    path: Option<PathBuf>,
    key: String,
}

impl Memo {
    // The memo of the check `name` over `inputs`, its key also over `code` (the checking code's key) and `argv`.
    #[must_use]
    pub fn new(
        root: &Path,
        name: &str,
        inputs: &[String],
        code: &str,
        argv: &[String],
        off: bool,
    ) -> Self {
        let ids = content_ids(root, inputs);
        let mut parts: Vec<String> = vec![name.to_owned()];
        parts.extend(argv.iter().cloned());
        parts.push(code.to_owned());
        parts.extend(ids.iter().map(|(p, i)| format!("{p}\x1e{i}")));
        let path = if off {
            None
        } else {
            l7r_base::usage::common(root)
                .map(|d| d.join("l7r-cache").join(format!("memo-{name}.json")))
        };
        Self {
            path,
            key: l7r_base::sha256::hex(parts.join("\x1f").as_bytes()),
        }
    }

    // The kept (stdout, stderr), while the key holds.
    #[must_use]
    pub fn hit(&self) -> Option<(String, String)> {
        let kept: Value =
            serde_json::from_str(&std::fs::read_to_string(self.path.as_ref()?).ok()?).ok()?;
        let text = |k: &str| {
            kept.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        (kept.get("key").and_then(Value::as_str) == Some(self.key.as_str()))
            .then(|| (text("out"), text("err")))
    }

    // Keep a pass, written whole. A file that cannot be written is ignored: the check has passed all the same, and is only run again.
    pub fn keep(&self, out: &str, err: &str) {
        let Some(path) = &self.path else { return };
        let row = l7r_text::pyjson::dumps(
            &json!({"key": self.key, "out": out, "err": err}),
            None,
            true,
        );
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(path))
            .and_then(|()| std::fs::write(&tmp, row))
            .and_then(|()| std::fs::rename(&tmp, path));
    }

    // The check: the kept pass replayed, or `check` run and its pass kept.
    //
    // # Errors
    // `check`'s.
    pub fn run(&self, check: impl FnOnce() -> Run) -> Run {
        if let Some((out, err)) = self.hit() {
            return Ok(said(out, err, 0));
        }
        let ran = check()?;
        if ran.code == 0 {
            self.keep(&ran.stdout, &ran.stderr);
        }
        Ok(ran)
    }
}

// `text` with `\r\n` and a lone `\r` read as `\n`.
fn universal(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

// The command run from `root`; one a signal ended has the signal's number, negated, for its code.
//
// # Errors
// A command that cannot start, or output that is not UTF-8.
pub fn command(root: &Path, argv: &[String]) -> Run {
    let done = Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(root)
        .output()
        .map_err(|e| Error::new("FileNotFoundError", format!("{e}: '{}'", argv[0])))?;
    let text = |b: Vec<u8>| {
        String::from_utf8(b).map_err(|e| Error::new("UnicodeDecodeError", e.to_string()))
    };
    let (out, err) = (text(done.stdout)?, text(done.stderr)?);
    let code = done.status.code().unwrap_or_else(|| {
        -std::os::unix::process::ExitStatusExt::signal(&done.status).unwrap_or(1)
    });
    Ok(said(universal(&out), universal(&err), code))
}

// A preset's check, its pass kept by its inputs, this program and (the record's) today's date.
//
// # Errors
// The check's.
pub fn preset(name: &str, root: &Path, program: &str, today: &str) -> Run {
    let inputs: Vec<String> = PRESET_INPUTS.iter().map(|s| (*s).to_owned()).collect();
    let (module, check): (&str, fn(&Path) -> Run) = if name == "record" {
        ("record_asset", super::site::check)
    } else {
        ("glossary_asset", super::glossary::check)
    };
    let argv: Vec<String> = [
        "python3",
        "-m",
        &format!("l7r.diagram.tools.{module}"),
        "--check",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let code = if name == "record" {
        format!("{program}\x1f{today}")
    } else {
        program.to_owned()
    };
    Memo::new(root, name, &inputs, &code, &argv, off()).run(|| check(root))
}

// The general form's run: the kept pass replayed, or the command run and its pass kept.
//
// # Errors
// [`command`]'s.
pub fn general(root: &Path, memo: &Memo, words: &[String]) -> Run {
    memo.run(|| command(root, words))
}

// `record check ...` over the repository `root`, `program` this program's id, `today` the UTC date: the call run and its run recorded
// in the usage log.
//
// # Errors
// The check's or the command's; a run that ends in an error is not recorded.
pub fn cli(args: &[String], root: &Path, program: &str, today: &str) -> Run {
    let ran = match parse(args) {
        None => Ok(said("", USAGE, 2)),
        Some(Call::Preset(name)) => preset(&name, root, program, today),
        Some(Call::General {
            name,
            inputs,
            code,
            command: words,
        }) => {
            let files: Vec<PathBuf> = code.iter().map(|c| root.join(c)).collect();
            let memo = Memo::new(
                root,
                &name,
                &inputs,
                &code_key(root, program, &files),
                &words,
                off(),
            );
            general(root, &memo, &words)
        }
    };
    if let Ok(r) = &ran {
        l7r_base::usage::record(
            root,
            USAGE_LOG_TOOL,
            "check",
            l7r_base::usage::exited(r.code),
        );
    }
    ran
}

#[cfg(test)]
mod tests;
