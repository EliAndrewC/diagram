// `measure crate-split build` and `report` (497 T26; 494 T16's `wrap.sh` and `run.sh`, 494 T40's and T41's `drive.sh`): a copy of
// the tree at one commit, built pass by pass, each workspace rustc's peak memory logged.
//
// - THE COPY is the tree at `<rev>` checked out into `<work>/src` through an index of its own, where that directory is not there yet;
//   the build runs in its `--workspace` directory with its own `.cargo/config.toml` and profile, its target in `<work>/target`.
// - THE PASSES, in order, each `cargo test --no-run` of the `--crates`: `warm` at `--warm-jobs` (3 by default), not compared; `clean1`
//   and `clean2` at `-j 1`, each with the crates' incremental directories removed and their library roots touched first; then for
//   each `--edit <label>=<path>`, `<label>1` and `<label>2` at `-j 1`, each after a real body edit of that file (451 T347's edit: a new
//   statement at the head of its first top-level function's body). A pass done is written to `<work>/done` and not run again.
// - THE PEAKS: cargo runs each workspace rustc under `<work>/wrap` (RUSTC_WORKSPACE_WRAPPER), GNU time appending the pass, the peak
//   resident memory in KiB, the wall seconds, the exit status and the command line to `<work>/rss.tsv`; each pass's wall and load go
//   to `<work>/runs.txt`. The report reads the crate, `lib` or `test` (or the crate type) from the command line.
// - THE SLOT AND THE TOKENS (499 T52): with `--root`, the live tree, each pass's cargo takes a build slot and the machine's compiler
//   tokens through that tree's `scripts/hooks/lib/build-slot.sh`, as every real cargo does since 497 T54, and writes its `build`
//   Phase line, named `crate-split`. The warm pass builds on the pool's jobserver; a `-j 1` pass keeps cargo's own `-j 1` under the
//   one token it holds, so the passes compared are built as before. WHY: run bare, its cargo `-j 3` beside the pool's 6 to 8
//   compilers made 11 at once (497 T69, seen live 2026-12-20T22:47:57Z and 22:50:53Z).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::{output, Refused};

// The wrapper cargo runs each workspace rustc under: GNU time, its one line a rustc appended to the log (494 T16's `wrap.sh`, the
// parsing it did moved to `row`).
pub const WRAP: &str = "#!/bin/sh\nexec /usr/bin/time -a -o \"$L7R_SPLIT_LOG\" -f \"$L7R_SPLIT_PASS\t%M\t%e\t%x\t%C\" \"$@\"\n";

// KiB in a GiB, the unit 494 T41's tables call GB.
// PROCESS: NONE
const KIB_PER_GIB: f64 = 1_048_576.0;

