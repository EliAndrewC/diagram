// `make repair-moot R=<id> REASON=` (feature 464 T97): a lane repair whose change is ALREADY ON `origin/main` closed, nothing built
// (or on `staging` alone, 468 T53, below).
//
// Why it exists: the stale lane-25 eject (2026-11-29 ~23:50Z) filed repairs r48, r49 and r51-r55 for changes whose code the session
// then restored onto staging by hand (66103ae43e, on main by 08ad203da2); `make tick` refused their tasks "ejected by the lane ...
// ticked only by its repair's hand-in landing", and no hand-in had anything to bring.
//
// WHAT IT WRITES: one `moot` line of the pool's log (`l7r_shared::lane_log::MOOT`) - `repair_of` the entry, `moot` the reason, the
// changes and the evidence each was found on main by. The queue's reader (`builder_queue::repairs::open`) reads it as rule 2's
// answer, every kind alike, so `make builder-next`, `make queue` and `make lane` stop offering it; the tick's ejected refusal and the
// queue's ejected tasks (`lane_log::mooted`) pass its tasks. A `moot` line and not a `done` line, a DECISION: a `done` line is read
// by every reader of a hand-in's end (`make task-time`'s rows, the review-only changes of a snapshot), and a moot repair ends no
// builder's work.
//
// ON MAIN, each change of the entry (its `eject` lines' changes), both of:
// 1. ITS PATCH - the change, or a commit of the same `git patch-id --stable` (464 T73's matching), is on `origin/main`;
// 2. ITS CODE STILL THERE - of the lines it adds outside the record (`l7r_gate_land::land::eject_revert::of_record`: the revert keeps
//    the record, so only code is reverted), at least [`SURVIVES`] stand, whole, in `origin/main`'s copy of their file. WHY THE SECOND
//    (a deviation from the task's "by patch-id" alone, measured 2026-11-29 on the seven live changes): under the staged setting an
//    ejected change and its revert are BOTH in main's ancestry, so the patch-id test passes every ejected change, restored or not -
//    all seven matched only themselves, their reverts on main too. Applying the change again (a reverse `git apply`, a three-way
//    `merge-tree`) fails on the later work built over it: every one of the seven conflicted even at the restore commit. The lines
//    it added, by contrast, stood 88.5% to 100% on main (6e1e5f4657 131/148, the lowest) against 0.6% to 14.6% at the eject's revert
//    b0bee691b2 (5f7e5e9f5f 47/323, the highest), so the cut sits between. A line main lacks verbatim STANDS REWORDED unless a
//    revert of the change took it out (462 T624, [`survival`]): r29's change was wholly on main, 17 of its 51 lines reworded by
//    later tasks, and the verbatim count alone (0.67) refused it.
//
//    A change adding NO code line (464 T114, lane-32's f54) passes on its patch alone only where every file it touches is the
//    record's; one that deletes code only is refused naming its files, since its patch on main passes it reverted or not. Its lines
//    are read with `--no-renames`, so a rename's new file counts as added. A DECISION: in a change that adds code lines too, the
//    lines it deletes are not measured - its revert takes back its added lines with them, which the share already finds.
//
// A `why` `main` entry ejects nothing, and main holding the commit it names is NO evidence on its own (464 T114, lane-32's f53): two
// of its three writers name a commit main holds from the filing. So, by its writer (`repairs/staged.rs`):
// - THE TAKING of main (a `take-main` line names the entry): its batch is main's own tip - refused, answered by its hand-in;
// - THE LANE'S `unmerged` (its `snapshot` and `main` ends, else its batch's two full shas): moot where `origin/main` holds both and
//   the snapshot end is not under the main end - a snapshot main lacked at the filing and holds now was merged;
// - THE BISECTION'S red merge (`main-<the merge>`): moot where a green full run of the correctness tier (a `run` line, tier
//   `check`, code 0, no red) of a snapshot holding it came after the filing - its red has passed. `origin/main` need not hold it
//   (470 T71): r152's merge 49457fe2da, its red answered by a tasks.md fix on `staging` and the tier green after it, stayed open
//   until develop reached main, holding a builder tree in reserve (462 T650 refused at 3.87 of 10 GiB on it alone).
//
// A `why` `develop` entry (develop's own red, `crate::snapshot`'s step 4) names no change: moot where a green full correctness run
// after the filing is of a snapshot holding the red one - its batch's `run` line - so the red has passed, cured by another hand-in
// (477 T135: r335, check-1670's red cured by 477 T126's 69c02345a1, green from check-1671 on, was refused "it names no change").
// Its evidence is `on` `staging`, where the tier cuts its snapshots.
//
// REFUSED, nothing written: no id or a reason of under two words (exit 2); an id no entry has, an entry not open (answered,
// superseded, landed or not yet ejected), a batch's fix-up while its batch runs (answered by its fix-up or `make lane-end`; one whose batch ended is moot on that alone, 468 T62, [`fixup_ended`]) or an arbiter's repair whose
// ruling may ask what no commit answers (a unit not `accept:`, nor a `continue:` saying "no repair" or "no code change" - r116's
// "fix the hang and resubmit" stays refused - or none; 468 T52 passes the rest on to the evidence), or any change not on main -
// naming each, and what is missing (exit 1).
// `origin/main` as the repository last fetched it: no fetch.
//
// ON STAGING (468 T53): a change of a non-`main` entry not shown on `origin/main` is asked again, by the same two tests, of
// `refs/heads/staging` where the repository has it - under the staged setting a change re-applied there by hand (r117's shape)
// reaches main only once develop does, and its repair stayed open, offered to a builder whose handout applied nothing (the queue's
// `repairs::offer` now passes such an entry over naming this command). Each evidence says where it was found (`on`), and a
// refusal names what is missing on each. A `why` `main` entry is about main itself and is asked of `origin/main` alone.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use l7r_gate_core::Reply;
use l7r_gate_land::land::eject_revert::of_record;
use l7r_gate_land::land::{ended_fixup, folded};
use l7r_shared::builder_queue::repairs::{self, staged, Repair};
use serde_json::{json, Value};

