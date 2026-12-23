// The replay: the telling of `rust/gate/crates/rustc/src/rustc/kept/alone.rs` replayed over a window's one-crate builds, checks and
// pre-warm builds, each tree's contents read from its reflog (`contents.rs`), by two rules:
//
// - THE OLD RULE, kept for the comparison: a crate's own key (the workspace files, its manifest, and when either last moved), and a key
//   for each path dependency, kept by a green build of the family. A build told wide that compiled one crate is tallied by the first
//   reason that stood.
// - THE NEW RULE, the one the telling follows: in place of the crate's own key, a key for each dependency line of a manifest, kept by
//   any green build of the family, and a crate's own build keeps its library's key too. It is tallied against what each build compiled.
//
// The telling leaves a crate's tests and notes out of its key. The replay counts them under both rules, so it tells some builds wide
// that the telling would not. It does not see an edit never built, nor a unit the cache sweep dropped. A tree whose reflog is gone is
// left out, and said.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use super::contents::{self, closure, key, manifest, Contents, Deps};
use super::{compiled, secs, stamp, tells, waited, Line, Tally, Trees};
use crate::measure::tool_builds::git::reflog;

// How many of the wrongly told are listed for each class.
// PROCESS: NONE (a measurement's listing length)
const WRONG_LISTED: usize = 10;

// What the replay reads of git: a tree's HEAD moves, oldest first (none where its tree is gone), a commit's files under
// `contents::READ` (each path and its blob) and a blob's text.
pub trait Repo {
    fn moves(&self, tree: &str) -> Option<Vec<(f64, String)>>;
    fn files(&self, commit: &str) -> Vec<(String, String)>;
    fn blob(&self, id: &str) -> String;
}

// git over the common directory, each tree's reflog its `worktrees/<tree>/logs/HEAD`.
pub struct Git {
    dir: PathBuf,
}

impl Git {
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
        }
    }

    fn git(&self, args: &[&str]) -> String {
        Command::new("git")
            .arg("--git-dir")
            .arg(&self.dir)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    }
}

impl Repo for Git {
    fn moves(&self, tree: &str) -> Option<Vec<(f64, String)>> {
        let log = self.dir.join("worktrees").join(tree).join("logs/HEAD");
        std::fs::read_to_string(log).ok().map(|t| reflog(&t))
    }

    fn files(&self, commit: &str) -> Vec<(String, String)> {
        let mut args = vec!["ls-tree", "-r", commit, "--"];
        args.extend(contents::READ);
        self.git(&args)
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter_map(|(meta, p)| {
                Some((p.to_owned(), meta.split_whitespace().nth(2)?.to_owned()))
            })
            .collect()
    }

    fn blob(&self, id: &str) -> String {
        self.git(&["cat-file", "blob", id])
    }
}

// The commits' contents and the manifests' parses, each read once.
struct Reader<'a> {
    repo: &'a dyn Repo,
    commits: HashMap<String, Rc<Contents>>,
    manifests: HashMap<(String, String), Rc<Deps>>,
}

impl Reader<'_> {
    fn at(&mut self, commit: &str) -> Rc<Contents> {
        if !self.commits.contains_key(commit) {
            let (repo, cache) = (self.repo, &mut self.manifests);
            let made = contents::of(&repo.files(commit), |blob, dir| {
                let k = (blob.to_owned(), dir.to_owned());
                Rc::clone(
                    cache
                        .entry(k)
                        .or_insert_with(|| Rc::new(manifest(&repo.blob(blob), dir))),
                )
            });
            self.commits.insert(commit.to_owned(), Rc::new(made));
        }
        Rc::clone(&self.commits[commit])
    }
}

