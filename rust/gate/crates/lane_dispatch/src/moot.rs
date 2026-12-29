// `make repair-moot R=<id> REASON=`: closes a lane repair whose change already stands on `origin/main`, or on `staging`, with nothing
// built.
//
// It exists because a change can be put back by hand after the lane ejected it and filed its repair. `make tick` then refuses the
// change's tasks until the repair's hand-in lands, and no hand-in has anything left to bring.
//
// WHAT IT WRITES: one `moot` line of the pool's log (`karo_lane::lane_log::MOOT`), with the entry (`repair_of`), the reason (`moot`), the
// changes and the evidence each was found by. The queue's reader (`builder_queue::repairs::open`) takes it as an answer to a repair of
// any kind, so `make builder-next`, `make queue` and `make lane` stop offering it, and the tick and the queue no longer hold its tasks
// as ejected (`lane_log::mooted`). It is not a `done` line, because every reader of a hand-in's end reads those (`make task-time`'s
// rows, the review-only changes of a snapshot), and a moot repair ends no builder's work.
//
// WHEN A CHANGE IS ON MAIN: both of these hold for each change of the entry (those its `eject` lines name).
// 1. ITS PATCH is there: the change, or a commit of the same `git patch-id --stable`, is on `origin/main`.
// 2. ITS CODE STILL STANDS: of the lines it adds outside the record (`karo_gate_land_carry::eject_revert::of_record`; a revert keeps the
//    record, so only code is reverted), at least [`SURVIVES`] stand in `origin/main`'s copy of their file. The patch alone proves
//    nothing: under the staged setting an ejected change and its revert are both in main's ancestry, so every ejected change passes
//    the first test, restored or not. Applying the change again to see whether it is there conflicts with the later work built over
//    it. A line main lacks word for word still counts, as reworded, unless a revert of the change took it out ([`survival`]):
//    otherwise a change wholly on main is refused once later tasks have reworded enough of it.
//
//    A change that adds no code line passes on its patch alone where every file it touches is the record's. One that only deletes code
//    is refused with its files named, since its patch on main passes it reverted or not. Files are read with `--no-renames`, so a
//    rename's new file counts as added. In a change that adds code lines too, the lines it deletes are not measured: its revert takes
//    back its added lines with them, and the share already shows that.
//
// A `why` `main` ENTRY ejects nothing, and that main holds the commit it names is no evidence on its own: two of its three writers name
// a commit main holds from the filing. So it is judged by its writer (`repairs/staged.rs`):
// - THE TAKING of main (a `take-main` line names the entry): its batch is main's own tip, so it is refused; its hand-in answers it.
// - THE LANE'S `unmerged` (its `snapshot` and `main` ends, else its batch's two full shas): moot where `origin/main` holds both and
//   the snapshot end is not under the main end. A snapshot main lacked at the filing and holds now was merged.
// - THE BISECTION'S red merge (`main-<the merge>`): moot where a green full run of the correctness tier (a `run` line, tier `check`,
//   code 0, no red) of a snapshot holding it came after the filing: its red has passed. `origin/main` need not hold it, or the entry
//   would stay open, holding a builder's tree in reserve, until develop reached main.
//
// A `why` `develop` ENTRY (develop's own red, filed by `lane_tier::snapshot`) names no change. It is moot where a green full
// correctness run after the filing is of a snapshot that holds the red one, which its batch's `run` line names: another hand-in cured
// it. Its evidence is `on` `staging`, where the tier cuts its snapshots.
//
// A `develop` or `hand-ins` ENTRY is moot too where the correctness tier ran its red tests afresh on `staging`'s tip since the filing and
// they passed ([`recheck_evidence`]).
//
// REFUSED, with nothing written:
// - no id, or a reason of under two words (exit 2);
// - an id no entry has, or an entry not open (answered, superseded, landed or not yet ejected) (exit 1, as the rest);
// - a batch's fix-up while its batch runs: its hand-in or `make lane-end` answers it. One whose batch has ended is moot on that alone
//   ([`fixup_ended`]);
// - an arbiter's repair whose ruling may ask what no commit answers ([`asks_no_process`]), unless a commit cites a later ruling
//   ([`cited`]);
// - any change found on neither base, each named with what is missing.
//
// Nothing is fetched: `origin/main` is as the repository last fetched it.
//
// ON STAGING: a change of an entry whose `why` is neither `main` nor `develop`, where it is not shown on `origin/main`, is asked again,
// by the same two tests, of `refs/heads/staging` where the repository has it. Under the staged setting a change put back there by hand
// reaches main only once develop does, and until then its repair would be offered to a builder with nothing to apply. Each evidence
// says where it was found (`on`), and a refusal names what is missing on each.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use karo_base::diff::{rows, Row};
use karo_gate_core::Reply;
use karo_gate_land_base::ended_fixup;
use karo_gate_land_carry::eject_revert::of_record;
use karo_gate_land_carry::folded;
use karo_queue::builder_queue::repairs::{self, staged, Repair};
use serde_json::{json, Value};

