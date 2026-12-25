// What a take (`make builder-tree`) answers before any tree is touched: the tree the tasks already hold, or why none is handed
// out yet - commits of the clone's own that a builder's base would lack, or the task's own done commit not yet carried.

use l7r_base::builder_pool::Tree;
use l7r_gate_core::Reply;
use l7r_paths::coordinator;

use super::{holds, refused, text, Env, Pool};
use crate::{git, reply};

// Why the clone's own commits hold a handout, none where they do not. A hand-in applies onto `origin/main`, so a tree handed out
// on a clone HEAD ahead of it would build on work - a filed task's plan stub, say - that the hand-in's base lacks. The refusal
// gives the count of the clone's commits that `origin/main` lacks, with the push that sends them, or says that `origin/main`
// cannot be read. It is read from the clone's own copy with no fetch: a push that lands moves that copy for every tree, and a
// fetch would cost each handout a round over the network.
//
// At `staged` the coordinator never pushes to main: its commits go onto `staging` by `make file-staged`, so what counts there is
// what `staging` lacks ([`unfiled`]).
pub(super) fn unpushed(p: &Pool, env: &Env) -> Option<String> {
    if !env.origin {
        return None;
    }
    if env.staged {
        return unfiled(p, env);
    }
    let (rc, out) = git(&p.clone, &["rev-list", "--count", "origin/main..HEAD"]);
    let n = text(&out);
    if rc != Some(0) {
        return Some(format!("builder-tree: refused - no tree handed out: origin/main cannot be read in {} (git rev-list origin/main..HEAD failed), and from phase 2's base (hand-in-base origin or staged, 461 D13) a handout waits until the clone's HEAD holds nothing origin/main lacks: git -C {} fetch origin, then make builder-tree again\n", p.clone.display(), p.clone.display()));
    }
    (n != "0").then(|| format!("builder-tree: refused - no tree handed out: the clone's HEAD holds {n} commit(s) origin/main lacks, and from phase 2's base (hand-in-base origin or staged, 461 D13) a builder's hand-in applies onto origin/main, which would lack them - push them first: {}/scripts/sync-with-main.sh done, then make builder-tree again\n", p.clone.display()))
}