// Where the repository last fetched main.
const MAIN: &str = "refs/remotes/origin/main";
// Where the staged setting's hand-ins land (468 T53): a change put back there stands on its way to main.
const STAGING: &str = l7r_gate_land::land::branches::STAGING;
// The two bases as a reader names them, in a refusal and a moot line's `on`.
const ON_MAIN: &str = "origin/main";
const ON_STAGING: &str = "staging";
// The share of a change's added code lines that must stand on main (a GUESS knob between the measured 0.146 and 0.885, the
// module's doc).
pub const SURVIVES: f64 = 0.75;
// The files a refusal names before "+k more".
const NAMED: usize = 5;

const USAGE: &str = "repair-moot: make repair-moot R=<repair id, r<n>> REASON=\"<why it is moot, two words or more>\"\n";

fn refuse(stderr: String, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// `git -C dir args`, its stdout where it succeeded, `input` on its standard input.
fn git_in(dir: &Path, args: &[&str], input: Option<&str>) -> Option<String> {
    let mut child = l7r_gate_core::spawn::spawn(
        Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )
    .ok()?;
    let mut stdin = child.stdin.take()?;
    let text = input.unwrap_or_default().to_owned();
    let feed = std::thread::spawn(move || stdin.write_all(text.as_bytes()));
    let out = child.wait_with_output().ok()?;
    let _ = feed.join();
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    git_in(dir, args, None)
}

fn ancestor(dir: &Path, sha: &str) -> bool {
    under(dir, sha, MAIN)
}

fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// The stable patch-ids of `git show`/`git log -p` output `text`: (patch-id, commit) pairs.
fn patch_ids(dir: &Path, text: &str) -> Vec<(String, String)> {
    git_in(dir, &["patch-id", "--stable"], Some(text))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(p, c)| (p.to_owned(), c.to_owned()))
        .collect()
}

// The commit of `base` (`origin/main`, else `staging`) carrying `sha`'s patch: itself where it is an ancestor, else one after their
// merge base with its patch-id.
fn copy_on(dir: &Path, sha: &str, base: &str) -> Option<String> {
    if under(dir, sha, base) {
        return Some(sha.to_owned());
    }
    let own = patch_ids(dir, &git(dir, &["show", "--format=commit %H", sha])?);
    let (id, _) = own.first()?;
    let fork = git(dir, &["merge-base", sha, base])?;
    let range = format!("^{}", fork.trim());
    let log = git(
        dir,
        &[
            "log",
            "-p",
            "--no-merges",
            "--format=commit %H",
            base,
            &range,
        ],
    )?;
    patch_ids(dir, &log)
        .into_iter()
        .find(|(p, _)| p == id)
        .map(|(_, c)| c)
}

// The files `sha` touches outside the record, renames read as a deletion and an addition.
fn touched(dir: &Path, sha: &str) -> Vec<String> {
    let parent = format!("{sha}^");
    git(dir, &["diff", "--name-only", "--no-renames", &parent, sha])
        .unwrap_or_default()
        .lines()
        .filter(|p| !p.is_empty() && !of_record(p))
        .map(str::to_owned)
        .collect()
}

// The lines `sha` adds outside the record, not blank, by file: from its `-U0` diff, a rename's new file added whole.
fn added(dir: &Path, sha: &str) -> Vec<(String, Vec<String>)> {
    let parent = format!("{sha}^");
    let diff = git(
        dir,
        &[
            "diff",
            "-U0",
            "--no-color",
            "--no-renames",
            "--diff-filter=AM",
            &parent,
            sha,
        ],
    )
    .unwrap_or_default();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for l in diff.lines() {
        if let Some(path) = l.strip_prefix("+++ ") {
            let path = path.strip_prefix("b/").unwrap_or(path);
            out.push((path.to_owned(), Vec::new()));
        } else if let (Some(line), Some((_, lines))) = (l.strip_prefix('+'), out.last_mut()) {
            if !line.trim().is_empty() {
                lines.push(line.to_owned());
            }
        }
    }
    out.retain(|(p, ls)| !of_record(p) && !ls.is_empty());
    out
}

