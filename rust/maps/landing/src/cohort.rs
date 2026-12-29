// The landing cohort: 48 seeds rolled when engine work lands, and a failure rate over fresh seeds.
//
// The cohort is the hamlet generator's strongest test bed, and a smaller one is not enough: dozens of ten-seed cohorts passed where
// a run of 48 then failed on four seeds. So the gated push requires a landing record rolled on exactly the engine it lands, refuses
// a fixed or pinned seed that regressed against main, and prints the fresh block's failure rate, never refusing on it. At the port
// switch's `rust-only` all of this is a note and refuses nothing ([`check`]).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::delta;
pub use karo_gate_core::cohort::*;

pub mod known;
pub mod room;
pub mod seeds;

// The name its runs are recorded under in the `usage_log`.
pub const USAGE_LOG_TOOL: &str = "cohort_gate";
// What a refusal over the Rust stage gate's record says in place of a command to run: nothing writes that record any more, so the
// message names what judges a Rust stage instead.
const RUST_NOW: &str = "nothing writes a Rust stage gate record now; a Rust stage is held to its work budget (`make work-budget`) and to `make done`";
const COMMAND: &str = "make cohort-landing";
// The landing cohort's size, fixed and fresh alike: the number the GM approved (feature 386).
// PROCESS: NO_KNOWN_REGRESSION_LANDS.cohort_required
const SEEDS: usize = 48;
const REFUSING: [&str; 3] = [" NEWLY FAILING", " WORSENED", " NO BASELINE"];

// The paths whose bytes unchanged mean the same engine at once, the frozen maps in [`FROZEN`] apart.
pub const ENGINE_PATHS: [&str; 2] = ["map-data", "pool"];
// The frozen maps' folder inside the pool: no engine draws them.
const FROZEN: &str = "pool/legacy/";

// The files the landing counts as engine code, [`is_landing_engine`]'s paths. Not all of them are code. A live pool `.svg` and
// `.notes.md` are here so that a landing that changes one is prepared for the gated push it goes through; the pool sweep reads the
// notes. The building types' declaration is here because every compound is drawn from it.
static ENGINE: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^(map-data/.*\.py|map-data/(?:.*/)?buildings/types\.json|pool/(?!legacy/).*\.(?:gen\.py|json|svg|notes\.md)|rust/.*\.rs|rust/(?:.*/)?Cargo\.(?:toml|lock))$")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// Whether the landing counts `path` as engine code. The counter-only test here and `karo-gate land`'s engine delta read the one
// pattern.
#[must_use]
pub fn is_landing_engine(path: &str) -> bool {
    ENGINE.is_match(path).unwrap_or(false)
}

// A repository, and what git has already said of it. Each commit's engine key, each reference's commit and each pair's changed
// files is asked of git once a run, because several records name the same few commits and each question is a git process. A run
// reads the repository and changes nothing in it, so no answer can go stale under it.
pub struct Repo<'a> {
    pub root: &'a Path,
    keys: RefCell<HashMap<String, String>>,
    commits: RefCell<HashMap<String, String>>,
    main: OnceCell<&'static str>,
    changed: RefCell<HashMap<(String, String), Option<String>>>,
    counters: RefCell<HashMap<(String, String), bool>>,
}

// Each of `specs` (`<commit>:<path>`) as git holds it, all read from one git process; a spec git cannot name is empty.
fn blobs(root: &Path, specs: &[String]) -> Vec<Vec<u8>> {
    let input = specs.join("\n") + "\n";
    let mut ask = Command::new("git");
    ask.arg("-C").arg(root).args(["cat-file", "--batch"]);
    let out = karo_os::spawn::fed(&mut ask, input)
        .map(|o| o.stdout)
        .unwrap_or_default();
    let mut rest = out.as_slice();
    specs
        .iter()
        .map(|_| {
            // `<id> <type> <size>`, the bytes and a newline; `<spec> missing` alone where git names nothing
            let end = rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len());
            let header = String::from_utf8_lossy(&rest[..end]).into_owned();
            rest = rest.get(end + 1..).unwrap_or_default();
            let size = header
                .split(' ')
                .nth(2)
                .and_then(|n| n.parse::<usize>().ok());
            size.map_or_else(Vec::new, |size| {
                let body = rest.get(..size).unwrap_or_default().to_vec();
                rest = rest.get(size + 1..).unwrap_or_default();
                body
            })
        })
        .collect()
}