// Where the repository last fetched main.
// NAMES MAIN: reads main beside staging or develop
const MAIN: &str = "refs/remotes/origin/main";
// Where the staged setting's hand-ins land: a change put back there is on its way to main.
const STAGING: &str = karo_gate_land_base::branches::STAGING;
// The two bases as a reader names them, in a refusal and a moot line's `on`.
// NAMES MAIN: reads main beside staging or develop
const ON_MAIN: &str = "origin/main";
const ON_STAGING: &str = "staging";
// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.change_stands
// GUESS knob: the share of a change's added code lines that must stand on main. Seven ejected changes were measured: at least 88.5%
// of their lines stood once restored, and at most 14.6% while reverted. The value lies between.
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
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    let out = karo_gate_core::spawn::fed(&mut cmd, input.unwrap_or_default().to_owned()).ok()?;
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

// The commit of `base` (`origin/main` or `staging`) carrying `sha`'s patch: itself where it is an ancestor, else one after their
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
    for row in rows(&diff) {
        match (row, out.last_mut()) {
            (Row::New(Some(path)), _) => out.push((path.to_owned(), Vec::new())),
            (Row::Added(_, line), Some((_, lines))) if !line.trim().is_empty() => {
                lines.push(line.to_owned());
            }
            _ => {}
        }
    }
    out.retain(|(p, ls)| !of_record(p) && !ls.is_empty());
    out
}

// The lines the reverts of `sha` (or of its copy `copy`) on `base` took out, by `(path, line)`. A revert is a commit of `base` after
// `copy`, no merge, whose message holds either short sha and the word revert: that finds the lane's `eject: revert ... (<sha>)`, its
// "Reverted with it" list and git's own "This reverts commit <sha>" alike.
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

// How many of `sha`'s added code lines stand on `base` (word for word or reworded), of how many, how many of them only reworded, and
// each file short of all (`path (n/m)`). The change is on `base` as `copy`, so something after it changed every line `base` lacks,
// and only its own revert undoes it: a missing line counts as reworded unless a revert took it out. A line the revert took out is not
// credited even where later work put it back reworded, which errs toward refusing.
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

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.change_stands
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

// One change of the entry on `origin/main`, else on `staging` where the repository has that branch: the evidence, or what is missing
// on each.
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