// The first top-level function's opening line of a file, `pub` or `pub(crate)` or neither (451 T347's edit, `run.sh`'s perl, which
// missed a function on the file's first line).
static FIRST_FN: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?m)(^(?:pub(?:\([a-z]+\))? )?fn [^;{]*\{\n)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// What a pass does before its build.
#[derive(Debug, PartialEq, Eq)]
pub enum Before {
    Nothing,
    Clean,
    Edit(String),
}

// One pass: its name, its `-j` and what it does first.
#[derive(Debug, PartialEq, Eq)]
pub struct Pass {
    pub name: String,
    pub jobs: u32,
    pub before: Before,
}

// The passes in their order, for the edits `<label>=<path>` named.
#[must_use]
pub fn passes(warm_jobs: u32, edits: &[(String, String)]) -> Vec<Pass> {
    let mut out = vec![Pass {
        name: "warm".to_owned(),
        jobs: warm_jobs,
        before: Before::Nothing,
    }];
    for name in ["clean1", "clean2"] {
        out.push(Pass {
            name: name.to_owned(),
            jobs: 1,
            before: Before::Clean,
        });
    }
    for (label, path) in edits {
        for n in 1..=2 {
            out.push(Pass {
                name: format!("{label}{n}"),
                jobs: 1,
                before: Before::Edit(path.clone()),
            });
        }
    }
    out
}

// The measurement's own flags and jobs alone: none a caller's build, a coverage run or make's jobserver set (the pool's jobserver is
// the slot library's, named after these are gone).
const STRIPPED: [&str; 6] = [
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTC_WRAPPER",
    "CARGO_MAKEFLAGS",
    "MAKEFLAGS",
    "MFLAGS",
];

// The build-slot library, under the live tree.
const SLOT_LIB: &str = "scripts/hooks/lib/build-slot.sh";

// A pass's cargo under a build slot and the token pool (497 T54's `rust-compiles.sh` and hookbench, the same steps): the library, the
// live tree, the pass and its jobs, then the cargo command. A `-j 1` pass's cargo is handed none of the pool's jobserver, and its
// broker is ended before it starts (its fifo removed, as `build_slot_drop` removes it, and waited on), so the pass holds its first
// token alone: a broker left running offers a byte every 275 ms that no `-j 1` cargo reads, a second token held meanwhile (501 T28,
// seen 2026-12-21 as a stand-in's count of 2 under a busy machine). `build_slot_drop` still reads its `.lent` and clears it. The Phase
// line's writer is the tools' good `l7r-gate` (`L7R_TOOL_PHASE_GATE` a test's).
pub const SLOTTED: &str = r#"lib=$1 root=$2 pass=$3 jobs=$4; shift 4
. "$lib" || exit 2
build_slot_cargo "$1"
HOME=$BUILD_SLOT_HOME build_slot_take "crate-split (pid $$): cargo test --no-run, pass $pass at -j $jobs" "" "$root" crate-split build
t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
if [ "$jobs" -le 1 ] && [ -n "${BUILD_SLOT_BROKER:-}" ]; then rm -f "$BUILD_SLOT_FIFO" "$BUILD_SLOT_FIFO.tick"; wait "$BUILD_SLOT_BROKER" 2>/dev/null; fi
if [ "$jobs" -gt 1 ]; then "$@"; else env -u CARGO_MAKEFLAGS -u MAKEFLAGS "$@"; fi; rc=$?
build_slot_drop
build_slot_phase "${L7R_TOOL_PHASE_GATE:-${L7R_TOOLS_DIR:-$BUILD_SLOT_HOME/.cache/l7r-tools}/good/l7r-gate}" "$root" "$t0" "$rc" crate-split "" "" build
exit "$rc"
"#;

// Where a build runs: the work directory, the cargo workspace in its copy, the cargo command, the packages built and the live tree
// whose build-slot library its passes run under (none: bare, as a test's build).
pub struct Work {
    pub dir: PathBuf,
    pub workspace: PathBuf,
    pub cargo: Vec<String>,
    pub crates: Vec<String>,
    pub root: Option<PathBuf>,
}

impl Work {
    fn cargo(&self) -> Command {
        let mut cmd = Command::new(&self.cargo[0]);
        cmd.args(&self.cargo[1..]).current_dir(&self.workspace);
        for var in STRIPPED {
            cmd.env_remove(var);
        }
        cmd
    }

    // A pass's build, with its pass's environment and no output named: under the live tree's slot library where there is one.
    #[must_use]
    pub fn pass(&self, pass: &Pass) -> Command {
        let mut words: Vec<String> = self.cargo[1..].to_vec();
        words.extend(["test", "--no-run", "-j", &pass.jobs.to_string()].map(str::to_owned));
        for name in &self.crates {
            words.extend(["-p".to_owned(), name.clone()]);
        }
        let lib = self.root.as_ref().map(|r| (r, r.join(SLOT_LIB)));
        let mut cmd = match lib.filter(|(_, lib)| lib.is_file()) {
            Some((root, lib)) => {
                let mut cmd = Command::new("bash");
                cmd.args(["-c", SLOTTED, "crate-split"])
                    .arg(lib)
                    .arg(root)
                    .args([pass.name.clone(), pass.jobs.to_string()])
                    .arg(&self.cargo[0]);
                cmd
            }
            None => Command::new(&self.cargo[0]),
        };
        cmd.args(words).current_dir(&self.workspace);
        for var in STRIPPED {
            cmd.env_remove(var);
        }
        cmd.env("CARGO_TARGET_DIR", self.dir.join("target"))
            .env("CARGO_TERM_COLOR", "never")
            .env("RUSTC_WORKSPACE_WRAPPER", self.dir.join("wrap"))
            .env("L7R_SPLIT_PASS", &pass.name)
            .env("L7R_SPLIT_LOG", self.dir.join("rss.tsv"));
        cmd
    }
}

// `done`, its error the refusal of the step named `what`.
fn failed<T, E: std::fmt::Display>(
    what: impl std::fmt::Display,
    done: Result<T, E>,
) -> Result<T, Refused> {
    match done {
        Ok(v) => Ok(v),
        Err(e) => Err(Refused::Failed(format!("{what}: {e}"))),
    }
}

// The library root of each package named, from `cargo metadata`.
fn library_roots(work: &Work) -> Result<Vec<(String, PathBuf)>, Refused> {
    let text = output(
        work.cargo()
            .args(["metadata", "--no-deps", "--format-version", "1"]),
    )?;
    let meta: Value = failed("cargo metadata", serde_json::from_str(&text))?;
    let packages = meta["packages"].as_array().cloned().unwrap_or_default();
    work.crates
        .iter()
        .map(|name| {
            packages
                .iter()
                .filter(|p| p["name"] == name.as_str())
                .flat_map(|p| p["targets"].as_array().cloned().unwrap_or_default())
                .find(|t| {
                    t["kind"]
                        .as_array()
                        .is_some_and(|k| k.iter().any(|k| k == "lib"))
                })
                .and_then(|t| t["src_path"].as_str().map(PathBuf::from))
                .map(|root| (name.replace('-', "_"), root))
                .ok_or_else(|| {
                    Refused::Usage(format!(
                        "no library package {name} in {}",
                        work.workspace.display()
                    ))
                })
        })
        .collect()
}

// A clean pass's first step: each crate's incremental directories removed, its library root touched.
fn clean(work: &Work, roots: &[(String, PathBuf)]) -> Result<(), Refused> {
    let incremental = work.dir.join("target/debug/incremental");
    for entry in std::fs::read_dir(&incremental)
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if roots
            .iter()
            .any(|(c, _)| name.starts_with(&format!("{c}-")))
        {
            failed(&name, std::fs::remove_dir_all(entry.path()))?;
        }
    }
    for (_, root) in roots {
        let touched = std::fs::File::options()
            .append(true)
            .open(root)
            .and_then(|f| f.set_modified(std::time::SystemTime::now()));
        failed(root.display(), touched)?;
    }
    Ok(())
}

// The text with its first top-level function's body opened by a new statement holding `stamp`, or none where it has no such function.
#[must_use]
pub fn edited(text: &str, stamp: u64) -> Option<String> {
    FIRST_FN.find(text).ok().flatten()?;
    let probe = format!("${{1}}    let _split_probe = std::hint::black_box({stamp}u64);\n");
    Some(FIRST_FN.replace(text, probe.as_str()).into_owned())
}

// An edit pass's first step: the body edit of `path`, under the workspace.
fn edit(work: &Work, path: &str) -> Result<(), Refused> {
    let file = work.workspace.join(path);
    let text = failed(file.display(), std::fs::read_to_string(&file))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
    let new = edited(&text, stamp)
        .ok_or_else(|| Refused::Usage(format!("{path} has no top-level fn to edit")))?;
    failed(file.display(), std::fs::write(&file, new))
}

// The first figure of `/proc/loadavg`.
fn load() -> String {
    std::fs::read_to_string("/proc/loadavg")
        .unwrap_or_default()
        .split_whitespace()
        .next()
        .unwrap_or("?")
        .to_owned()
}

// One pass run: its first step, its build logged to `build-<pass>.log`, its line appended to `runs.txt`; its line, or its log's tail.
fn run(work: &Work, pass: &Pass, roots: &[(String, PathBuf)]) -> Result<String, Refused> {
    match &pass.before {
        Before::Nothing => {}
        Before::Clean => clean(work, roots)?,
        Before::Edit(path) => edit(work, path)?,
    }
    let log = work.dir.join(format!("build-{}.log", pass.name));
    let file = failed(log.display(), std::fs::File::create(&log))?;
    let beside = failed(log.display(), file.try_clone())?;
    let mut cmd = work.pass(pass);
    cmd.stdout(Stdio::from(beside)).stderr(Stdio::from(file));
    let (l0, start) = (load(), std::time::Instant::now());
    let ok = cmd.status().is_ok_and(|s| s.success());
    let line = format!(
        "{} ok={ok} wall={:.1} load {l0}->{}",
        pass.name,
        start.elapsed().as_secs_f64(),
        load()
    );
    append(&work.dir.join("runs.txt"), &line)?;
    if ok {
        return Ok(line);
    }
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let tail: Vec<&str> = text.lines().rev().take(5).collect();
    Err(Refused::Failed(format!(
        "FAILED {line}\n{}",
        tail.into_iter().rev().collect::<Vec<_>>().join("\n")
    )))
}

// `line` appended to `file`.
fn append(file: &Path, line: &str) -> Result<(), Refused> {
    use std::io::Write as _;
    let written = std::fs::File::options()
        .create(true)
        .append(true)
        .open(file)
        .and_then(|mut f| writeln!(f, "{line}"));
    failed(file.display(), written)
}

// The copy of the tree at `rev` unpacked into `<work>/src`, where it is not there yet.
fn copy(repo: &Path, rev: &str, src: &Path) -> Result<(), Refused> {
    if src.is_dir() {
        return Ok(());
    }
    let what = format!("the copy of {rev}");
    let part = src.with_extension("part");
    let _ = std::fs::remove_dir_all(&part);
    failed(&what, std::fs::create_dir_all(&part))?;
    // its own index beside it, so the repository's index and working tree are never touched (an archive's symlinks refused tar's chmod)
    let index = src.with_extension("index");
    for step in [&["read-tree", rev][..], &["checkout-index", "-a", "-f"][..]] {
        let mut git = Command::new("git");
        git.arg("-C")
            .arg(repo)
            .arg("--work-tree")
            .arg(&part)
            .args(step)
            .env("GIT_INDEX_FILE", &index);
        output(&mut git).map_err(|e| Refused::Failed(format!("{what}: {e:?}")))?;
    }
    let _ = std::fs::remove_file(&index);
    failed(&what, std::fs::rename(&part, src))
}

// Every pass not done yet run in order, the copy and the wrapper made first; each pass's line, then the report.
fn build(work: &Work, repo: &Path, rev: &str, passes: &[Pass]) -> Result<String, Refused> {
    copy(repo, rev, &work.dir.join("src"))?;
    let wrap = work.dir.join("wrap");
    let made = std::fs::write(&wrap, WRAP).and_then(|()| {
        std::fs::set_permissions(&wrap, std::os::unix::fs::PermissionsExt::from_mode(0o755))
    });
    failed(wrap.display(), made)?;
    let roots = library_roots(work)?;
    let done_file = work.dir.join("done");
    let done: HashSet<String> = std::fs::read_to_string(&done_file)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    let mut out = String::new();
    for pass in passes.iter().filter(|p| !done.contains(&p.name)) {
        let _ = writeln!(out, "{}", run(work, pass, &roots)?);
        append(&done_file, &pass.name)?;
    }
    Ok(out + &read_report(&work.dir))
}

// `build --work --repo --rev --crates ... [--edit <label>=<path>]... [--workspace] [--toolchain] [--cargo] [--warm-jobs] [--root]`.
pub fn cli(args: &[String]) -> Result<String, Refused> {
    let specs = [
        Spec::value("--work"),
        Spec::value("--repo"),
        Spec::value("--rev"),
        Spec::list("--crates"),
        Spec::value("--edit"),
        Spec::value("--workspace"),
        Spec::value("--toolchain"),
        Spec::value("--cargo"),
        Spec::value("--warm-jobs"),
        Spec::value("--root"),
    ];
    let p = parse(args, &specs).map_err(Refused::Usage)?;
    let (dir, repo, rev) = (
        p.text("--work", ""),
        p.text("--repo", "."),
        p.text("--rev", ""),
    );
    if dir.is_empty() || rev.is_empty() || p.list("--crates").is_empty() {
        return Err(Refused::Usage(
            "build takes --work, --rev and --crates".to_owned(),
        ));
    }
    let edits = p
        .all("--edit")
        .into_iter()
        .map(|e| e.split_once('=').map(|(l, f)| (l.to_owned(), f.to_owned())))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| Refused::Usage("--edit takes <label>=<path>".to_owned()))?;
    let warm = p
        .text("--warm-jobs", "3")
        .parse()
        .map_err(|_| Refused::Usage("--warm-jobs takes a whole number".to_owned()))?;
    let mut cargo = vec![p.text("--cargo", "cargo").to_owned()];
    if p.has("--toolchain") {
        cargo.push(format!("+{}", p.text("--toolchain", "")));
    }
    let dir = std::path::absolute(dir).unwrap_or_default();
    let work = Work {
        workspace: dir.join("src").join(p.text("--workspace", "rust")),
        dir,
        cargo,
        crates: p.list("--crates").to_vec(),
        root: p
            .has("--root")
            .then_some(PathBuf::from(p.text("--root", ""))),
    };
    build(&work, Path::new(repo), rev, &passes(warm, &edits))
}