pub fn seeds_of(rec: &Value) -> &[Value] {
    rec["seeds"].as_array().map_or(&[], Vec::as_slice)
}

fn is_pinned(seed: i64) -> bool {
    (901..907).contains(&seed)
}

impl<'a> Repo<'a> {
    #[must_use]
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            keys: RefCell::new(HashMap::new()),
            commits: RefCell::new(HashMap::new()),
            main: OnceCell::new(),
            changed: RefCell::new(HashMap::new()),
            counters: RefCell::new(HashMap::new()),
        }
    }

    // The engine key of `reference`, or of the working tree for `None`; empty for a reference that does not resolve.
    pub fn engine_key(&self, reference: Option<&str>) -> String {
        let Some(reference) = reference else {
            return delta::engine_key_worktree(self.root).unwrap_or_default();
        };
        let sha = self.commit_of(reference);
        if sha.is_empty() {
            return String::new();
        }
        if let Some(key) = self.keys.borrow().get(&sha) {
            return key.clone();
        }
        let key = delta::engine_key(self.root, &sha).unwrap_or_default();
        self.keys.borrow_mut().insert(sha, key.clone());
        key
    }

    // Asks git for the commits `references` name, all in one process, and keeps each for [`Self::commit_of`]. Git answers `<id>
    // commit <size>` where the reference names a commit, else `<reference> missing` or `ambiguous`, which is kept as naming none.
    fn resolve(&self, references: &[String]) {
        let todo: Vec<&String> = references
            .iter()
            .filter(|r| !r.contains('\n') && !self.commits.borrow().contains_key(*r))
            .collect();
        if todo.is_empty() {
            return;
        }
        let input = todo
            .iter()
            .map(|r| format!("{r}^{{commit}}"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let mut ask = Command::new("git");
        ask.arg("-C").arg(self.root);
        // the format git gives by default, less the size, which is not read
        ask.args(["cat-file", "--batch-check=%(objectname) %(objecttype)"]);
        let out = karo_os::spawn::fed(&mut ask, input)
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let mut lines = out.lines();
        for r in todo {
            let line = lines.next().unwrap_or_default();
            let mut words = line.split(' ');
            let (id, kind) = (words.next().unwrap_or_default(), words.next());
            let sha = if kind == Some("commit") { id } else { "" };
            self.commits.borrow_mut().insert(r.clone(), sha.to_owned());
        }
    }

    // The commit `reference` names, empty where it names none.
    fn commit_of(&self, reference: &str) -> String {
        if let Some(sha) = self.commits.borrow().get(reference) {
            return sha.clone();
        }
        let (_, out) = git(
            self.root,
            &[
                "rev-parse",
                "-q",
                "--verify",
                &format!("{reference}^{{commit}}"),
            ],
        );
        let sha = out.trim().to_owned();
        self.commits
            .borrow_mut()
            .insert(reference.to_owned(), sha.clone());
        sha
    }

    // `git diff --name-status --no-renames a b`'s rows, `None` where git cannot compare the two. Asked once a pair, because the
    // comparison of the engine paths' bytes and the counter-only test both read it.
    fn changed(&self, a: &str, b: &str) -> Option<String> {
        let pair = (a.to_owned(), b.to_owned());
        if let Some(rows) = self.changed.borrow().get(&pair) {
            return rows.clone();
        }
        let (ok, out) = git(self.root, &["diff", "--name-status", "--no-renames", a, b]);
        let rows = ok.then_some(out);
        self.changed.borrow_mut().insert(pair, rows.clone());
        rows
    }

    // The same bytes on the engine paths, or the same engine key.
    fn same_by_key(&self, a: &str, b: &str) -> bool {
        // no changed file at or under an engine path (a name git quotes opens with `"`)
        let same = self.changed(a, b).is_some_and(|rows| {
            !rows
                .lines()
                .filter_map(|l| l.split_once('\t'))
                .any(|(_, p)| {
                    let p = p.strip_prefix('"').unwrap_or(p);
                    !p.starts_with(FROZEN)
                        && ENGINE_PATHS
                            .iter()
                            .any(|e| p == *e || p.starts_with(&format!("{e}/")))
                })
        });
        if same {
            return true;
        }
        let first = self.engine_key(Some(a));
        !first.is_empty() && first == self.engine_key(Some(b))
    }

    // Whether the two commits carry the same engine. Identical bytes answer at once, then the keys, then a counter-only difference.
    pub fn same_key(&self, a: &str, b: &str) -> bool {
        self.same_by_key(a, b) || self.counter_only(a, b)
    }

    // Was `commit` rolled on the engine of the branch work is compared with (`karo_gate_core::delta_base`), main's at a landing?
    pub fn same_engine(&self, commit: &str) -> bool {
        self.same_key(commit, self.main_ref())
    }

    fn main_ref(&self) -> &'static str {
        self.main.get_or_init(|| {
            let against = karo_gate_core::delta_base::against(self.root);
            if git(self.root, &["rev-parse", "-q", "--verify", against]).0 {
                against
            } else {
                "main"
            }
        })
    }

    // The engine files `a` and `b` differ in, where each is a modification; `None` where one is not, where none differs, or where git
    // cannot compare the two: not counter-only.
    fn counter_rows(&self, a: &str, b: &str) -> Option<Vec<String>> {
        let out = self.changed(a, b)?;
        let rows: Vec<(&str, &str)> = out
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(_, p)| ENGINE.is_match(p).unwrap_or(false))
            .collect();
        if rows.is_empty() || rows.iter().any(|(status, _)| *status != "M") {
            return None;
        }
        Some(rows.iter().map(|(_, p)| (*p).to_owned()).collect())
    }

    // Answers every commit pair a run will ask, every version of every file read from one git process.
    pub fn prime(&self, asks: &[(String, String)]) {
        let mut open: Vec<((String, String), Vec<String>)> = Vec::new();
        for ask in asks {
            if self.counters.borrow().contains_key(ask) || open.iter().any(|(t, _)| t == ask) {
                continue;
            }
            match self.counter_rows(&ask.0, &ask.1) {
                None => {
                    self.counters.borrow_mut().insert(ask.clone(), false);
                }
                Some(paths) => open.push((ask.clone(), paths)),
            }
        }
        let specs: Vec<String> = open
            .iter()
            .flat_map(|((a, b), paths)| {
                paths
                    .iter()
                    .flat_map(move |p| [format!("{a}:{p}"), format!("{b}:{p}")])
            })
            .collect();
        let mut read = if specs.is_empty() {
            Vec::new()
        } else {
            blobs(self.root, &specs)
        }
        .into_iter();
        // a pair is counter-only where every engine file it modifies is the same bytes on both sides, as after a change of mode
        // alone. The name promises more: a file whose counter blocks alone changed differs in its bytes, and so is not counter-only
        for (ask, paths) in open {
            // every file's two versions are read, with no stop at the first that differs, so that the next pair starts at its own
            let sides: Vec<bool> = paths.iter().map(|_| read.next() == read.next()).collect();
            let same = sides.iter().all(|one| *one);
            self.counters.borrow_mut().insert(ask, same);
        }
    }

    // Asks at once every pair the records can ask and that the bytes and keys do not settle: each commit against main, and against
    // HEAD only where its record can be the landing record. A record that names no commit, or was rolled over an uncommitted engine
    // diff, is not asked.
    fn prime_records(&self, recs: &[Value]) {
        let main = self.main_ref();
        let usable: Vec<&Value> = recs
            .iter()
            .filter(|r| truthy(&r["commit"]) && !truthy(&r["engine_diff"]))
            .collect();
        let mut named: Vec<String> = usable.iter().map(|r| text(r, "commit")).collect();
        named.extend([main.to_owned(), "HEAD".to_owned()]);
        self.resolve(&named);
        let mut seen = std::collections::BTreeSet::new();
        let mut asks = Vec::new();
        for r in usable {
            let commit = text(r, "commit");
            if seen.insert((commit.clone(), main)) && !self.same_by_key(&commit, main) {
                asks.push((commit.clone(), main.to_owned()));
            }
            if landing_shaped(r, false)
                && seen.insert((commit.clone(), "HEAD"))
                && !self.same_by_key(&commit, "HEAD")
            {
                asks.push((commit, "HEAD".to_owned()));
            }
        }
        self.prime(&asks);
    }

    // Whether every engine file that differs is a modification with the same bytes on both sides. Where no engine file differs the
    // answer is no.
    pub fn counter_only(&self, a: &str, b: &str) -> bool {
        let ask = (a.to_owned(), b.to_owned());
        self.prime(std::slice::from_ref(&ask));
        self.counters.borrow().get(&ask).copied().unwrap_or(false)
    }

    fn on_engine(&self, rec: &Value) -> bool {
        let commit = text(rec, "commit");
        rec.get("commit").is_some_and(truthy)
            && !self.commit_of(&commit).is_empty()
            && self.same_key(&commit, "HEAD")
    }
}