// The lines the reverts of `sha` (or of its copy `copy`) on `base` took out, by `(path, line)`: a revert is a commit of `base`
// after `copy`, no merge, whose message names either short sha and the word revert - the lane's `eject: revert ... (<sha>)` and its
// "Reverted with it" list, and git's own "This reverts commit <sha>" alike (462 T624).
fn reverted(dir: &Path, sha: &str, copy: &str, base: &str) -> BTreeSet<(String, String)> {
    let mut reverts: BTreeSet<String> = BTreeSet::new();
    let after = format!("^{copy}");
    for s in [sha, copy] {
        let named = format!("--grep={}", short(s));
        let log = git(
            dir,
            &[
                "log",
                "--no-merges",
                "--format=%H",
                "-i",
                "--all-match",
                &named,
                "--grep=revert",
                base,
                &after,
            ],
        )
        .unwrap_or_default();
        reverts.extend(log.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    let mut out = BTreeSet::new();
    for r in reverts {
        let parent = format!("{r}^");
        let diff = git(
            dir,
            &["diff", "-U0", "--no-color", "--no-renames", &parent, &r],
        )
        .unwrap_or_default();
        let (mut path, mut header) = (String::new(), false);
        for l in diff.lines() {
            if l.starts_with("diff --git ") {
                header = true;
            } else if header && l.starts_with("@@") {
                header = false;
            } else if header {
                if let Some(p) = l.strip_prefix("--- a/") {
                    p.clone_into(&mut path);
                }
            } else if let Some(line) = l.strip_prefix('-') {
                out.insert((path.clone(), line.to_owned()));
            }
        }
    }
    out
}

// How many of `sha`'s added code lines stand on main (verbatim, or reworded), of how many, how many of them only reworded, and
// each file short of all (`path (n/m)`). A line not on main verbatim STANDS REWORDED unless a revert of the change took it out
// (462 T624: r29's change, 571f09a451, was wholly on main, but 17 of its 51 lines were later reworded by landed tasks, and the
// verbatim count's 34/51 fell under [`SURVIVES`]): the change is on main (`copy`), so something after it changed every line main
// lacks, and only its revert is the change undone. A DECISION, conservative: a line its revert took out is not credited though
// later work put it back reworded.
fn survival(dir: &Path, sha: &str, copy: &str, base: &str) -> (usize, usize, usize, Vec<String>) {
    let (mut hit, mut all, mut reworded, mut short_of) = (0, 0, 0, Vec::new());
    let mut undone: Option<BTreeSet<(String, String)>> = None;
    for (path, lines) in added(dir, sha) {
        let spec = format!("{base}:{path}");
        let there = git(dir, &["show", &spec]).unwrap_or_default();
        let have: BTreeSet<&str> = there.lines().collect();
        let mut n = 0;
        for l in &lines {
            if have.contains(l.as_str()) {
                n += 1;
            } else if !undone
                .get_or_insert_with(|| reverted(dir, sha, copy, base))
                .contains(&(path.clone(), l.clone()))
            {
                n += 1;
                reworded += 1;
            }
        }
        if n < lines.len() {
            short_of.push(format!("{path} ({n}/{})", lines.len()));
        }
        hit += n;
        all += lines.len();
    }
    (hit, all, reworded, short_of)
}

// `files` named, the first [`NAMED`] and a count of the rest.
fn named(files: &[String]) -> String {
    let more = files.len().saturating_sub(NAMED);
    let rest = if more == 0 {
        String::new()
    } else {
        format!(" (+{more} more)")
    };
    format!("{}{rest}", files[..files.len().min(NAMED)].join(", "))
}

// One change of the entry on `base` (`origin/main` or `staging`, `name` as a reader says it): its evidence, or what is missing.
fn on_base(dir: &Path, sha: &str, base: &str, name: &str) -> Result<Value, String> {
    if git(
        dir,
        &["rev-parse", "-q", "--verify", &format!("{sha}^{{commit}}")],
    )
    .is_none()
    {
        return Err(format!("{}: no commit this repository holds", short(sha)));
    }
    let Some(copy) = copy_on(dir, sha, base) else {
        return Err(format!(
            "{}: no commit of {name} carries its patch",
            short(sha)
        ));
    };
    let (hit, all, reworded, short_of) = survival(dir, sha, &copy, base);
    if all == 0 {
        let code = touched(dir, sha);
        if !code.is_empty() {
            return Err(format!(
                "{}: adds no code line to measure, though it changes code (deletions only) - its patch on {name} passes it reverted or not: {}",
                short(sha),
                named(&code)
            ));
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of lines, far below 2^52"
    )]
    let share = if all == 0 {
        1.0
    } else {
        hit as f64 / all as f64
    };
    if share < SURVIVES {
        return Err(format!(
            "{}: only {hit} of the {all} code lines it adds stand on {name} (under {SURVIVES} - reverted, not restored): {}",
            short(sha),
            named(&short_of)
        ));
    }
    Ok(
        json!({"change": sha, "copy": copy, "lines": format!("{hit}/{all}"), "reworded": reworded, "on": name}),
    )
}

// One change of the entry on `origin/main`, else on `staging` where the repository has that branch (468 T53): the evidence, or what
// is missing on each.
fn on_main(dir: &Path, sha: &str) -> Result<Value, String> {
    let main = on_base(dir, sha, MAIN, ON_MAIN);
    let has_staging = git(dir, &["rev-parse", "-q", "--verify", STAGING]).is_some();
    match main {
        Err(m) if has_staging => on_base(dir, sha, STAGING, ON_STAGING).map_err(|s| {
            format!(
                "{m}; on {ON_STAGING}: {}",
                s.split_once(": ").map_or(s.as_str(), |(_, w)| w)
            )
        }),
        found => found,
    }
}

// The commits a `why` `main` entry names: its `main` and `snapshot`, else its batch's shas.
fn main_shas(r: &Repair) -> Vec<String> {
    let named: Vec<String> = [&r.main, &r.snapshot]
        .into_iter()
        .filter(|s| !s.is_empty())
        .cloned()
        .collect();
    if !named.is_empty() {
        return named;
    }
    r.batch
        .strip_prefix("main-")
        .unwrap_or_default()
        .split('-')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

// What a refusal of a `why` `main` entry with no evidence says it is answered by.
const BY_HAND_IN: &str = "a `main` entry is answered by its hand-in";

// Whether `a` is `b` or under it.
fn under(dir: &Path, a: &str, b: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", a, b]).is_some()
}

// The snapshot of the first green full correctness run after `filed` whose snapshot holds `merge` (the module's doc).
fn green_since(dir: &Path, lane: &[Value], filed: &str, merge: &str) -> Option<String> {
    lane.iter()
        .filter(|l| l["event"] == "run" && l["tier"] == "check" && l.get("prefix").is_none())
        .filter(|l| l["code"] == 0 && l["red"].as_array().is_some_and(Vec::is_empty))
        .filter(|l| !filed.is_empty() && l["utc"].as_str().is_some_and(|u| u > filed))
        .filter_map(|l| l["snapshot"].as_str())
        .find(|s| under(dir, merge, s))
        .map(str::to_owned)
}

// The evidence a `why` `main` entry `r`, filed at `filed`, is answered (the module's doc), or what is missing.
fn main_evidence(
    dir: &Path,
    r: &Repair,
    filed: &str,
    found: &mut Vec<Value>,
    missing: &mut Vec<String>,
) {
    let lane = l7r_shared::lane_log::lines_of(
        &dir.join(l7r_shared::names::LANE_DIR)
            .join(l7r_shared::names::LANE_LOG),
    );
    if lane
        .iter()
        .any(|l| l["event"] == "take-main" && l["repair"] == r.id.as_str())
    {
        missing.push(format!("a taking of main filed it, naming main's own tip, which every later main holds - {BY_HAND_IN}"));
        return;
    }
    if !r.snapshot.is_empty() && under(dir, &r.snapshot, &r.main) {
        missing.push(format!(
            "its snapshot end {} is under its main end {}, so main held it from the filing - {BY_HAND_IN}",
            short(&r.snapshot),
            short(&r.main)
        ));
        return;
    }
    let shas = main_shas(r);
    if shas.is_empty() {
        missing.push("it names no commit to find on origin/main".to_owned());
    }
    for s in shas {
        if r.snapshot.is_empty() {
            if let Some(g) = green_since(dir, &lane, filed, &s) {
                found.push(json!({"change": s, "copy": s, "green": g}));
            } else {
                missing.push(format!(
                    "{}: no green correctness run holds it since its filing at {filed} - {BY_HAND_IN}, or by such a run",
                    short(&s)
                ));
            }
        } else if ancestor(dir, &s) {
            found.push(json!({"change": s, "copy": s}));
        } else {
            missing.push(format!("{}: not an ancestor of origin/main", short(&s)));
        }
    }
}

// The evidence a `why` `develop` entry `r`, filed at `filed`, is answered (477 T135, the module's doc): a green full correctness run
// after the filing of a snapshot holding the red snapshot its batch names (the lane's `run` line of that id), else what is missing.
fn develop_evidence(dir: &Path, r: &Repair, filed: &str) -> Result<Value, String> {
    let lane = l7r_shared::lane_log::lines_of(
        &dir.join(l7r_shared::names::LANE_DIR)
            .join(l7r_shared::names::LANE_LOG),
    );
    let Some(red) = lane
        .iter()
        .filter(|l| l["event"] == "run" && l["tier"] == "check" && l["id"] == r.batch.as_str())
        .find_map(|l| l["snapshot"].as_str())
    else {
        return Err(format!(
            "the lane's log holds no run of its snapshot {} - its hand-in answers it",
            r.batch
        ));
    };
    green_since(dir, &lane, filed, red)
        .map(|g| json!({"change": red, "copy": red, "green": g, "on": ON_STAGING}))
        .ok_or_else(|| format!("{}: no green correctness run holds it since its filing at {filed} - its hand-in answers it, or such a run", short(red)))
}

// The evidence for every change of `r`, filed at `filed`, or each one missing.
fn evidence(dir: &Path, r: &Repair, filed: &str) -> Result<Vec<Value>, Vec<String>> {
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    if r.why == "main" {
        main_evidence(dir, r, filed, &mut found, &mut missing);
    } else if r.why == crate::tier::DEVELOP_RED {
        match develop_evidence(dir, r, filed) {
            Ok(v) => found.push(v),
            Err(m) => missing.push(m),
        }
    } else {
        if r.changes.is_empty() {
            missing.push("it names no change to find on origin/main".to_owned());
        }
        for c in &r.changes {
            match on_main(dir, c) {
                Ok(v) => found.push(v),
                Err(m) => missing.push(m),
            }
        }
    }
    if missing.is_empty() {
        Ok(found)
    } else {
        Err(missing)
    }
}

// The tasks the entry's changes hand in, as their done lines name them (`<feature> <tasks>`), once each.
fn handed(common: &Path, r: &Repair) -> Vec<String> {
    let pool = crate::log::pool(common);
    let mut out: Vec<String> = Vec::new();
    for c in &r.changes {
        let detail = pool
            .iter()
            .find(|l| l["event"] == "done" && l["commit"] == c.as_str())
            .and_then(|l| l["detail"].as_str());
        if let Some(d) = detail.filter(|d| !out.iter().any(|o| o == d)) {
            out.push(d.to_owned());
        }
    }
    out
}

// Whether an arbiter's repair `entry` asks nothing a commit on main does not answer (468 T52): it holds a ruling, and every unit of
// it is [`staged::unit_answered_by_its_change`] (its words [`staged::RESUBMIT_ONLY`], which the queue's offer reads too, lane-85's
// tier review f135) - the change standing on main, which the evidence still has to show. r117 (463 T043), ruled
// "continue: Resubmit 463 T043 ... with no repair", had its change put back on main by 467 T52 (2aab143338), and the blanket
// refusal of every arbiter's repair left it open, its handout empty, offered first by `make builder-next` all the same. A
// `process-fault` unit, a `continue:` asking work of the change, or no unit to read, is still refused.
fn asks_no_process(entry: &Value) -> bool {
    entry["units"].as_array().is_some_and(|units| {
        !units.is_empty()
            && units
                .iter()
                .all(|u| u.as_str().is_some_and(staged::unit_answered_by_its_change))
    })
}

// How many changes were found where: `1 on origin/main`, `1 on staging`, or both counted (a `why` `main` entry's evidence, which
// names no base, is main's).
fn where_found(found: &[Value]) -> String {
    let on_staging = found.iter().filter(|f| f["on"] == ON_STAGING).count();
    let on_main = found.len() - on_staging;
    match (on_main, on_staging) {
        (_, 0) => format!("{on_main} on {ON_MAIN}"),
        (0, s) => format!("{s} on {ON_STAGING}"),
        (m, s) => format!("{m} on {ON_MAIN}, {s} on {ON_STAGING}"),
    }
}

// One line appended to the pool's log under `common`: the error's words where it cannot be written.
fn append(common: &Path, line: &Value) -> Result<std::path::PathBuf, String> {
    let file = common.join(l7r_shared::names::POOL_LOG);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| writeln!(f, "{line}"))
        .map_err(|e| format!("repair-moot: {}: {e}\n", file.display()))?;
    Ok(file)
}

// A FIX-UP WHOSE BATCH ENDED (468 T62, lane-78's r124: ended superseded at 04:17Z, its fix-up handed in at 04:27Z and carried
// from a pool tree, its done refs left standing): moot on the ending alone - the lane said it "owed no more" - its moot line naming
// the batch, and each done ref at a commit it was handed in as parked at `refs/l7r/fixup-ended/<batch>` (`l7r_gate_land`'s
// `folded::park`, T58's), the commit kept for a carry by hand. A repair already answered or never handed in parks nothing.
fn fixup_ended(common: &Path, entry: &Value, batch: &str, reason: &str, now: &str) -> Reply {
    let id = entry["repair"].as_str().unwrap_or_default();
    let pool = crate::log::pool(common);
    if l7r_shared::lane_log::mooted(&pool, id).is_some() {
        return refuse(
            format!("repair-moot: {id} is not open (answered moot already) - nothing to close\n"),
            1,
        );
    }
    let commits = ended_fixup::commits(common, id);
    let tasks: Vec<String> = entry["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t.as_str().map(str::to_owned))
        .collect();
    let parked: Vec<String> = commits
        .iter()
        .flat_map(|c| folded::park(common, c, batch))
        .collect();
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, "repair_of": id, "moot": reason, "detail": tasks.join(","), "batch": batch, "changes": commits, "parked": parked});
    let file = match append(common, &line) {
        Ok(f) => f,
        Err(e) => return refuse(e, 1),
    };
    let refs = if parked.is_empty() {
        "no done ref stood at its commits".to_owned()
    } else {
        format!("{} parked at {}{batch}", parked.join(", "), folded::KEPT)
    };
    Reply {
        stdout: format!(
            "repair-moot: {id} answered moot (its batch {batch} has ended): {refs}; a moot line of {}\n",
            file.display()
        ),
        stderr: String::new(),
        code: 0,
    }
}

// A FIX-UP FILED BY ITS BATCH'S END (477 T127, folded: lane-280's r331): the fix-up `id` of batch `batch` whose stopped carry the end
// filed as integrate repair `filed` (`lane_batch::fixup_carry::kept_or_filed`) answered moot by that filing at `now`, as [`fixup_ended`] answers
// it, its done refs parked - that repair carries the commit now, so a hand-in no longer names `id` to close by hand (477 T121's did,
// and the session ran `make repair-moot R=r331`). True where the moot line was written.
#[must_use]
pub fn filed(common: &Path, id: &str, batch: &str, filed: &str, now: &str) -> bool {
    let reason =
        format!("its delta filed as integrate repair {filed} by its batch's end (477 T127)");
    crate::repairs::read(common)
        .into_iter()
        .find(|e| e["kind"] == repairs::FIXUP && e["repair"] == id)
        .is_some_and(|e| fixup_ended(common, &e, batch, &reason, now).code == 0)
}

// One fix-up the runner closed ([`routine`]): its entry, its ended batch, each commit's evidence and the moot's own words.
pub struct Closed {
    pub id: String,
    pub batch: String,
    pub carried: Vec<Value>,
    pub said: String,
}

// THE RUNNER'S ROUTINE MOOT (468 T77, `crate::moves`): every fix-up entry of the lane under `common` that [`fixup_ended`] closes
// with nothing for the session to decide, closed on `reason` at `now` - its batch ended, a done ref still standing at one of its
// handed-in commits (none standing: history, its carry spent them or a moot parked them), and EVERY such commit carried (a copy of
// its patch with its code standing on `origin/main` or `staging`, [`on_main`] - the evidence `make repair-moot` asks of any other
// kind - or the lane end's own carry of it, [`by_lane_end`], 477 T40). A commit no base carries may be lost work, so its entry is left to the session. One `for-each-ref` a call where no done
// ref or task branch stands, the case of nearly every poll.
#[must_use]
pub fn routine(common: &Path, reason: &str, now: &str) -> Vec<Closed> {
    // a done ref or a task branch (463 T156) keeps a commit standing; a read that failed none, as before
    let standing = l7r_shared::task_refs::commits(common).unwrap_or_default();
    if standing.is_empty() {
        return Vec::new();
    }
    let pool = crate::log::pool(common);
    let mut out = Vec::new();
    for entry in crate::repairs::read(common) {
        let id = entry["repair"].as_str().unwrap_or_default().to_owned();
        let commits = ended_fixup::commits(common, &id);
        if entry["kind"] != repairs::FIXUP
            || !commits.iter().any(|c| standing.contains(c))
            || l7r_shared::lane_log::mooted(&pool, &id).is_some()
        {
            continue;
        }
        let Some(batch) = ended_fixup::batch_ended(common, &id) else {
            continue;
        };
        let Ok(carried) = commits
            .iter()
            .map(|c| on_main(common, c).or_else(|e| by_lane_end(common, c).ok_or(e)))
            .collect::<Result<Vec<_>, _>>()
        else {
            continue;
        };
        let r = fixup_ended(common, &entry, &batch, reason, now);
        if r.code == 0 {
            out.push(Closed {
                id,
                batch,
                carried,
                said: r.stdout.trim_end().to_owned(),
            });
        }
    }
    out
}

// The lane's end's own carry of the fix-up `sha` (477 T40, lane-254's r299: carried onto staging as bdebc2702d, a delta under a
// subject of its own whose patch-id differed, then ejected there as r300's) - its copy on `staging`, else `origin/main`, read by the
// mark the carry wrote in its subject (`l7r_gate_task`'s `builder_done::carried`): the evidence, `by` `lane-end`. A copy reverted
// since is still its carry; the revert is the ejection's own repair.
fn by_lane_end(dir: &Path, sha: &str) -> Option<Value> {
    let one = [sha.to_owned()];
    [(STAGING, ON_STAGING), (MAIN, ON_MAIN)]
        .into_iter()
        .find_map(|(rev, name)| {
            let copy = l7r_gate_task::builder_done::carried::copies(dir, rev, &one)
                .into_values()
                .next()?;
            Some(json!({"change": sha, "copy": copy, "on": name, "by": "lane-end"}))
        })
}

// `make repair-moot`: the entry `id` of the lane under `common` answered moot on `reason` at `now`, read from the repository
// (the module's doc).
#[must_use]
pub fn moot(common: &Path, id: Option<&str>, reason: Option<&str>, now: &str) -> Reply {
    let id = id.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if id.is_empty() || !l7r_shared::escape::enough(reason) {
        return refuse(USAGE.to_owned(), 2);
    }
    let Some(entry) = crate::repairs::read(common)
        .into_iter()
        .find(|e| e["repair"] == id)
    else {
        return refuse(
            format!(
                "repair-moot: no repair entry {id} in {} - make lane lists the open ones\n",
                crate::repairs::path(common).display()
            ),
            1,
        );
    };
    if entry["kind"] == repairs::FIXUP {
        return match ended_fixup::batch_ended(common, id) {
            Some(batch) => fixup_ended(common, &entry, &batch, reason, now),
            None => refuse(format!("repair-moot: {id} is a batch's fix-up whose batch has not ended - its fix-up's hand-in answers it, or make lane-end ends its batch\n"), 1),
        };
    }
    if entry["why"] == "arbiter" && !asks_no_process(&entry) {
        // 477 T653: a commit on staging or main since its filing naming it and citing a closing ruling answers it ([`cited`])
        let filed = entry["utc"].as_str().unwrap_or_default();
        let open = repairs::open(common).into_iter().find(|r| r.id == id);
        if let Some((r, c)) = open.and_then(|r| cited::find(common, &r, filed).map(|c| (r, c))) {
            return cited::moot(common, &r, &c, reason, now);
        }
        return refuse(format!("repair-moot: {id} carries the round arbiter's ruling, which may ask what no commit on main answers (a unit not `accept:` nor a `continue:` saying no repair or no code change - a process-fault, a continue asking work of the change, or none to read), and no commit on staging or origin/main since its filing names {id} and cites a continue or accept ruling of the round arbiter (an ask:<trigger> a specs/*/arbiter.jsonl records) - hand it out as make builder-next names it\n"), 1);
    }
    let Some(r) = repairs::open(common).into_iter().find(|r| r.id == id) else {
        return refuse(format!("repair-moot: {id} is not open (answered, superseded, landed, or not yet ejected) - nothing to close\n"), 1);
    };
    let filed = entry["utc"].as_str().unwrap_or_default();
    let found = match evidence(common, &r, filed) {
        Ok(f) => f,
        Err(missing) => {
            return refuse(
                format!(
                    "repair-moot: {id} is not moot - its change is not on origin/main (nor staging), or not shown answered, as the repository last fetched it (git fetch first if it landed since):\n{}\n",
                    missing.iter().map(|m| format!("  {m}")).collect::<Vec<_>>().join("\n")
                ),
                1,
            )
        }
    };
    let tasks = handed(common, &r);
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, "repair_of": id, "moot": reason, "detail": format!("{} {}", r.key, r.tasks.join(",")), "changes": r.changes, "on_main": found, "handed": tasks});
    let file = match append(common, &line) {
        Ok(f) => f,
        Err(e) => return refuse(e, 1),
    };
    let ticks = if tasks.is_empty() {
        String::new()
    } else {
        format!(" - make tick now takes its tasks: {}", tasks.join("; "))
    };
    Reply {
        stdout: format!(
            "repair-moot: {id} answered moot ({}), a moot line of {}{ticks}\n",
            where_found(&found),
            file.display()
        ),
        stderr: String::new(),
        code: 0,
    }
}

