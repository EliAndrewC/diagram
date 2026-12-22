// `measure crate-split replay` (497 T26; 494 T41's `replay.py`): WHAT A COMMIT COMPILES, before a crate was split and after.
//
// - Each commit of `--rev`'s history since `--since` (no merges) that touched a `.rs` file under `--old`, the old crate's source
//   directory, outside any `tests` directory, is replayed. Before, it compiled the old crate whole.
// - After, each file touched is the crate's that holds the deepest part of its module path at `--layout` (by default `--rev`): of
//   `guards/x/y.rs`, a crate holding `src/guards/x.rs` or `src/guards/x/` before one holding only `src/guards/`; a tie, or a path no
//   crate holds (deleted since), is the crate whose `src` is `--old`'s own, the leaf, and is listed. The commit compiles those crates
//   and every crate built on them, through the `[dependencies]` of the crates' manifests at `--layout`.
// - A crate's lines are every line of its `src`'s `.rs` files at `--layout`, tests counted; the old crate's whole is their sum.
//   (494 T41's `replay.py` read them from its working tree as it stood, a few hundred lines short of the split's commit.)

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_gate_core::record::args::{parse, Spec};

use super::{output, Refused};

// One crate after the split: its directory, package name, the packages it depends on and its lines.
pub struct Crate {
    pub dir: String,
    pub name: String,
    pub deps: BTreeSet<String>,
    pub lines: u64,
}

impl Crate {
    // The name a report gives it: its directory's last part.
    fn label(&self) -> &str {
        self.dir.rsplit('/').next().unwrap_or(&self.dir)
    }
}

// A manifest's package name and the keys of its `[dependencies]`.
#[must_use]
pub fn manifest(text: &str) -> (String, BTreeSet<String>) {
    let (mut section, mut name, mut deps) = ("", String::new(), BTreeSet::new());
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
        } else if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            if section == "[package]" && key == "name" && name.is_empty() {
                value.trim().trim_matches('"').clone_into(&mut name);
            } else if section == "[dependencies]" && !key.is_empty() && !key.starts_with('#') {
                deps.insert(key.to_owned());
            }
        }
    }
    (name, deps)
}

// The crates built on `touched`, themselves included, by the dependencies' closure.
#[must_use]
pub fn built(crates: &[Crate], touched: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut out = touched.clone();
    loop {
        let more: Vec<usize> = (0..crates.len())
            .filter(|i| {
                !out.contains(i)
                    && out
                        .iter()
                        .any(|t| crates[*i].deps.contains(&crates[*t].name))
            })
            .collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

// The crate holding the deepest part of a module path (its parts, `.rs` dropped), or the leaf.
#[must_use]
pub fn home<S: std::hash::BuildHasher>(
    crates: &[Crate],
    held: &HashSet<String, S>,
    parts: &[&str],
    leaf: usize,
) -> usize {
    for k in (1..=parts.len()).rev() {
        let module = parts[..k].join("/");
        let holds = |c: &Crate| {
            let at = format!("{}/src/{module}", c.dir);
            held.contains(&at) || held.contains(&format!("{at}.rs"))
        };
        let holders: Vec<usize> = (0..crates.len()).filter(|i| holds(&crates[*i])).collect();
        match holders.as_slice() {
            [] => {}
            [one] => return *one,
            _ => return leaf,
        }
    }
    leaf
}

// What the replay reads of the repository.
pub struct Ask<'a> {
    pub repo: &'a Path,
    pub rev: &'a str,
    pub layout: &'a str,
    pub since: &'a str,
    pub old: &'a str,
}

fn git(repo: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo);
    cmd
}

// The crates at the layout: manifests and lines, and every path their `src` holds.
fn layout(ask: &Ask, dirs: &[String]) -> Result<(Vec<Crate>, HashSet<String>), Refused> {
    let srcs: Vec<String> = dirs.iter().map(|d| format!("{d}/src")).collect();
    let held: HashSet<String> = output(
        git(ask.repo)
            .args(["ls-tree", "-r", "-t", "--name-only", ask.layout, "--"])
            .args(&srcs),
    )?
    .lines()
    .map(str::to_owned)
    .collect();
    let counts = output(
        git(ask.repo)
            .args(["grep", "-c", "-e", "", ask.layout, "--"])
            .args(&srcs),
    )?;
    let mut crates = Vec::new();
    for dir in dirs {
        let (name, deps) = manifest(&output(
            git(ask.repo).args(["show", &format!("{}:{dir}/Cargo.toml", ask.layout)]),
        )?);
        let lines = counts
            .lines()
            .filter_map(|l| {
                l.strip_prefix(&format!("{}:", ask.layout))?
                    .rsplit_once(':')
            })
            .filter(|(path, _)| path.ends_with(".rs") && path.starts_with(&format!("{dir}/src/")))
            .filter_map(|(_, n)| n.parse::<u64>().ok())
            .sum();
        crates.push(Crate {
            dir: dir.clone(),
            name,
            deps,
            lines,
        });
    }
    Ok((crates, held))
}