// The moves the window reads: the last at or before its start, and every one after.
#[must_use]
pub fn heads(mut moves: Vec<(f64, String)>, lo: f64) -> Vec<(f64, String)> {
    moves.sort_by(|x, y| x.0.total_cmp(&y.0));
    let keep: Vec<bool> = (0..moves.len())
        .map(|k| moves.get(k + 1).is_none_or(|n| n.0 > lo))
        .collect();
    moves
        .into_iter()
        .zip(keep)
        .filter_map(|(m, k)| k.then_some(m))
        .collect()
}

// A unit's place: the family (`gate`, `guard`, ...), the crate or dependency line, and the step (`test` or `check`).
type Unit = (String, String, &'static str);

// What the replay found of one build: its step, its family, why the old rule told it wide (none: short), the path crates it needs, those
// whose key did not stand, those of them whose library key did not either (`late`), and the dependency lines whose key did not stand
// (`miss`); each needed crate's key over the crates below it (`us`).
struct Verdict {
    step: &'static str,
    fam: String,
    why: Option<&'static str>,
    need: BTreeSet<String>,
    bad: BTreeSet<String>,
    late: BTreeSet<String>,
    miss: BTreeSet<String>,
    us: HashMap<String, u64>,
}

// One tree's state through the window: when the workspace files, each crate's files and its manifest last moved, the commit it
// stands on, and the keys its green builds kept.
#[derive(Default)]
struct Tree {
    base_moved: f64,
    moved: HashMap<String, f64>,
    manifest_moved: HashMap<String, f64>,
    cur: Option<Rc<Contents>>,
    edited: HashMap<String, f64>,
    own: HashMap<(String, &'static str), (u64, String, f64)>,
    unit: HashMap<Unit, (u64, u64, f64)>,
    lib: HashMap<Unit, (u64, u64, f64)>,
    out: HashMap<Unit, (u64, f64)>,
}

fn get(m: &HashMap<String, f64>, k: &str) -> f64 {
    m.get(k).copied().unwrap_or(0.0)
}

impl Tree {
    // HEAD's moves up to `t` taken: what each moved, and the commit it stands on.
    fn advance(&mut self, heads: &[(f64, String)], hi: &mut usize, t: f64, reader: &mut Reader) {
        while let Some((w, h)) = heads.get(*hi).filter(|m| m.0 <= t) {
            *hi += 1;
            let n = reader.at(h);
            if let Some(o) = &self.cur {
                if o.base != n.base {
                    self.base_moved = *w;
                }
                for (d, k) in &n.crates {
                    if o.crates.get(d) != Some(k) {
                        self.moved.insert(d.clone(), *w);
                    }
                    if o.manifests.get(d) != n.manifests.get(d) {
                        self.manifest_moved.insert(d.clone(), *w);
                    }
                }
            }
            self.cur = Some(n);
        }
    }

    // A crate's key: its files, and when a build last showed it edited (`record`).
    fn sig(&self, c: &Contents, x: &str) -> (u64, u64) {
        (
            c.crates.get(x).copied().unwrap_or(0),
            get(&self.edited, x).to_bits(),
        )
    }

    // The key over `x` and the crates below it, and the last time any of them or the workspace moved.
    fn below(&self, c: &Contents, x: &str) -> (u64, f64) {
        let mut all = closure(&c.deps, x, false);
        all.insert(x.to_owned());
        let k = key(all.iter().map(|y| (y, self.sig(c, y))).collect::<Vec<_>>());
        let t = all.iter().fold(self.base_moved, |m, y| {
            m.max(get(&self.moved, y)).max(get(&self.edited, y))
        });
        (k, t)
    }

    #[expect(
        clippy::many_single_char_names,
        reason = "the reading's own short names, each said at its binding"
    )]
    fn judge(&self, r: &Line, c: &Contents) -> Option<Verdict> {
        let d = r.crates.first()?;
        let man = c.manifests.get(d)?;
        let step = if r.step == "check" { "check" } else { "test" };
        let fam = d.split('/').nth(1).unwrap_or_default().to_owned();
        let need = closure(&c.deps, d, true);
        let (mut bad, mut late, mut us) = (BTreeSet::new(), BTreeSet::new(), HashMap::new());
        for x in &need {
            let (k, t) = self.below(c, x);
            let unit = (fam.clone(), x.clone(), step);
            let holds = |m: &HashMap<Unit, (u64, u64, f64)>| {
                m.get(&unit)
                    .is_some_and(|s| s.0 == c.base && s.1 == k && t < s.2)
            };
            if !holds(&self.unit) {
                bad.insert(x.clone());
                if !holds(&self.lib) {
                    late.insert(x.clone());
                }
            }
            us.insert(x.clone(), k);
        }
        let miss = c.deps[d]
            .all_lines
            .iter()
            .filter(|x| !self.out_stands(&(fam.clone(), (*x).clone(), step), c.base))
            .cloned()
            .collect();
        let why = match self.own.get(&(d.clone(), step)) {
            None => Some("no record of its own"),
            Some(k) if k.0 != c.base => Some("a workspace file moved"),
            Some(k) if k.1 != *man => Some("its manifest moved"),
            Some(k) if self.base_moved.max(get(&self.manifest_moved, d)) >= k.2 => {
                Some("a file time")
            }
            _ if !bad.is_empty() => Some("a dependency"),
            _ => None,
        };
        Some(Verdict {
            step,
            fam,
            why,
            need,
            bad,
            late,
            miss,
            us,
        })
    }

    fn out_stands(&self, unit: &Unit, base: u64) -> bool {
        self.out
            .get(unit)
            .is_some_and(|o| o.0 == base && self.base_moved < o.1)
    }

    // A green build's keys kept. A test build that compiled something though every key stood shows that its crate was edited since: the
    // reflog holds no uncommitted edit, so the crate is marked as edited just before the build.
    fn record(&mut self, r: &Line, c: &Contents, v: &Verdict) {
        let Some(d) = r.crates.first().filter(|_| r.code == Some(0)) else {
            return;
        };
        if v.step == "test" && r.compiled.is_some_and(|n| n != 0) && v.why.is_none() {
            self.edited.insert(d.clone(), r.a - 1.0);
        }
        let unit = |x: &str| (v.fam.clone(), x.to_owned(), v.step);
        self.own
            .insert((d.clone(), v.step), (c.base, c.manifests[d].clone(), r.a));
        for x in &v.bad {
            self.unit.insert(unit(x), (c.base, v.us[x], r.a));
        }
        let own_lib = self.below(c, d).0;
        self.lib.insert(unit(d), (c.base, own_lib, r.a));
        let mut lines = c.deps[d].all_lines.clone();
        for y in &v.need {
            lines.extend(c.deps[y].lines.iter().cloned());
        }
        for x in lines {
            if !self.out_stands(&unit(&x), c.base) {
                self.out.insert(unit(&x), (c.base, r.a));
            }
        }
    }
}