// A log line's pass, crate, kind and peak KiB; none for a rustc run that named no crate.
#[must_use]
pub fn row(line: &str) -> Option<(String, String, String, u64)> {
    let mut f = line.splitn(5, '\t');
    let (pass, kib, _secs, _status, command) =
        (f.next()?, f.next()?, f.next()?, f.next()?, f.next()?);
    let words: Vec<&str> = command.split_whitespace().collect();
    let after = |flag: &str| {
        words
            .iter()
            .position(|w| *w == flag)
            .and_then(|i| words.get(i + 1))
    };
    let name = after("--crate-name")?;
    let kind = if words.contains(&"--test") {
        "test"
    } else {
        after("--crate-type").copied().unwrap_or("lib")
    };
    Some((
        (*pass).to_owned(),
        (*name).to_owned(),
        kind.to_owned(),
        kib.parse().ok()?,
    ))
}

// The peaks in GiB, a crate and kind a row in the order first logged and a pass a column, then the passes' lines.
#[must_use]
pub fn report(rss: &str, runs: &str) -> String {
    let (mut rows, mut cols) = (Vec::new(), Vec::new());
    let mut peak: HashMap<(String, String, String), u64> = HashMap::new();
    for (pass, name, kind, kib) in rss.lines().filter_map(row) {
        if !rows.contains(&(name.clone(), kind.clone())) {
            rows.push((name.clone(), kind.clone()));
        }
        if !cols.contains(&pass) {
            cols.push(pass.clone());
        }
        let top = peak.entry((name, kind, pass)).or_default();
        *top = (*top).max(kib);
    }
    let mut out = format!(
        "| crate | kind | {} |\n|---|---|{}\n",
        cols.join(" | "),
        "---|".repeat(cols.len())
    );
    for (name, kind) in &rows {
        #[expect(clippy::cast_precision_loss, reason = "a peak in KiB, far under 2^52")]
        let cells: Vec<String> = cols
            .iter()
            .map(|c| {
                peak.get(&(name.clone(), kind.clone(), c.clone()))
                    .map_or("-".to_owned(), |k| {
                        format!("{:.2}", *k as f64 / KIB_PER_GIB)
                    })
            })
            .collect();
        let _ = writeln!(out, "| {name} | {kind} | {} |", cells.join(" | "));
    }
    out + "\npeak GiB of each rustc; the passes:\n" + runs
}

// The report of a work directory's logs.
fn read_report(dir: &Path) -> String {
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    report(&read("rss.tsv"), &read("runs.txt"))
}

// `report --work <dir>`.
pub fn report_cli(args: &[String]) -> Result<String, Refused> {
    let p = parse(args, &[Spec::value("--work")]).map_err(Refused::Usage)?;
    let dir = Path::new(p.text("--work", ""));
    if !dir.join("rss.tsv").is_file() {
        return Err(Refused::Usage(format!(
            "no rss.tsv in --work {}",
            dir.display()
        )));
    }
    Ok(read_report(dir))
}
