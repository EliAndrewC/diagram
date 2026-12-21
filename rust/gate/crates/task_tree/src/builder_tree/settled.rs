// What a take answers before any tree is touched (`make builder-tree`, split out of `builder_tree.rs` for its size by 461 T22): the
// tree the tasks already hold, or why none is handed out yet - the clone's own commits unpushed from phase 2's base (plan D13), or
// the task's own done commit not yet carried.

use l7r_base::builder_pool::Tree;
use l7r_gate_core::Reply;
use l7r_lane::coordinator;

use super::{holds, refused, text, Env, Pool};
use crate::{git, reply};

// THE COORDINATOR'S OWN COMMITS GO OUT FIRST (461 plan D13, T22): from phase 2's base a hand-in applies onto `origin/main`, so a
// tree handed out on a clone HEAD ahead of it would build on work - a plan stub `make task-add` wrote, say - that its hand-in's
// base lacks. Why a handout is refused: the count of the clone's commits `origin/main` lacks, with the DIRECT push that sends
// them; or `origin/main` unreadable. Read from the clone's own `origin/main` with no fetch (the push that lands moves it
// for every tree, 494 T93; a fetch a handout would cost a network round): the easier route, the record silent.
//
// AT `staged` (464 T61; the GM 2026-11-29, evening: "Why not file tasks in develop?") the coordinator never pushes to main: its
// commits go onto `staging` by `make file-staged`, which leaves the clone's HEAD under `staging`, and the tree starts at `develop`;
// so the count is of the clone's commits `staging` lacks - its filings not yet filed - and the fix `make file-staged`, off a
// `develop` start alone (501 T16, [`unfiled`]). A clone ahead of `origin/main` by filings is no refusal there.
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
    // the clone's own commits unpushed from phase 2's base (461 D13); the task's own done commit not yet carried: the handout
    // builds on it (461 T09, D14, `builder_done::build_on`), or with no apply program known its next builder would start without
    // it, and waits (451 T398)
    // first, what the clone's knobs refuse (461 T130): the old variable given, a start base not yet built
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

// EVERY TAKE'S REFUSAL RECORDED (477 T133): [`unpushed`]'s answer `why` is the clone's, not the pick's - every take meets it until
// `staging` or `origin/main` moves - so it is recorded against those tips (`l7r_lane::clone_refused`), where the pool-idle Stop
// reads it and names it once in place of a pick no handout serves; a take that passes the check clears it. Off phase 2's base
// (`env.origin` unset) nothing is checked and nothing recorded. A record that cannot be written costs only the Stop's one block.
fn noted(p: &Pool, env: &Env, why: Option<String>) -> Option<String> {
    if env.origin {
        let _ = match &why {
            Some(w) => l7r_lane::clone_refused::record(&p.common, w),
            None => l7r_lane::clone_refused::clear(&p.common),
        };
    }
    why
}

// [`unpushed`] at `staged`: the clone's commits `refs/heads/staging` lacks, with `make file-staged` that files them - off a
// `develop` start alone.
//
// AT A `develop` START NOTHING OF THE CLONE'S REFUSES A HANDOUT (501 T16): the tree is checked out at `develop`'s tip, or
// `staging`'s (`base.rs`), never at the clone's HEAD, and the hand-in applies onto `staging`, so no commit the clone holds
// unfiled reaches a builder's tree or its hand-in. Refusing on one stopped all dispatch for each coordinator commit until `make
// file-staged` ended: on 2026-12-21 16:07-16:08Z it refused 501 T03, T09 and T12 with three trees free, for the coordinator's
// 1c4fc83d40 (a builder doc and the plan template). So the handout goes ahead and [`filing`] says what of the clone it files.
// Off a `develop` start the tree stands at the clone's HEAD, so every commit counts but a held spec draft ([`drafts`], 468 T43).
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
// own commits it carries, or Err with the line saying it files nothing.
//
// THE SYNC'S OWN MERGES ARE FILED (464 T130): the prompt hook's `sync-in` (gone since 494 T93) merged `origin/main` into the clone
// each turn main moved, a commit `staging` lacks, filed with the clone's HEAD from the held tree (`land --file-onto-staging`).
// So are THE CLONE'S SPEC-CYCLE COMMITS (468 T10): a spec-amend's or plan round's own commit (358's spec 126bd04cc7, 463's plan
// 1269da7fd6 and 4f73097c8c, 2026-12-01), every path a spec or coordinator file ([`fileable`]). A commit of the clone's OWN -
// neither `staging` nor `origin/main` holds it, merges left out ([`own`]) - changing anything else is the session's to file with
// its own subject, so the HEAD carrying it is not filed (501 T16: it no longer refuses the handout), named with its paths beside
// the one command; nor where the clone's commits cannot be read. Committed work alone: the filing runs in the held tree, so the
// clone's uncommitted files - another agent's draft - are never read or touched.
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