// The snapshot of the first green full correctness run after `filed` whose snapshot holds `merge`. A `run` line with a `prefix` is no
// full run.
fn green_since(dir: &Path, lane: &[Value], filed: &str, merge: &str) -> Option<String> {
    lane.iter()
        .filter(|l| l["event"] == "run" && l["tier"] == "check" && l.get("prefix").is_none())
        .filter(|l| l["code"] == 0 && l["red"].as_array().is_some_and(Vec::is_empty))
        .filter(|l| !filed.is_empty() && l["utc"].as_str().is_some_and(|u| u > filed))
        .filter_map(|l| l["snapshot"].as_str())
        .find(|s| under(dir, merge, s))
        .map(str::to_owned)
}

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed
// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.main_repairs_apart
// The evidence that a `why` `main` entry `r`, filed at `filed`, is answered, or what is missing. The file's opening comment gives the
// rule for each writer of such an entry.
fn main_evidence(
    dir: &Path,
    r: &Repair,
    filed: &str,
    found: &mut Vec<Value>,
    missing: &mut Vec<String>,
) {
    let lane = karo_lane::lane_log::tail::rows(
        &dir.join(karo_text::names::LANE_DIR)
            .join(karo_text::names::LANE_LOG),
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

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed
// The evidence that a `why` `develop` entry `r`, filed at `filed`, is answered: a green full correctness run after the filing, of a
// snapshot holding the red one its batch names (the lane's `run` line of that id). Else what is missing.
fn develop_evidence(dir: &Path, r: &Repair, filed: &str) -> Result<Value, String> {
    let lane = karo_lane::lane_log::tail::rows(
        &dir.join(karo_text::names::LANE_DIR)
            .join(karo_text::names::LANE_LOG),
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

// The lane log's event of a red run again on `staging`'s tip. The landing tier writes it for a batch's red (`lane_snapshot`'s
// `recheck.rs`), the correctness tier for a repair's (`lane_tier`'s `red/tip.rs`), which names its `repair`.
pub const RECHECK: &str = "recheck";

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed
// The evidence that an entry `r` naming no change, filed at `filed`, is answered: the last run of its red tests on `staging`'s tip
// since the filing ([`RECHECK`]) was green. None where there is no such run or it was red.
fn recheck_evidence(dir: &Path, r: &Repair, filed: &str) -> Option<Value> {
    let last = crate::log::read(dir)
        .iter()
        .rfind(|l| l["event"] == RECHECK && l["repair"] == r.id.as_str())
        .cloned()?;
    let after = last["utc"].as_str().is_some_and(|u| u >= filed);
    (after && last["code"] == 0).then(|| {
        json!({"change": last["snapshot"], "copy": last["staging"], "green": last["attempt"], "on": ON_STAGING})
    })
}

// The evidence for every change of `r`, filed at `filed`, or each one missing.
fn evidence(dir: &Path, r: &Repair, filed: &str) -> Result<Vec<Value>, Vec<String>> {
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    if r.changes.is_empty() {
        if let Some(v) = recheck_evidence(dir, r, filed) {
            return Ok(vec![v]);
        }
    }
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

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done
// Whether an arbiter's repair `entry` asks nothing that a commit on main does not answer: it holds a ruling, and every unit of it is
// one the change's own standing answers ([`staged::unit_answered_by_its_change`], which the queue's offer reads too). The evidence
// still has to show that change. Refusing every arbiter's repair would leave open one ruled "resubmit, with no repair" whose change
// was put back by hand, and offer it to builders with nothing to apply. A `process-fault` unit, a `continue:` asking work of the
// change, or no unit to read, is still refused.
fn asks_no_process(entry: &Value) -> bool {
    entry["units"].as_array().is_some_and(|units| {
        !units.is_empty()
            && units
                .iter()
                .all(|u| u.as_str().is_some_and(staged::unit_answered_by_its_change))
    })
}

// How many changes were found where: `1 on origin/main`, `1 on staging`, or both counted. Evidence that names no base is main's (a
// `why` `main` entry's).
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
pub(crate) fn append(common: &Path, line: &Value) -> Result<std::path::PathBuf, String> {
    let file = common.join(karo_text::names::POOL_LOG);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
        .map_err(|e| format!("repair-moot: {}: {e}\n", file.display()))?;
    Ok(file)
}

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.fixup_ends_with_batch
// A FIX-UP WHOSE BATCH ENDED is moot on the ending alone, since the lane owes it nothing more. The moot line names the batch. Each done
// ref or task branch still at a commit the fix-up was handed in as is deleted and that commit parked at
// `refs/karo/fixup-ended/<batch>` (`folded::park`), so it is kept for a carry by hand. A repair already answered or never handed in parks
// nothing.
fn fixup_ended(common: &Path, entry: &Value, batch: &str, reason: &str, now: &str) -> Reply {
    let id = entry["repair"].as_str().unwrap_or_default();
    let pool = crate::log::pool(common);
    if karo_lane::lane_log::mooted(&pool, id).is_some() {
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
    let line = json!({"utc": now, "event": karo_lane::lane_log::MOOT, "repair_of": id, "moot": reason, "detail": tasks.join(","), "batch": batch, "changes": commits, "parked": parked});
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

// A FIX-UP FILED BY ITS BATCH'S END: the end of batch `batch` filed the stopped carry of its fix-up `id` as integrate repair `filed`
// (`lane_batch::fixup_carry::kept_or_filed`). That repair carries the commit now, so `id` is answered moot at `now` as [`fixup_ended`]
// answers it, its done refs parked, and nobody has to close it by hand. True where the moot line was written.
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

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases
// THE RUNNER'S ROUTINE MOOT (`crate::moves`): closes on `reason` at `now` every fix-up entry of the lane under `common` that leaves the
// session nothing to decide. All of these hold for it:
// - its batch has ended;
// - a done ref or a task branch still stands at one of its handed-in commits (with none, its carry spent them or a moot parked them);
// - every such commit is carried: a copy of its patch stands with its code on `origin/main` or `staging` ([`on_main`]), or the lane's
//   end carried it itself ([`by_lane_end`]). A commit no base carries may be lost work, so its entry is left to the session.
//
// Nearly every poll finds no ref standing and returns after that one read.
#[must_use]
pub fn routine(common: &Path, reason: &str, now: &str) -> Vec<Closed> {
    // Where the refs cannot be read, none counts as standing: nothing is closed, and the next poll asks again.
    let standing = karo_lane::task_refs::commits(common).unwrap_or_default();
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
            || karo_lane::lane_log::mooted(&pool, &id).is_some()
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

// The carry of the fix-up `sha` that the lane's end made itself, on `staging`, else on `origin/main`. Its patch-id may differ from the
// fix-up's, where `staging` changed the lines around it, so the test by patch can miss it; the mark the carry wrote in its subject does
// not (`karo_gate_task_base::carried`). The evidence says `by` `lane-end`. A copy reverted since still counts: the ejection that reverted
// it filed its own repair.
fn by_lane_end(dir: &Path, sha: &str) -> Option<Value> {
    let one = [sha.to_owned()];
    [(STAGING, ON_STAGING), (MAIN, ON_MAIN)]
        .into_iter()
        .find_map(|(rev, name)| {
            let copy = karo_gate_task_base::carried::copies(dir, rev, &one)
                .into_values()
                .next()?;
            Some(json!({"change": sha, "copy": copy, "on": name, "by": "lane-end"}))
        })
}

// `make repair-moot`: the entry `id` of the lane under `common` answered moot on `reason` at `now`, by the evidence the file's opening
// comment describes.
#[must_use]
pub fn moot(common: &Path, id: Option<&str>, reason: Option<&str>, now: &str) -> Reply {
    let id = id.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if id.is_empty() || !karo_base::escape::enough(reason) {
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
        // A commit since the filing that names the entry and cites a closing ruling answers it ([`cited`]).
        let filed = entry["utc"].as_str().unwrap_or_default();
        let open = repairs::open(common).into_iter().find(|r| r.id == id);
        if let Some((r, c)) = open.and_then(|r| cited::find(common, &r, filed).map(|c| (r, c))) {
            return cited::moot(common, &r, &c, reason, now);
        }
        return refuse(format!("repair-moot: {id} carries the round arbiter's ruling, which may ask what no commit on main answers (a unit not `accept:` nor a `continue:` saying no repair or no code change - a process-fault, a continue asking work of the change, or none to read), and no commit on staging or origin/main since its filing names {id} and cites a continue or accept ruling of the round arbiter (an ask:<trigger> a specs/?*/features/*/arbiter.jsonl records) - hand it out as make builder-next names it\n"), 1);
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
    let line = json!({"utc": now, "event": karo_lane::lane_log::MOOT, "repair_of": id, "moot": reason, "detail": format!("{} {}", r.key, r.tasks.join(",")), "changes": r.changes, "on_main": found, "handed": tasks});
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

// The key by which a moot line names a change, in place of `repair_of` ([`moot_change`]).
pub const CHANGE_OF: &str = "change_of";

const USAGE_C: &str = "repair-moot: make repair-moot C=<the ejected change's sha> REASON=\"<why the wait on it is moot, two words or more>\"\n";

// Whether a moot line of `pool` names the change `x` ([`moot_change`]).
#[must_use]
pub fn change_mooted(pool: &[Value], x: &str) -> bool {
    pool.iter().any(|l| {
        l["event"] == karo_lane::lane_log::MOOT
            && l[CHANGE_OF]
                .as_str()
                .is_some_and(|c| karo_lane::lane_log::names(x, c))
            && l["moot"].as_str().is_some_and(|m| !m.trim().is_empty())
    })
}

// A MOOT BY CHANGE: `make repair-moot C=<change> REASON=` answers, by the change itself, the correctness tier's wait on an ejected
// change (`lane_tier::snapshot::waits`). The repair cannot always be named or shown moot. A change the tripwire held for the round arbiter
// has an `eject` line with no repair, and one whose repair an arbiter's `accept` filed later is still reverted, so `R=`'s evidence
// refuses it. Without this, develop stops short of every hand-in built on such a change, with no way to move it.
//
// Any change the lane's log reads as ejected may be mooted so, and the reason is the session's word for it. It closes no repair entry
// (the queue reads `repair_of` alone), so an open repair of the change is still closed by `R=` or its hand-in. Refused, with nothing
// written: no change or a reason under two words (exit 2); a sha the repository does not hold, a change the lane has not ejected, or
// one already mooted so (exit 1).
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.lifted_by_repair
#[must_use]
pub fn moot_change(common: &Path, change: Option<&str>, reason: Option<&str>, now: &str) -> Reply {
    let change = change.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    if change.is_empty() || !karo_base::escape::enough(reason) {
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
    let lane_lines = karo_lane::lane_log::tail::rows(
        &common
            .join(karo_text::names::LANE_DIR)
            .join(karo_text::names::LANE_LOG),
    );
    if !karo_lane::lane_log::ejected(&full, &lane_lines) {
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
                    .is_some_and(|c| karo_lane::lane_log::names(&full, c))
        })
        .and_then(|l| l["repair"].as_str())
        .unwrap_or_default()
        .to_owned();
    let line = json!({"utc": now, "event": karo_lane::lane_log::MOOT, CHANGE_OF: full, "moot": reason, "repair": repair});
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

// `lane moot` in the clone's common directory `c`: `R=`, `REASON=`, `C=`, `BY=` and `RULING=` are read from `env`, and a ruling from
// `cwd`'s tree and the coordinator's.
#[must_use]
pub fn cli(c: &Path, cwd: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let (id, reason) = (env("R"), env("REASON"));
    let now = karo_gate_core::record::repo::utc_now();
    // `C=<change>` with no `R=`: the correctness tier's wait on an ejected change, answered by the change itself.
    if let Some(change) = env("C").filter(|_| id.as_deref().is_none_or(str::is_empty)) {
        return moot_change(c, Some(&change), reason.as_deref(), &now);
    }
    // `BY=<a hand-in's commit>`: the round arbiter's repair whose route that hand-in carried out.
    if let Some(by) = env("BY").filter(|b| !b.trim().is_empty()) {
        return carried::moot_by(c, id.as_deref(), reason.as_deref(), &by, &now);
    }
    // `RULING=ask:<trigger>`: a repair the round arbiter ruled moot, closed on that ruling.
    if let Some(ruling) = env("RULING").filter(|r| !r.trim().is_empty()) {
        return ruled::moot_ruled(c, cwd, id.as_deref(), reason.as_deref(), &ruling, &now);
    }
    moot(c, id.as_deref(), reason.as_deref(), &now)
}

#[cfg(test)]
mod tests;