// The tallies over the commits replayed.
#[derive(Default)]
struct Tally {
    commits: usize,
    crates: usize,
    lines: u64,
    touching: BTreeMap<usize, usize>,
    leaf_paths: BTreeMap<String, usize>,
}

// Each commit's touched files homed and its crates counted.
fn replay(
    ask: &Ask,
    crates: &[Crate],
    held: &HashSet<String>,
    leaf: usize,
) -> Result<Tally, Refused> {
    let old = format!("{}/", ask.old.trim_end_matches('/'));
    let log = output(git(ask.repo).args([
        "log",
        "--no-merges",
        "--since",
        ask.since,
        "--format=%x00%h",
        "--name-only",
        ask.rev,
        "--",
        &old,
    ]))?;
    let mut tally = Tally::default();
    for commit in log.split('\0').skip(1) {
        let mut touched = BTreeSet::new();
        for path in commit.lines().skip(1) {
            let Some(rel) = path.strip_prefix(&old).and_then(|p| p.strip_suffix(".rs")) else {
                continue;
            };
            let parts: Vec<&str> = rel.split('/').collect();
            if parts.contains(&"tests") {
                continue;
            }
            let at = home(crates, held, &parts, leaf);
            if at == leaf {
                *tally.leaf_paths.entry(rel.to_owned()).or_default() += 1;
            }
            touched.insert(at);
        }
        if touched.is_empty() {
            continue;
        }
        for t in &touched {
            *tally.touching.entry(*t).or_default() += 1;
        }
        let all = built(crates, &touched);
        tally.commits += 1;
        tally.crates += all.len();
        tally.lines += all.iter().map(|i| crates[*i].lines).sum::<u64>();
    }
    Ok(tally)
}

// The replay's report.
fn report(ask: &Ask, crates: &[Crate], tally: &Tally) -> String {
    let whole: u64 = crates.iter().map(|c| c.lines).sum();
    let each = |f: &dyn Fn(&Crate) -> String| {
        crates
            .iter()
            .map(|c| format!("{} {}", c.label(), f(c)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out = format!(
        "lines at {}: {}; whole {whole}\n",
        ask.layout,
        each(&|c| c.lines.to_string())
    );
    let on = |c: &Crate| {
        let users: Vec<&str> = crates
            .iter()
            .filter(|u| u.deps.contains(&c.name))
            .map(Crate::label)
            .collect();
        format!("[{}]", users.join(" "))
    };
    let _ = writeln!(out, "built on each: {}", each(&on));
    if tally.commits == 0 {
        return out
            + &format!(
                "no commit of {} since {} touched a source file of {}\n",
                ask.rev, ask.since, ask.old
            );
    }
    let touching: Vec<String> = tally
        .touching
        .iter()
        .map(|(i, n)| format!("{} {n}", crates[*i].label()))
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "counts far under 2^52")]
    let (n, crates_read, lines, before) = (
        tally.commits as f64,
        tally.crates as f64,
        tally.lines as f64,
        whole.max(1) as f64,
    );
    let _ = writeln!(
        out,
        "{} commits touched a source file of {}; commits touching each: {}",
        tally.commits,
        ask.old,
        touching.join(", ")
    );
    let mean = lines / n;
    let _ = writeln!(
        out,
        "before: 1 crate, {whole} lines a commit; after: a mean of {:.2} crates, {mean:.0} lines ({:.0}%)",
        crates_read / n,
        100.0 * mean / before
    );
    let leaf: Vec<String> = tally
        .leaf_paths
        .iter()
        .map(|(p, n)| format!("{p} {n}"))
        .collect();
    out + &format!("counted as the leaf's: {}\n", leaf.join(", "))
}

// `replay --repo --rev [--layout] --since --old --crates <dir>...`.
pub fn cli(args: &[String]) -> Result<String, Refused> {
    let specs = [
        Spec::value("--repo"),
        Spec::value("--rev"),
        Spec::value("--layout"),
        Spec::value("--since"),
        Spec::value("--old"),
        Spec::list("--crates"),
    ];
    let p = parse(args, &specs).map_err(Refused::Usage)?;
    let rev = p.text("--rev", "");
    let ask = Ask {
        repo: Path::new(p.text("--repo", ".")),
        rev,
        layout: p.text("--layout", rev),
        since: p.text("--since", ""),
        old: p.text("--old", "").trim_end_matches('/'),
    };
    let dirs: Vec<String> = p
        .list("--crates")
        .iter()
        .map(|d| d.trim_end_matches('/').to_owned())
        .collect();
    if rev.is_empty() || ask.since.is_empty() || ask.old.is_empty() || dirs.is_empty() {
        return Err(Refused::Usage(
            "replay takes --rev, --since, --old and --crates".to_owned(),
        ));
    }
    let leaf = dirs
        .iter()
        .position(|d| format!("{d}/src") == ask.old)
        .ok_or_else(|| {
            Refused::Usage(format!("--old {} is no --crates directory's src", ask.old))
        })?;
    let (crates, held) = layout(&ask, &dirs)?;
    let tally = replay(&ask, &crates, &held, leaf)?;
    Ok(report(&ask, &crates, &tally))
}