// What a take answers before any tree is touched: the tree the tasks already hold, or why none is handed out yet.
pub(super) fn settled(
    p: &Pool,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Option<Reply> {
    if let Some(t) = trees.iter().find(|t| holds(t, tasks, feature)) {
        return Some(reply(
            format!("{}\n", t.tree.display()),
            format!(
                "builder-tree: {} already holds it (since {})\n",
                t.holder(),
                t.since
            ),
            0,
        ));
    }
    // first, what the clone's settings refuse (`env.knobs`): the old variable given, or a start base not yet built. Then the
    // clone's own commits. Last, the task's own done commit not yet carried: the handout builds on it (`crate::dones::build_on`),
    // or, with no program known that could apply it, waits, since the next builder would otherwise start without it
    let knobs = (!env.knobs.is_empty()).then(|| {
        format!(
            "builder-tree: refused - no tree handed out: {}\n",
            env.knobs
        )
    });
    if let Some(why) = knobs
        .or_else(|| noted(p, env, unpushed(p, env)))
        .or_else(|| crate::dones::handout_waits(p, tasks, feature, env))
    {
        return Some(refused(why));
    }
    None
}

// [`unpushed`]'s answer `why`, recorded. It is about the clone, not the task picked, so every take meets it until `staging` or
// `origin/main` moves. It is therefore recorded against those tips (`l7r_lane::clone_refused`), where the Stop guard for an idle
// pool reads it and names it once, in place of a pick that no handout serves. A take that passes the check clears it. Where
// `env.origin` is unset nothing is checked and nothing recorded. A record that cannot be written costs only one needless block at
// that Stop.
fn noted(p: &Pool, env: &Env, why: Option<String>) -> Option<String> {
    if env.origin {
        let _ = match &why {
            Some(w) => l7r_lane::clone_refused::record(&p.common, w),
            None => l7r_lane::clone_refused::clear(&p.common),
        };
    }
    why
}

// [`unpushed`] at `staged`: the clone's commits that `refs/heads/staging` lacks, with the `make file-staged` that files them.
//
// At a `develop` start none of them refuses a handout. The tree is checked out at `develop`'s tip, or `staging`'s (`base.rs`),
// never at the clone's HEAD, and the hand-in applies onto `staging`, so no unfiled commit reaches a builder's tree or its
// hand-in; to refuse would stop all dispatch at every commit the coordinator makes. [`filing`] then says whether the handout
// files them. Off a `develop` start the tree stands at the clone's HEAD, so every commit counts but a held spec draft
// ([`drafts`]).
// PROCESS: `POOL_TREES_KEPT_BUSY.unfiled_commits_hold_no_tree`
fn unfiled(p: &Pool, env: &Env) -> Option<String> {
    let (rc, out) = git(
        &p.clone,
        &["rev-list", "--count", "refs/heads/staging..HEAD"],
    );
    let n = text(&out);
    if rc != Some(0) {
        return Some(format!("builder-tree: refused - no tree handed out: refs/heads/staging cannot be read in {} (git rev-list refs/heads/staging..HEAD failed), and at hand-in-base staged a handout waits until staging holds the clone's HEAD: make tiers-init in the clone, then make builder-tree again\n", p.clone.display()));
    }
    if env.develop {
        return None;
    }
    let n = drafts(p).map_or(n, |left| left.to_string());
    (n != "0").then(|| format!("builder-tree: refused - no tree handed out: the clone's HEAD holds {n} commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator's commits reach a builder only through staging and develop - file them: make file-staged MSG=\"<subject>\" in {}, then make builder-tree again\n", p.clone.display()))
}

// What a `develop` handout's filing of the clone's HEAD onto `staging` (`base.rs`) may carry: Ok with the count of the clone's
// own commits it carries, or Err with the line saying that it files nothing.
//
// It may carry merges of main, and the clone's own commits whose every path is a spec or coordinator file ([`fileable`]), such as
// a spec cycle's. A commit of the clone's own ([`own`]) that changes anything else is the session's to file under its own
// subject: a HEAD that carries one is not filed, and it is named with its paths beside the one command. Neither is a HEAD whose
// commits cannot be read. The filing runs in the held tree and takes committed work alone, so the clone's uncommitted files -
// another agent's draft - are never read or touched.
// PROCESS: `POOL_TREES_KEPT_BUSY.unfiled_commits_hold_no_tree`
pub(super) fn filing(p: &Pool) -> Result<usize, String> {
    let file = format!(
        "the tree stands at the tip without them (501 T16) - file them: make file-staged MSG=\"<subject>\" in {}\n",
        p.clone.display()
    );
    let Some(own) = own(p) else {
        return Err(format!("builder-tree: the clone's HEAD is not filed onto staging: its own commits cannot be read; {file}"));
    };
    let kept: Vec<&Own> = own.iter().filter(|c| !c.fileable()).collect();
    if kept.is_empty() {
        return Ok(own.len());
    }
    let named = kept
        .iter()
        .map(|c| format!("{} {}", c.short, c.code.join(" ")))
        .collect::<Vec<_>>()
        .join("; ");
    Err(format!("builder-tree: the clone's HEAD is not filed onto staging: it holds {} commit(s) of its own changing a file no handout files, only spec and coordinator files being filed for it ({named}); {file}", kept.len()))
}

// Off a `develop` start, the count of the clone's commits with held spec drafts left out. The settings allow `staged` with a
// start base of `origin`, and `make tiers-origin` passes through that pair. There nothing files the clone's HEAD at a handout, so
// a spec draft that `make file-staged` holds back until its review passes would refuse every handout until then. A commit is left
// out where every path of it that `staging` lacks lies in a spec directory: no build reads it, the brief reads the task's line
// from `staging`, and the builder's hand-in carries its own changes, never the draft. A merge and any other commit still count.
// None where the commits cannot be read, and then every commit counts.
//
// They are counted by content ([`crate::lacked::lacking`], as `make file-staged` counts), not by `staging..HEAD`. While a draft
// is held, each filing gives `staging` a copy of the filing and leaves the clone on commits of its own, so that range would go on
// growing though `staging` holds their changes.
fn drafts(p: &Pool) -> Option<usize> {
    let lacked = crate::lacked::lacking(&p.clone, "refs/heads/staging", "HEAD").ok()?;
    Some(
        lacked
            .iter()
            .filter(|c| c.merge || !c.paths.iter().all(|f| spec_dir(f)))
            .count(),
    )
}

// Whether `rel` lies in a spec directory: a file of a feature, or a standalone task's, wherever the feature's folder stands.
fn spec_dir(rel: &str) -> bool {
    use l7r_records::features::lookup::{read, Unit};
    read(rel).is_some_and(|r| !r.file.is_empty() || matches!(r.unit, Unit::Standalone(_)))
}

// A commit of the clone's own that `staging` lacks: its short sha and the paths it changes that are not [`fileable`].
pub(super) struct Own {
    short: String,
    code: Vec<String>,
}

impl Own {
    // Whether the handout files it with the clone's HEAD: every path it changes is a spec or coordinator file.
    fn fileable(&self) -> bool {
        self.code.is_empty()
    }
}

// Whether a path that an own commit changes is one the handout files for the coordinator, the same paths as file-staged's: the
// coordinator's kept files ([`l7r_paths::coordinator::kept_path`]) and anything in a spec directory. Every other path is the
// session's to file by hand.
fn fileable(rel: &str) -> bool {
    coordinator::kept_path(rel) || spec_dir(rel)
}

// The clone's own commits that `staging` lacks: neither it nor `origin/main` holds them, merges left out (`--no-merges`; a commit
// the session made under a merge is itself no merge, so it still counts). None where `origin/main` or a commit cannot be read.
//
// A path whose change `staging` already holds does not count ([`lacks`]). While a spec draft is held back, a filing gives
// `staging` a commit of its own and leaves the clone's HEAD where it stood, so the clone's commits stay unreachable from
// `staging` though their changes are there.
fn own(p: &Pool) -> Option<Vec<Own>> {
    let (rc, out) = git(
        &p.clone,
        &[
            "rev-list",
            "--no-merges",
            "HEAD",
            "^refs/heads/staging",
            "^refs/remotes/origin/main",
        ],
    );
    let listed = (rc == Some(0)).then(|| text(&out));
    let renames = Renames::new();
    listed.and_then(|listed| {
        listed
            .lines()
            .filter(|l| !l.is_empty())
            .map(|sha| {
                let (rc, paths) = git(
                    &p.clone,
                    &[
                        "diff-tree",
                        "--no-commit-id",
                        "--no-renames",
                        "--name-only",
                        "-r",
                        "-z",
                        sha,
                    ],
                );
                let code: Vec<String> = String::from_utf8_lossy(&paths)
                    .split('\0')
                    .filter(|f| !f.is_empty() && !fileable(f))
                    .map(str::to_owned)
                    .collect();
                (rc == Some(0))
                    .then(|| lacks(p, sha, code, &renames))
                    .flatten()
                    .map(|code| Own {
                        short: sha.get(..10).unwrap_or(sha).to_owned(),
                        code,
                    })
            })
            .collect()
    })
}

// Of `code`, the paths commit `sha` changes, those whose change `refs/heads/staging` lacks: none where `code` is empty; None
// where the two cannot be compared.
fn lacks(p: &Pool, sha: &str, code: Vec<String>, renames: &Renames) -> Option<Vec<String>> {
    if code.is_empty() {
        return Some(code);
    }
    let mut args = vec![
        "diff",
        "--no-renames",
        "--name-only",
        "-z",
        "refs/heads/staging",
        sha,
        "--",
    ];
    args.extend(code.iter().map(String::as_str));
    let (rc, out) = git(&p.clone, &args);
    (rc == Some(0)).then(|| {
        String::from_utf8_lossy(&out)
            .split('\0')
            .filter(|f| !f.is_empty() && !holds_change(p, sha, f, renames))
            .map(str::to_owned)
            .collect()
    })
}

// Whether `staging` holds the commit's change to `path`, though not its whole copy. A file `staging` has moved on from since the
// commit differs from the commit's snapshot for good, so to ask for the same content would count the commit for ever. Any of
// three is enough:
//
// - `staging` once held the commit's very blob ([`held_blob`]), a later commit there having rewritten it;
// - the change from the commit's parent only adds lines, each of them a line `staging` holds ([`holds_lines`]), as in a file that
//   is only appended to;
// - the clone's tip and `staging`'s hold the same `path` ([`same_at_tips`]).
// The last is asked first, since it is two lookups where each of the others walks `staging`'s whole history, seconds a path.
//
// PROCESS: GUESS - lines compared as a set, not in order.
fn holds_change(p: &Pool, sha: &str, path: &str, renames: &Renames) -> bool {
    same_at_tips(p, path) || held_blob(p, sha, path) || holds_lines(p, sha, path, renames)
}

// Whether the clone's tip and `staging`'s tip hold `path` as the same blob, or neither holds it. Where several commits of the
// clone edited one file in turn and `staging` took the last copy by its content, the lines the earlier ones wrote stand nowhere
// on `staging`. The trees are compared, not the changes replayed: whatever a commit did to `path`, the clone then has nothing
// there that `staging` lacks.
// PROCESS: GUESS - the tip of the clone's HEAD, not of the commit's own line.
fn same_at_tips(p: &Pool, path: &str) -> bool {
    let blob = |rev: &str| {
        let (code, out) = git(
            &p.clone,
            &["rev-parse", "-q", "--verify", &format!("{rev}:{path}")],
        );
        (code == Some(0)).then(|| String::from_utf8_lossy(&out).trim().to_owned())
    };
    blob("HEAD") == blob("refs/heads/staging")
}

// Whether `refs/heads/staging`'s history of `path` ever held the blob commit `sha` has there.
fn held_blob(p: &Pool, sha: &str, path: &str) -> bool {
    let (named, blob) = git(&p.clone, &["rev-parse", &format!("{sha}:{path}")]);
    let blob = String::from_utf8_lossy(&blob).trim().to_owned();
    let (logged, raw) = git(
        &p.clone,
        &[
            "log",
            "--raw",
            "--no-abbrev",
            "--format=",
            "refs/heads/staging",
            "--",
            path,
        ],
    );
    named == Some(0)
        && logged == Some(0)
        && !blob.is_empty()
        && String::from_utf8_lossy(&raw)
            .lines()
            .any(|l| l.split_whitespace().nth(3) == Some(blob.as_str()))
}

// Whether commit `sha` adds lines to `path` and removes none, and `staging` holds each line it adds: in its copy of the file or,
// where it has none under any name, in any file of its tip ([`anywhere`]), blank lines passed over.
fn holds_lines(p: &Pool, sha: &str, path: &str, renames: &Renames) -> bool {
    let from = format!("{sha}^");
    let (diffed, change) = git(
        &p.clone,
        &["diff", "--no-renames", "-U0", &from, sha, "--", path],
    );
    let change = String::from_utf8_lossy(&change).into_owned();
    let marked = |mark: char, head: &str| -> Vec<&str> {
        change
            .lines()
            .filter(|l| l.starts_with(mark) && !l.starts_with(head))
            .map(|l| &l[1..])
            .collect()
    };
    let (mut added, removed) = (marked('+', "+++"), marked('-', "---"));
    // settled by the change alone, before the renames are walked and the tip is searched
    if diffed != Some(0) || !removed.is_empty() || added.is_empty() {
        return false;
    }
    let now = staged_name(p, path, renames);
    let (shown, copy) = git(&p.clone, &["show", &format!("refs/heads/staging:{now}")]);
    let copy = String::from_utf8_lossy(&copy).into_owned();
    let on_staging: std::collections::HashSet<&str> = copy.lines().collect();
    // The longest line first where each is a search of the whole tip, some seconds: of a file `staging` lacks, the longest is the one
    // least likely to stand in some other file, so one search settles it. A new file of 1,700 lines, most of them common to other
    // files, held two handouts for 12 minutes (2026-12-24).
    if shown != Some(0) {
        added.sort_by_key(|l| std::cmp::Reverse(l.len()));
        added.dedup();
    }
    let held = |l: &&str| {
        if shown == Some(0) {
            on_staging.contains(*l)
        } else {
            l.trim().is_empty() || anywhere(p, l)
        }
    };
    added.iter().all(held)
}

// Whether `line` is a whole line of some file of `refs/heads/staging`'s tip. A file may be split into others and deleted, so for
// a path whose renames lead to nothing `staging` holds, the question is whether its lines reached `staging` at all, not where
// they sit. `git grep` has no `-x`: its `-F` hits, printed bare by `-h`, are compared whole.
// PROCESS: GUESS - any file of the tip counts, not only the path's successors.
fn anywhere(p: &Pool, line: &str) -> bool {
    let (found, hits) = git(
        &p.clone,
        &["grep", "-h", "-F", "-e", line, "refs/heads/staging"],
    );
    found == Some(0)
        && String::from_utf8_lossy(&hits)
            .lines()
            .any(|hit| hit == line)
}

// `staging`'s renames ([`renamed`]), walked at the first path that asks and kept for the rest: the walk reads all of `staging`'s history,
// some 8 s of processor time, and a commit of the clone's own can hold dozens of such paths.
type Renames = std::cell::OnceCell<Vec<(String, String)>>;

// Each rename in `refs/heads/staging`'s history, the old name and the new, oldest first.
fn renamed(p: &Pool) -> Vec<(String, String)> {
    let (_, raw) = git(
        &p.clone,
        &[
            "log",
            "-M",
            "--diff-filter=R",
            "--name-status",
            "--reverse",
            "--format=",
            "refs/heads/staging",
        ],
    );
    String::from_utf8_lossy(&raw)
        .lines()
        .filter_map(|line| {
            // `R<score>\t<from>\t<to>`; any other line (none with `--diff-filter=R`) skipped
            let mut cells = line.split('\t').skip(1);
            Some((cells.next()?.to_owned(), cells.next()?.to_owned()))
        })
        .collect()
}

// The name `path` has on `refs/heads/staging` now: itself where `staging` holds it, else the newest name that `staging`'s renames
// give it, followed forward from the oldest. So the lines of a file moved on `staging` are looked for in that file, not in any
// file of the tip ([`anywhere`]).
fn staged_name(p: &Pool, path: &str, renames: &Renames) -> String {
    let (held, _) = git(
        &p.clone,
        &["cat-file", "-e", &format!("refs/heads/staging:{path}")],
    );
    if held == Some(0) {
        return path.to_owned();
    }
    let renames = renames.get_or_init(|| renamed(p));
    let mut name = path.to_owned();
    for (from, to) in renames {
        if *from == name {
            to.clone_into(&mut name);
        }
    }
    let staged = |n: &str| {
        git(
            &p.clone,
            &["cat-file", "-e", &format!("refs/heads/staging:{n}")],
        )
        .0 == Some(0)
    };
    if staged(&name) {
        return name;
    }
    // the forward name is gone too: a move staging undid (an eject's revert, then the old name put back) - the name it came from
    renames
        .iter()
        .rev()
        .find(|(from, to)| *to == path && staged(from))
        .map_or(name, |(from, _)| from.clone())
}