// OFF A `develop` START, the count with HELD SPEC DRAFTS LEFT OUT (468 T43): at `hand-in-base` `staged` with `start-base` `origin` -
// reachable: `make tiers` refuses only `develop` with `origin`, the clone ran so from 2026-11-29T00:07Z to 08:46Z, and `make
// tiers-origin` passes through it - nothing files the clone's HEAD at a handout, so every commit `staging` lacks counted, and a spec
// draft 468 T13 holds back (which `make file-staged` cannot file until its spec-cycle records FAITHFUL) refused every handout. A
// non-merge commit whose every path lies in a spec directory (`specs/<feature>/...`) is left out: no build reads it, the brief reads
// the task's line from `staging`, and the builder's hand-in carries its own delta, never the draft. A merge (the sync's of main)
// and any other commit still count, as before. None where the commits cannot be read: every commit counts.
//
// BY CONTENT, NOT `staging..HEAD` (477 T219): a held filing gives `staging` a copy of the filing and moves the clone to its own
// commit merged with that copy (the land crate's `held::kept`, 477 T41), so every filing while a draft is held added its commit
// and its merge to `staging..HEAD` though `staging` held both changes - the clone on 2026-12-08 listed 14, 7 kept merges and 7
// spec-only commits, and would have refused with 7 where by content one commit, 482's held drafts, was lacked. So the commits
// counted are those whose change `staging` lacks by content ([`crate::lacked::lacking`], as `make file-staged` counts), the spec
// drafts among them still left out by their lacked paths: a merge whatever it lacks, any other commit lacking a path outside a
// spec directory.
fn drafts(p: &Pool) -> Option<usize> {
    let lacked = crate::lacked::lacking(&p.clone, "refs/heads/staging", "HEAD").ok()?;
    Some(
        lacked
            .iter()
            .filter(|c| c.merge || !c.paths.iter().all(|f| spec_dir(f)))
            .count(),
    )
}

// Whether `rel` lies in a spec directory - a file of a feature, or a standalone task's, in either layout (498 T04).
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
    // Whether the handout files it with the clone's HEAD (468 T10): every path it changes is a spec or coordinator file.
    fn fileable(&self) -> bool {
        self.code.is_empty()
    }
}

// Whether a path an own commit changes is one the handout files for the coordinator (468 T10, file-staged's path set, 462
// T626/T628/T630): the coordinator's kept files ([`l7r_lane::coordinator::kept_path`]) and anything under `specs/` - a
// spec-cycle's spec.md, plan.md and checklists, a feature's report. Engine code, tooling and every other path stay the session's
// to file by hand.
fn fileable(rel: &str) -> bool {
    coordinator::kept_path(rel) || spec_dir(rel)
}

// The clone's own commits `staging` lacks: neither it nor `origin/main` holds them, the sync's merges of main left out
// (`--no-merges`: a commit the session made under a merge is still counted, being no merge itself). None where `origin/main` or
// a commit cannot be read: every commit counts.
//
// A CHANGE `staging` ALREADY HOLDS IS NO COUNT (468 T16): while 468 T13 holds a spec draft back, a filing gives `staging` a
// commit of its own - the filing's tree less the held directory - and leaves the clone's HEAD where it stood, so every commit of
// the clone's own under the draft stays unreachable from `staging` though its change is there; on reachability alone each one
// changing a file outside the spec set refused every brief until the draft turned FAITHFUL. So a commit's paths outside the spec
// set count only where `staging`'s content differs from that commit's ([`lacks`]).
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
                    .then(|| lacks(p, sha, code))
                    .flatten()
                    .map(|code| Own {
                        short: sha.get(..10).unwrap_or(sha).to_owned(),
                        code,
                    })
            })
            .collect()
    })
}