// Every cohort record, oldest first; a record that does not parse is skipped.
#[must_use]
pub fn records(root: &Path) -> Vec<Value> {
    let mut names: Vec<_> = std::fs::read_dir(karo_records::records::log_dir(
        root,
        karo_records::records::COHORT,
    ))
    .into_iter()
    .flatten()
    .flatten()
    .map(|e| e.path())
    .filter(|p| {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        name.starts_with(|c: char| c.is_ascii_digit()) && crate::checks::has_ext(&name, "json")
    })
    .collect();
    names.sort();
    names
        .iter()
        .filter_map(|p| serde_json::from_str(&std::fs::read_to_string(p).unwrap_or_default()).ok())
        .collect()
}

fn fixed(rec: &Value) -> Vec<&Value> {
    seeds_of(rec)
        .iter()
        .filter(|s| !is_pinned(int(&s["seed"])) && !truthy(&s["fresh"]))
        .collect()
}

fn fresh(rec: &Value) -> Vec<&Value> {
    seeds_of(rec)
        .iter()
        .filter(|s| truthy(&s["fresh"]))
        .collect()
}

// Whether a record can stand for a landing: 48 fixed seeds from seed 1 at the rolled sizes, no uncommitted engine diff, every seed
// rolled, and with `need_fresh` its fresh block.
fn landing_shaped(rec: &Value, need_fresh: bool) -> bool {
    int(&rec["first_seed"]) == 1
        && rec["households"].is_null()
        && fixed(rec).len() >= SEEDS
        && !truthy(&rec["engine_diff"])
        && !truthy(&rec["partial"])
        && (fresh(rec).len() >= SEEDS || !need_fresh)
}

