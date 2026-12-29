// `make tool-builds [FROM=] [TO=] [TSV=]`: the builder trees' tool builds of a window, and why those that a kept build could have spared
// were built all the same. The launcher (`scripts/gates/karo-gate.sh`) keeps the builds it makes of `develop` and `staging`, and a
// builder's tree whose edits do not touch a command's own crates can run a kept one in place of compiling its own. It can do so for the
// gate under a paperwork make (`count.rs`'s `PAPER`), whose builds are ROW D here, and for `karo-rust`, whose builds are ROW E.
//
// - The builds (`count.rs`): each builder tree's `tool-build` `Phase` line starting in the window and its slot wait, by binary and
//   make.
// - The builds of a tool the task had not changed (`count.rs`), a day and reason, which are to be none, and apart from them those a
//   builder gave a reason for, by task and reason.
// - Rows D and E (`classify.rs`): each classed by its task's edited crates and its tree's HEAD on develop.
// - Why each "only a crate it builds on edited" build still built (`leftover.rs`): the tools' build log's kept builds against its
//   HEAD's tool sources.
// - The kept-build runs (`kept.rs`): the launcher's line in the builders' transcripts.
//
// `--tsv <file>` writes one row per D and E build, its leftover class beside.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_check_rounds::checks::arbiter::epoch_iso;
use karo_gate_core::record::args::{parse, Spec};

use super::reply;
use crate::Reply;

pub mod classify;
pub mod count;
pub mod git;
pub mod kept;
pub mod leftover;

use classify::{History, Row, LEFT};
use leftover::Trees;

const USAGE: &str = "usage: karo-gate measure tool-builds --common <git common dir> [--from ISO] [--to ISO] [--projects <dir>] [--build-log <file>] [--tsv <file>]\n";
// The window when no `--from` is given: the day before `--to`.
const DAY: f64 = 86_400.0;
// The task commits are read from this long before the window: a task's commits may precede its builds.
// PROCESS: NONE (a reach of the measurement, no process decision)
const TASK_REACH: f64 = 7.0 * DAY;

// What the report reads: the event logs, the tree it reads manifests from, the tools' build log and the transcripts.
pub struct Inputs {
    pub events: PathBuf,
    pub root: PathBuf,
    pub build_log: PathBuf,
    pub projects: PathBuf,
}

// Every `*.jsonl` directly in the events directory: its feature and its text.
fn logs(events: &Path) -> Vec<(String, String)> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(events)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (
                count::feature_of(&name),
                std::fs::read_to_string(p).unwrap_or_default(),
            )
        })
        .collect()
}

// Each leftover row's class (`leftover.rs`), every other row's none.
fn leftovers<'a>(
    input: &Inputs,
    rows: &'a [Row],
    trees: &dyn Trees,
) -> Vec<(&'a Row, &'static str, Option<f64>)> {
    let kept = leftover::kept(&std::fs::read_to_string(&input.build_log).unwrap_or_default());
    rows.iter()
        .filter(|r| r.why == LEFT)
        .map(|r| {
            let (why, late) = leftover::why(r, &kept, &leftover::paths(&input.root, r), trees);
            (r, why, late)
        })
        .collect()
}

// One row per D and E build, its leftover class beside (`-` for none), and last why the launcher ran no kept build (`-` for a line that
// does not say).
#[must_use]
pub fn tsv(rows: &[Row], left: &[(&Row, &'static str, Option<f64>)]) -> String {
    let mut out = "kind\twhy\tleftover\tt0\ttree\tmake\tfeature\ttask\tbuild_s\tslot_wait_s\tcode\thead\ton_develop\ttask_crates\tkept_why\n".to_owned();
    for r in rows {
        let found = left
            .iter()
            .find(|(l, _, _)| std::ptr::eq(*l, r))
            .map_or("-", |l| l.1);
        let b = &r.build;
        let _ = writeln!(
            out,
            "{}\t{}\t{found}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{}\t{}\t{}\t{}\t{}",
            r.kind,
            r.why,
            b.t0,
            b.tree,
            if b.make.is_empty() { "(none)" } else { &b.make },
            b.feature,
            b.task,
            b.secs(),
            b.wait,
            b.code.map_or("-".to_owned(), |c| c.to_string()),
            r.head.as_deref().map_or("", |h| h.get(..10).unwrap_or(h)),
            r.on_develop.map_or("-", |d| if d { "yes" } else { "no" }),
            r.crates.iter().cloned().collect::<Vec<_>>().join(","),
            if b.kept_why.is_empty() {
                "-"
            } else {
                &b.kept_why
            }
        );
    }
    out
}

// The report's six sections, and the rows' table.
#[must_use]
pub fn report(
    input: &Inputs,
    window: (f64, f64),
    history: &dyn History,
    trees: &dyn Trees,
) -> (String, String) {
    let builds = count::read(&logs(&input.events), window);
    let rows = classify::classify(&builds, history);
    let left = leftovers(input, &rows, trees);
    let runs = kept::read(&input.projects, window);
    let out = format!(
        "== the builder trees' tool builds\n{}== builds of a tool the task had not changed (the bar: none)\n{}== such builds a builder gave a reason for (OWN_BUILD_OK)\n{}== rows D and E by class\n{}== why each '{LEFT}' build found no kept build\n{}== the kept-build runs the transcripts carry\n{}",
        count::table(&builds),
        count::needless(&builds),
        count::reasoned(&builds),
        classify::table(&rows),
        leftover::table(&left),
        kept::table(&runs)
    );
    (out, tsv(&rows, &left))
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}karo-gate measure tool-builds: error: {why}\n"),
        2,
    )
}

// `karo-gate measure tool-builds ...`, `root` the tree whose manifests are read, `home` where the build log and transcripts default
// from, `now` the window's end where no `--to` is given.
#[must_use]
pub fn cli(args: &[String], root: &Path, home: &Path, now: f64) -> Reply {
    let names = [
        "--common",
        "--from",
        "--to",
        "--projects",
        "--build-log",
        "--tsv",
    ];
    let p = match parse(args, &names.map(Spec::value)) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let to = at("--to").unwrap_or(now);
    let from = at("--from").unwrap_or(to - DAY);
    if from <= 0.0 || to <= from {
        return usage("--from and --to take ISO UTC stamps, --from the earlier");
    }
    let common = PathBuf::from(p.text("--common", ""));
    if !common.join("karo-events").is_dir() {
        return usage(&format!(
            "--common {}: no karo-events directory",
            common.display()
        ));
    }
    let or = |name: &str, dflt: PathBuf| match p.text(name, "") {
        "" => dflt,
        v => PathBuf::from(v),
    };
    let input = Inputs {
        events: common.join("karo-events"),
        root: root.to_path_buf(),
        build_log: or("--build-log", home.join(".cache/l7r-tools/build.log")),
        projects: or("--projects", home.join(".claude/projects")),
    };
    let g = git::Git::new(&common, from - TASK_REACH);
    let (out, table) = report(&input, (from, to), &g, &g);
    match p.text("--tsv", "") {
        "" => reply(out, String::new(), 0),
        path => match std::fs::write(path, table) {
            Ok(()) => reply(out, String::new(), 0),
            Err(e) => reply(
                out,
                format!("karo-gate measure tool-builds: --tsv {path}: {e}\n"),
                1,
            ),
        },
    }
}

#[cfg(test)]
mod tests;