// The key of a moot line BY CHANGE ([`moot_change`]): the change it names, in place of `repair_of`.
pub const CHANGE_OF: &str = "change_of";

const USAGE_C: &str = "repair-moot: make repair-moot C=<the ejected change's sha> REASON=\"<why the wait on it is moot, two words or more>\"\n";

// Whether a moot line BY CHANGE of `pool` names `x` ([`moot_change`]).
#[must_use]
pub fn change_mooted(pool: &[Value], x: &str) -> bool {
    pool.iter().any(|l| {
        l["event"] == l7r_shared::lane_log::MOOT
            && l[CHANGE_OF]
                .as_str()
                .is_some_and(|c| l7r_shared::lane_log::names(x, c))
            && l["moot"].as_str().is_some_and(|m| !m.trim().is_empty())
    })
}

// A MOOT BY CHANGE (470 T64): `make repair-moot C=<change> REASON=` answers the correctness tier's wait on an ejected change
// (`crate::snapshot::waits`, 470 T36) by the change itself. WHY: a change the tripwire HELD has an `eject` line naming no repair
// (`repair` null, the round arbiter asked), so a hand-in built on it waited for a later hand-in of its tasks alone - `make
// repair-moot R=` cannot name an empty repair - and an arbiter's `accept` whose repair is filed later leaves the change reverted,
// so `R=`'s evidence (its code on main or staging) refuses it too: develop stood short of the dependent with no lever. A DECISION
// (the task's "moot by change", over lifting on a ruling that files no repair: every ruling files one, `lane_batch::run::eject`'s
// `file_ruled`): any change the lane's log reads ejected may be mooted so, the reason the session's evidence; it closes no repair
// entry (the queue reads `repair_of` alone), so an open repair of the change is still `R=`'s or its hand-in's. Refused, nothing
// written: no change or a reason under two words (exit 2); a sha the repository does not hold, a change the lane has not ejected,
// or one already mooted so (exit 1).
#[must_use]
pub fn moot_change(common: &Path, change: Option<&str>, reason: Option<&str>, now: &str) -> Reply {
    let change = change.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if change.is_empty() || !l7r_shared::escape::enough(reason) {
        return refuse(USAGE_C.to_owned(), 2);
    }
    let spec = format!("{change}^{{commit}}");
    let Some(full) = git(common, &["rev-parse", "-q", "--verify", &spec]) else {
        return refuse(
            format!("repair-moot: {change}: no commit this repository holds\n"),
            1,
        );
    };
    let full = full.trim().to_owned();
    let lane_lines = l7r_shared::lane_log::lines_of(
        &common
            .join(l7r_shared::names::LANE_DIR)
            .join(l7r_shared::names::LANE_LOG),
    );
    if !l7r_shared::lane_log::ejected(&full, &lane_lines) {
        return refuse(
            format!(
                "repair-moot: {} is not ejected by the lane - nothing waits on it\n",
                short(&full)
            ),
            1,
        );
    }
    let pool = crate::log::pool(common);
    if change_mooted(&pool, &full) {
        return refuse(
            format!(
                "repair-moot: {} is answered moot by change already - nothing to do\n",
                short(&full)
            ),
            1,
        );
    }
    let repair = lane_lines
        .iter()
        .rev()
        .find(|l| {
            l["event"] == "eject"
                && l["change"]
                    .as_str()
                    .is_some_and(|c| l7r_shared::lane_log::names(&full, c))
        })
        .and_then(|l| l["repair"].as_str())
        .unwrap_or_default()
        .to_owned();
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, CHANGE_OF: full, "moot": reason, "repair": repair});
    let file = match append(common, &line) {
        Ok(f) => f,
        Err(e) => return refuse(e, 1),
    };
    let rest = if repair.is_empty() {
        "it names no repair (held for the round arbiter)".to_owned()
    } else {
        format!("its repair {repair} stays as it stands - make repair-moot R={repair} or its hand-in closes it")
    };
    Reply {
        stdout: format!(
            "repair-moot: {} answered moot by change - a hand-in built on it no longer waits for it; {rest}; a moot line of {}\n",
            short(&full),
            file.display()
        ),
        stderr: String::new(),
        code: 0,
    }
}