// The records newest first, the order of equal times as they came.
#[must_use]
pub fn newest_first(recs: &[Value]) -> Vec<&Value> {
    let mut sorted: Vec<&Value> = recs.iter().collect();
    sorted.sort_by_key(|r| std::cmp::Reverse(text(r, "utc")));
    sorted
}

fn pick<'r>(repo: &Repo<'_>, recs: &'r [Value]) -> Option<&'r Value> {
    newest_first(recs)
        .into_iter()
        .find(|r| landing_shaped(r, false) && repo.on_engine(r))
}

// PROCESS: NO_KNOWN_REGRESSION_LANDS.fresh_rate_printed
fn rate_line(rec: &Value) -> String {
    let block = fresh(rec);
    if block.is_empty() {
        return "cohort-gate: the fresh block rolls after the push - a rate, never a refusal - the trend: make cohort-seeds".to_owned();
    }
    let bad: Vec<String> = block
        .iter()
        .filter(|s| s["verdict"] != "pass")
        .map(|s| int(&s["seed"]).to_string())
        .collect();
    let first = block.iter().map(|s| int(&s["seed"])).min().unwrap_or(0);
    let mut out = format!(
        "cohort-gate: fresh block from seed {first}: {} of {} failed ({:.0}%)",
        bad.len(),
        block.len(),
        percent(bad.len(), block.len())
    );
    if !bad.is_empty() {
        let _ = write!(out, " - seeds {}", bad.join(", "));
    }
    out + "; a rate, never a refusal - the trend: make cohort-seeds"
}