#[derive(Default)]
struct Replay {
    gone: Vec<String>,
    agree: Tally,
    told_one: Tally,
    rule: Tally,
    wrong: BTreeMap<Vec<String>, Vec<String>>,
}

impl Replay {
    fn tree(&mut self, name: &str, ev: &[Line], heads: &[(f64, String)], reader: &mut Reader) {
        let (mut st, mut hi) = (Tree::default(), 0);
        for (i, r) in ev.iter().enumerate() {
            st.advance(heads, &mut hi, r.a, reader);
            let Some(c) = st.cur.clone() else {
                continue;
            };
            if r.crates.len() != 1 || !matches!(r.step.as_str(), "build" | "check" | "prewarm") {
                continue;
            }
            let Some(v) = st.judge(r, &c) else {
                continue;
            };
            let near = &ev[..(i + 3).min(ev.len())];
            if let Some(tell) = near
                .iter()
                .rev()
                .find(|x| tells(x, r))
                .filter(|_| r.step != "prewarm")
            {
                self.tally(name, ev, r, tell, &v);
            }
            st.record(r, &c, &v);
        }
    }

    #[expect(
        clippy::many_single_char_names,
        reason = "the reading's own short names, each said at its binding"
    )]
    fn tally(&mut self, tree: &str, ev: &[Line], r: &Line, tell: &Line, v: &Verdict) {
        let ww = waited(ev, r);
        let wide = tell.code == Some(1);
        let told = if wide { "told wide" } else { "told short" };
        let replay = if v.why.is_some() {
            "replay wide"
        } else {
            "replay short"
        };
        self.agree.add(&[told, replay], 0.0);
        let n = r.compiled;
        if wide && n == Some(1) {
            let deps = if v.bad.is_empty() {
                "every dependency stands"
            } else {
                "a dependency does not"
            };
            self.told_one.add(
                &[
                    &r.step,
                    v.why.unwrap_or("none: the replay tells it short"),
                    deps,
                ],
                ww,
            );
        }
        let short = v.late.is_empty() && v.miss.is_empty();
        let logged = format!(
            "logged {}",
            tell.code.map_or("?".to_owned(), |c| c.to_string())
        );
        let rule = if short {
            "new rule short"
        } else {
            "new rule wide"
        };
        let k = [r.step.as_str(), rule, &logged, &compiled(n)];
        self.rule.add(&k, ww);
        let (at, d) = (stamp(&r.t0, 19), &r.crates[0]);
        let row = if short && n.unwrap_or(0) > 1 {
            format!(
                "{at} {tree} {d} compiled {} {}",
                n.unwrap_or(0),
                secs(r.b - r.a - ww)
            )
        } else if !short && n == Some(1) && wide {
            let two =
                |s: &BTreeSet<String>| s.iter().take(2).cloned().collect::<Vec<_>>().join(", ");
            format!(
                "{at} {tree} {d} late [{}] missing [{}]",
                two(&v.late),
                two(&v.miss)
            )
        } else {
            return;
        };
        self.wrong
            .entry(k.map(str::to_owned).to_vec())
            .or_default()
            .push(row);
    }

    fn render(&self) -> String {
        let mut out = "== the replay: each tree's contents from its reflog\n".to_owned();
        for g in &self.gone {
            let _ = writeln!(out, "left out, its tree gone: {g}");
        }
        out += "--- the logged telling against the replay's (count)\n";
        for (k, (n, _)) in &self.agree.0 {
            let _ = writeln!(out, "{n:>6}  {}", k.join(" | "));
        }
        out += "--- told wide, compiled one: the replay's reason, and whether every path dependency's key stood (count, minutes waited)\n";
        out += &self.told_one.table(true);
        let (n, w) = self.told_one.sum(|_| true);
        let _ = writeln!(out, "all {n}, {:.0} min", w / 60.0);
        out += "--- 497 T46's rule: a key each dependency line kept by any build of the family, a crate's own build keeping its library's\n";
        out += &self.rule.table(false);
        let _ = writeln!(
            out,
            "--- told by the rule against what it compiled (first {WRONG_LISTED} a class)"
        );
        for (k, rows) in &self.wrong {
            let _ = writeln!(out, "{}", k.join(" | "));
            for r in rows.iter().take(WRONG_LISTED) {
                let _ = writeln!(out, "   {r}");
            }
        }
        out
    }
}

// The replay's report over the window's lines by tree, starting at `lo`.
#[must_use]
pub fn report(trees: &Trees, lo: f64, repo: &dyn Repo) -> String {
    let mut reader = Reader {
        repo,
        commits: HashMap::new(),
        manifests: HashMap::new(),
    };
    let mut rep = Replay::default();
    for (t, ev) in trees {
        match repo.moves(t) {
            Some(moves) => rep.tree(t, ev, &heads(moves, lo), &mut reader),
            None => rep.gone.push(format!("{t} {} lines", ev.len())),
        }
    }
    rep.render()
}