pub mod carried;
pub mod cited;
pub mod duplicate;
pub mod on_main;
pub mod ruled;

// `lane moot` in the clone's common directory `c` (464 T97), its `R=`, `REASON=`, `C=`, `BY=` and `RULING=` read from `env`, a ruling read from `cwd`'s tree and the coordinator's.
#[must_use]
pub fn cli(c: &Path, cwd: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let (id, reason) = (env("R"), env("REASON"));
    let now = l7r_gate_core::record::repo::utc_now();
    // 470 T64: `C=<change>` with no `R=`, the correctness tier's wait on an ejected change answered by the change itself
    if let Some(change) = env("C").filter(|_| id.as_deref().is_none_or(str::is_empty)) {
        return moot_change(c, Some(&change), reason.as_deref(), &now);
    }
    // 477 T166: `BY=<a hand-in's commit>`, the round arbiter's repair whose route that hand-in carried out
    if let Some(by) = env("BY").filter(|b| !b.trim().is_empty()) {
        return carried::moot_by(c, id.as_deref(), reason.as_deref(), &by, &now);
    }
    // 477 T532: `RULING=ask:<trigger>`, a repair the round arbiter ruled moot, closed on that ruling
    if let Some(ruling) = env("RULING").filter(|r| !r.trim().is_empty()) {
        return ruled::moot_ruled(c, cwd, id.as_deref(), reason.as_deref(), &ruling, &now);
    }
    moot(c, id.as_deref(), reason.as_deref(), &now)
}

#[cfg(test)]
mod tests;