// Why the push refuses this engine under the Rust stage gate, or nothing.
fn rust_refusal(repo: &Repo<'_>) -> Option<String> {
    let stages = std::fs::read_dir(repo.root.join("rust/phases/src"))
        .into_iter()
        .flatten()
        .flatten();
    if !stages
        .into_iter()
        .any(|e| e.path().extension().is_some_and(|x| x == "rs"))
    {
        return None;
    }
    let key = repo.engine_key(None);
    // the records live in the run records' store, never in the tree
    let mut names: Vec<_> = std::fs::read_dir(karo_records::records::log_dir(
        repo.root,
        karo_records::records::RUST_GATE,
    ))
    .into_iter()
    .flatten()
    .flatten()
    .map(|e| e.path())
    .filter(|p| {
        p.extension().is_some_and(|x| x == "json")
            && p.file_name().is_some_and(|n| n != "failing.json")
    })
    .collect();
    names.sort();
    let recs: Vec<Value> = names
        .iter()
        .filter_map(|p| {
            serde_json::from_str::<Value>(&std::fs::read_to_string(p).unwrap_or_default()).ok()
        })
        .filter(|r| text(r, "engine") == key)
        .collect();
    let Some(last) = recs.last() else {
        return Some(format!(
            "no Rust stage gate record on the engine being landed - {RUST_NOW}"
        ));
    };
    let failing = int(&last["failing"]);
    (failing != 0).then(|| format!("the Rust stage gate has {failing} failing seed(s) on this engine - no Rust stage may end with a failing check (FR-019): the record is old and {RUST_NOW}"))
}

fn rust_landing(root: &Path) -> bool {
    let against = karo_gate_core::delta_base::against(root);
    let (_, base) = git(root, &["merge-base", "HEAD", against]);
    let base = if base.trim().is_empty() {
        against
    } else {
        base.trim()
    };
    !git(root, &["diff", "--name-only", base, "--", "rust"])
        .1
        .trim()
        .is_empty()
}

// The landing cohort's own answer: (refusals, notes).
// PROCESS: NO_KNOWN_REGRESSION_LANDS.cohort_required
fn cohort_check(repo: &Repo<'_>) -> (Vec<String>, Vec<String>) {
    let recs = records(repo.root);
    repo.prime_records(&recs);
    let Some(landing) = pick(repo, &recs) else {
        let mut why = format!("no landing cohort ({SEEDS} seeds from seed 1 and the pinned rows) was rolled on the engine being landed - run: {COMMAND}");
        let (_, status) = git(
            repo.root,
            &[
                "status",
                "--porcelain",
                "--untracked-files=all",
                "--",
                "pool",
            ],
        );
        let maps: Vec<&str> = status
            .lines()
            .filter_map(|l| l.get(3..))
            .filter(|p| crate::checks::has_ext(p, "json") && !p.starts_with(FROZEN))
            .collect();
        if !maps.is_empty() {
            let _ = write!(why, "; the tree has uncommitted pool maps ({}) - the gate regenerated what the change moved: read each diff, commit it, then land again", maps.join(", "));
        }
        return (vec![why], Vec::new());
    };
    let base = known::baselines(landing, &recs, &|c| repo.same_engine(c));
    let (mut refusals, mut notes) = (Vec::new(), Vec::new());
    for line in known::standing(landing, &base) {
        if REFUSING.iter().any(|w| line.contains(w)) {
            refusals.push(line);
        } else {
            notes.push(line);
        }
    }
    notes.push(rate_line(landing));
    (refusals, notes)
}