// Of `code`, the paths commit `sha` changes, those whose content at `sha` `refs/heads/staging` lacks (468 T16): none where
// `code` is empty; None where the two cannot be compared.
fn lacks(p: &Pool, sha: &str, code: Vec<String>) -> Option<Vec<String>> {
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
            .filter(|f| !f.is_empty() && !holds_change(p, sha, f))
            .map(str::to_owned)
            .collect()
    })
}

// `staging` HOLDS THE COMMIT'S CHANGE, not its whole copy (477 T124; the round arbiter's ruling `ask:handouts-blocked-append-only`,
// 2026-12-07): a file `staging` has grown since the commit - the append-only `research/source-attempts.jsonl` every `make
// check-bundle` writes - differs from the commit's snapshot forever, and refused every handout from ~17:05Z. So a path whose
// change from the commit's parent only ADDS lines, each of them a line of `staging`'s copy, is held; a removed or replaced line,
// a commit with no parent, or a path `staging` lacks still counts.
// PROCESS: GUESS - lines compared as a set, not in order.
//
// Or `staging` HELD THE COMMIT'S VERY BLOB and moved past it (the round arbiter's ruling `ask:handouts-blocked-superseded-line`,
// 2026-12-07): a commit filed by content, one of its added lines rewritten by a later `staging` commit - 477 T126 split a doc
// line of the coordinator's df0547b4c4 - lacked an added line for good, and refused every handout from ~17:36Z.
fn holds_change(p: &Pool, sha: &str, path: &str) -> bool {
    held_blob(p, sha, path) || holds_lines(p, sha, path) || same_at_tips(p, path)
}

// Whether the clone's tip and `staging`'s tip hold `path` as the same blob, or neither holds it (the round arbiter,
// ask:handouts-blocked-stray-test-commits: three clone commits edited t.md in turn and staging took the tip's copy by content,
// so each commit's own replaced lines stood nowhere on staging and every handout was refused). The trees are compared, not the
// diffs replayed: whatever a commit did to `path`, the clone leaves nothing there staging lacks.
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

// Whether every line commit `sha` adds to `path`, and none it removes, is a line of `staging`'s copy (477 T124).
fn holds_lines(p: &Pool, sha: &str, path: &str) -> bool {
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
    let (added, removed) = (marked('+', "+++"), marked('-', "---"));
    let now = staged_name(p, path);
    let (shown, copy) = git(&p.clone, &["show", &format!("refs/heads/staging:{now}")]);
    let copy = String::from_utf8_lossy(&copy).into_owned();
    let on_staging: std::collections::HashSet<&str> = copy.lines().collect();
    let held = |l: &&str| {
        if shown == Some(0) {
            on_staging.contains(*l)
        } else {
            l.trim().is_empty() || anywhere(p, l)
        }
    };
    diffed == Some(0) && removed.is_empty() && !added.is_empty() && added.iter().all(held)
}

// Whether `line` is a whole line of some file of `refs/heads/staging`'s tip (the round arbiter, ask:handouts-blocked-split-ledger:
// 484 T04 deleted docs/records/review-ledger.md and split its rows into month files, so a path whose rename chain ends where
// staging holds nothing is asked whether its lines reached staging at all, not where they sit). `git grep` has no `-x`: its
// `-F` hits, printed bare by `-h`, are compared whole.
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

// The name `path` has on `refs/heads/staging` now: itself where staging holds it, else the newest name staging's rename records
// give it, followed forward from the oldest (the round arbiter, ask:handouts-blocked-moved-ledger: 484 T11 moved
// dev/review-ledger.md to docs/records/ and every handout was refused for rows staging held under the new name).
fn staged_name(p: &Pool, path: &str) -> String {
    let (held, _) = git(
        &p.clone,
        &["cat-file", "-e", &format!("refs/heads/staging:{path}")],
    );
    if held == Some(0) {
        return path.to_owned();
    }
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
    let renames: Vec<(String, String)> = String::from_utf8_lossy(&raw)
        .lines()
        .filter_map(|line| {
            // `R<score>\t<from>\t<to>`; any other line (none with `--diff-filter=R`) skipped
            let mut cells = line.split('\t').skip(1);
            Some((cells.next()?.to_owned(), cells.next()?.to_owned()))
        })
        .collect();
    let mut name = path.to_owned();
    for (from, to) in &renames {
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