fn is_rust_gate_refusal(line: &str) -> bool {
    line.starts_with("no Rust stage gate") || line.starts_with("the Rust stage gate")
}

// (refusals, notes). A landing that changes any file under `rust/`, or any landing at the port switch's `rust-only`, is judged by
// the Rust stage gate alone, so the cohort's refusals become notes. At `rust-only` that gate's refusals become notes too, because
// nothing writes its record any more.
// PROCESS: NO_KNOWN_REGRESSION_LANDS.off_at_rust_only
fn check(repo: &Repo<'_>) -> (Vec<String>, Vec<String>) {
    let (mut refusals, mut notes) = cohort_check(repo);
    refusals.extend(rust_refusal(repo));
    let rust_only = port_mode(repo.root) == "rust-only";
    if rust_only || rust_landing(repo.root) {
        let (rust, others): (Vec<String>, Vec<String>) =
            refusals.into_iter().partition(|r| is_rust_gate_refusal(r));
        notes.extend(
            others
                .into_iter()
                .map(|r| format!("(a Rust-stage landing, a rate - FR-019) {r}")),
        );
        refusals = rust;
    }
    if rust_only {
        notes.extend(refusals.drain(..).map(|r| format!("(the Rust stage gate retired with the Python driver, feature 444 T39 - not a refusal) {r}")));
    }
    (refusals, notes)
}

fn needs_baseline(repo: &Repo<'_>) -> bool {
    repo.prime_records(&records(repo.root));
    !records(repo.root).iter().any(|r| {
        truthy(&r["commit"]) && landing_shaped(r, false) && repo.same_engine(&text(r, "commit"))
    })
}

fn counter_only_delta(repo: &Repo<'_>) -> bool {
    let (_, base) = git(
        repo.root,
        &[
            "merge-base",
            "HEAD",
            karo_gate_core::delta_base::against(repo.root),
        ],
    );
    !base.trim().is_empty() && repo.counter_only(base.trim(), "HEAD")
}

fn reply(stdout: String, stderr: String, code: i32) -> crate::Reply {
    crate::Reply {
        stdout,
        stderr,
        code,
    }
}

fn exit_of(yes: bool) -> crate::Reply {
    reply(String::new(), String::new(), i32::from(!yes))
}

fn gate_check(repo: &Repo<'_>) -> crate::Reply {
    let (refusals, notes) = check(repo);
    let mut out: String = notes.iter().flat_map(|n| [n.as_str(), "\n"]).collect();
    for line in &refusals {
        let _ = writeln!(out, "cohort-gate: REFUSED {line}");
    }
    crate::stamp::record_for(
        repo.root,
        USAGE_LOG_TOOL,
        if refusals.is_empty() {
            "passed"
        } else {
            "refused"
        },
    );
    reply(out, String::new(), i32::from(!refusals.is_empty()))
}

// `karo-gate cohort ...`.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    answer(&words, &Repo::new(root), root)
}

fn answer(words: &[&str], repo: &Repo<'_>, root: &Path) -> crate::Reply {
    match words {
        [] | ["check"] => gate_check(repo),
        ["engine-key", reference] => reply(format!("{}\n", repo.engine_key(Some(reference))), String::new(), 0),
        ["port"] => reply(format!("{}\n", port_mode(root)), String::new(), 0),
        ["counter-only"] => exit_of(counter_only_delta(repo)),
        ["needs-baseline"] => exit_of(needs_baseline(repo)),
        ["rust-owed"] => exit_of(rust_refusal(repo).is_some() && port_mode(root) != "rust-only"),
        ["known", rest @ ..] => known::cli(rest, repo),
        ["seeds", rest @ ..] => seeds::cli(rest, root),
        ["room-table"] => room::render(root),
        ["names-fit", text] => exit_of(room::names_fit(text)),
        _ => reply(String::new(), format!("cohort: unknown command {words:?} (check | needs-baseline | counter-only | rust-owed | engine-key | port | known | seeds | room-table | names-fit)\n"), 2),
    }
}

#[cfg(test)]
mod tests;
