// `make layout-restore STEP=cutover` (`karo-gate builder-tree layout restore cutover`): the cutover undone after work went on in
// the new layout. It is run from the session clone, or from a tree of the main checkout, which then reads the clone's path from
// the cutover's `layout` line on the checkout's lane log.
//
// It is refused, nothing written and each reason named, unless all of these hold:
//
// - the cutover has run: the checkout's registry names the coordinator's tree, or the clone holds a `<name>.moved-463` entry or
//   the parked-pending marker (so a restore that stopped part way can run again);
// - the lane is held with no batch open, and the correctness tier has no run in flight;
// - every new tree in the checkout's registry is free but the reserved ones;
// - every ref the checkout moved since is a fast-forward of the clone's.
//
// Then, under the pool's lock of both common directories, in this order:
//
// 1. The refs. Those under `refs/karo` and the branches `staging` and `develop` that are new in the checkout, or at another commit
//    than the clone's, are fetched into the clone by one `git fetch` without `+`, and each is read back equal. A ref the checkout
//    has dropped since is left in the clone, and said. A commit of the coordinator's tree that no carried ref reaches is kept too
//    ([`keep_coordinator`]).
// 2. The state, the lane's log first ([`entries`]). Each `<name>.moved-463` of the clone is made writable and its files put back
//    at `<name>`; [`file_back`] checks each one by rows and SHA-256.
//    - An entry that was moved in, or a tree's own record, comes back as the checkout holds it now, with the rows appended since. A
//      file rewritten since is the checkout's newer copy, and one the new layout dropped is dropped. The checkout's copy is removed
//      and its `<name>.pre-463` namesake renamed back.
//    - An entry that was merged is split where the clone's rows stand in the checkout's file: the rows after them are appended to
//      the clone's, and the checkout's file is cut back to the rows before them. A file whose rows cannot be told apart is left
//      whole in the checkout, and said.
//    - Rows the clone itself wrote at `<name>` since the cutover are kept, after the others.
// 3. The pages clone's ref ([`PAGES_REF`]) is deleted from the checkout, where the pages clone stands to hold its commits.
// 4. The checkout's registry has the coordinator's, the lane's and the correctness tier's trees freed, so that the layout's
//    resolver reads the old layout again; and the parked-pending marker is removed from the clone.
// 5. The runners are restarted in the old trees by the gate binary's `lane start`, run in the clone. The lane is still held, so
//    only the correctness tier's runner works. Where the binary is not known, that is said.
//
// A step that fails stops the restore there. A second run takes up the rest; it is made from the session clone, since the
// checkout's log no longer names the clone once the lane's log has gone back. Where only the runners' start failed, nothing is
// left to restore, and `make lane-start` in the clone finishes it. Either way one `layout` line, with what was done, is written
// on the lane's log where it then stands.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_lane::lane_hold;
use karo_lane::lane_log;
use karo_text::builder_pool::{self, COORDINATOR};
use karo_text::layout::{Layout, PARKED_PENDING};
use serde_json::json;

use super::super::super::{lock, refused, Env, Pool};
use super::super::trees::{common_of, entry_of};
use super::super::{canonical, git_in, short, World};
use super::{
    at, checked, entries, git_ok, read_back, summed, tier_running, under, Rule, BRANCHES, MOVED,
    PAGES_REF, PRE,
};
use crate::reply;

// The restore's world: the clone (its tree and common directory), the checkout's common directory, and the layout the cutover
// moved the state into: that directory with the coordinator's tree ([`Layout::moving_in`]).
struct Back {
    clone: PathBuf,
    common: PathBuf,
    dest: PathBuf,
    layout: Layout,
}

impl Back {
    // Run from the clone, its own; run from the checkout's trees, the clone the cutover's `layout` line names.
    fn of(w: &World) -> Result<Self, String> {
        let dest = common_of(w);
        let clone = if canonical(&dest) == canonical(&w.common) {
            let log = lane_log::lines_of(&lane_log::write::path(&dest));
            let line = log
                .iter()
                .rev()
                .find(|l| l["event"] == "layout" && l["verb"] == "move" && l["step"] == "cutover");
            let named = line.and_then(|l| l["clone"].as_str()).ok_or_else(|| {
                format!(
                    "the checkout's lane log, {}, names no cutover's clone - run it from the session clone",
                    lane_log::write::path(&dest).display()
                )
            })?;
            PathBuf::from(named)
        } else {
            w.common.parent().unwrap_or(&w.common).to_path_buf()
        };
        Ok(Self {
            common: clone.join(".git"),
            clone,
            layout: Layout::moving_in(&dest, &w.tree(COORDINATOR)),
            dest,
        })
    }

    // The coordinator's tree.
    fn coordinator(&self) -> PathBuf {
        self.layout.coordinator()
    }

    // Where the move put the entry `name`: [`Layout::home_of`]'s answer, which the cutover asks too ([`super::Cut`]), so the two
    // cannot disagree.
    fn home(&self, name: &str) -> PathBuf {
        self.layout.home_of(name)
    }

    // The common directory whose lane log stands: the checkout's until the restore carries it back, then the clone's.
    fn lane(&self) -> PathBuf {
        if std::fs::symlink_metadata(
            self.common
                .join(format!("{}{MOVED}", karo_text::names::LANE_DIR)),
        )
        .is_ok()
        {
            self.dest.clone()
        } else {
            self.common.clone()
        }
    }

    // The moved copies of the clone, as (name, rule, its `.moved-463` path), in [`entries`]' order.
    fn moved(&self) -> Vec<(&'static str, Rule, PathBuf)> {
        entries()
            .into_iter()
            .map(|(n, r)| (n, r, self.common.join(format!("{n}{MOVED}"))))
            .filter(|(_, _, p)| std::fs::symlink_metadata(p).is_ok())
            .collect()
    }
}

// The refs a common directory holds of those the cutover carries, each with its commit.
fn refs_of(dir: &Path) -> Vec<(String, String)> {
    let mut args = vec![
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        "refs/karo",
    ];
    args.extend(BRANCHES);
    git_in(dir, &args)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(r, s)| (r.to_owned(), s.to_owned()))
        .collect()
}

// The commit `name` names in `dir`, if any.
fn sha_in(dir: &Path, name: &str) -> Option<String> {
    git_in(
        dir,
        &["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")],
    )
    .map(|s| s.trim().to_owned())
}

// The refs the checkout moved since: (ref, the checkout's commit, the clone's), new or at another commit than the clone's.
fn since(w: &World, b: &Back) -> Vec<(String, String, Option<String>)> {
    refs_of(&w.checkout)
        .into_iter()
        .map(|(r, sha)| {
            let theirs = sha_in(&b.clone, &r);
            (r, sha, theirs)
        })
        .filter(|(_, sha, theirs)| theirs.as_deref() != Some(sha))
        .collect()
}

// What holds the restore: each condition of the module's list that does not stand, with its fix.
fn grounds(w: &World, b: &Back, refs: &[(String, String, Option<String>)]) -> Vec<String> {
    let mut held = Vec::new();
    let dest = builder_pool::read_all(&b.dest);
    let ran = dest.iter().any(builder_pool::Tree::coordinator)
        || !b.moved().is_empty()
        || b.common.join(PARKED_PENDING).exists();
    if !ran {
        held.push(format!(
            "the cutover has not run: {} names no coordinator's tree and {} holds no `{MOVED}` entry or parked-pending marker - nothing to restore",
            b.dest.join(builder_pool::FILE).display(),
            b.common.display()
        ));
    }
    let lane = b.lane();
    if lane_hold::read(&lane).is_none() {
        held.push(
            "the lane is not held - make lane-hold REASON=\"the develop branch layout's restore\""
                .to_owned(),
        );
    }
    for batch in lane_log::batches(&lane_log::lines_of(&lane_log::write::path(&lane)))
        .into_iter()
        .filter(lane_log::Batch::open)
    {
        held.push(format!(
            "the lane's batch {} ({}) is open - let it land or stop first (make lane shows it)",
            batch.id, batch.state
        ));
    }
    if tier_running(&lane) {
        held.push(
            "the correctness tier's runner holds its lock: a run may be in flight - make lane-stop TIER=check"
                .to_owned(),
        );
    }
    for t in dest.iter().filter(|t| !t.free() && !t.reserved()) {
        held.push(format!(
            "the new tree {} is held ({}) - make layout-pause, then let its builder hand in",
            t.tree.display(),
            t.holder()
        ));
    }
    for (r, sha, theirs) in refs {
        let Some(theirs) = theirs else { continue };
        if git_ok(&w.checkout, &["merge-base", "--is-ancestor", theirs, sha]).is_err() {
            held.push(format!(
                "{r} is {} in the checkout and {} in the clone, no fast-forward of it - find why and settle it by hand (the restore never forces)",
                short(sha),
                short(theirs)
            ));
        }
    }
    held
}

// Where the clone's rows `o` start in the checkout's merged file `d`: the first line start they stand at; None for no rows.
fn split(d: &[u8], o: &[u8]) -> Option<usize> {
    if o.is_empty() || o.len() > d.len() {
        return None;
    }
    (0..=d.len() - o.len()).find(|&k| (k == 0 || d[k - 1] == b'\n') && d[k..].starts_with(o))
}

// `body` followed by `more`, a newline between where `body` has none at its end.
fn joined(mut body: Vec<u8>, more: &[u8]) -> Vec<u8> {
    if !body.is_empty() && !more.is_empty() && !body.ends_with(b"\n") {
        body.push(b'\n');
    }
    body.extend_from_slice(more);
    body
}

fn io(p: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", p.display())
}

// Every file under `path` made writable again (its links and directories left).
fn writable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    for rel in under(path).map_err(io(path))? {
        let f = at(path, &rel);
        let meta = std::fs::symlink_metadata(&f).map_err(io(&f))?;
        if meta.is_file() {
            std::fs::set_permissions(
                &f,
                std::fs::Permissions::from_mode(meta.permissions().mode() | 0o200),
            )
            .map_err(io(&f))?;
        }
    }
    Ok(())
}

// The files of `path`, none where nothing stands there.
fn files(path: &Path) -> Result<Vec<PathBuf>, String> {
    if std::fs::symlink_metadata(path).is_err() {
        return Ok(Vec::new());
    }
    under(path).map_err(io(path))
}

// What one entry's carry back counted.
#[derive(Default)]
struct Count {
    files: usize,
    rows: usize,
    replaced: usize,
    dropped: usize,
    left: Vec<PathBuf>,
}

// One file put back at `to` in the clone from its old copy `o` and the checkout's `d` by `rule`; the checkout's file cut back or
// removed, the old copy removed.
fn file_back(o: &Path, d: &Path, to: &Path, rule: Rule, count: &mut Count) -> Result<(), String> {
    let link = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    let mine = std::fs::symlink_metadata(o).is_ok();
    let theirs = std::fs::symlink_metadata(d).is_ok();
    std::fs::create_dir_all(to.parent().unwrap_or(to)).map_err(io(to))?;
    if link(d) {
        // a link: the checkout's as it stands
        let target = std::fs::read_link(d).map_err(io(d))?;
        let _ = std::fs::remove_file(to);
        std::os::unix::fs::symlink(&target, to).map_err(io(to))?;
        count.files += 1;
    } else {
        let old = if mine && !link(o) {
            std::fs::read(o).map_err(io(o))?
        } else {
            Vec::new()
        };
        let now = if theirs {
            Some(std::fs::read(d).map_err(io(d))?)
        } else {
            None
        };
        let (body, cut) = match (rule, now) {
            (Rule::Merge, Some(now)) => {
                if let Some(k) = split(&now, &old) {
                    (
                        joined(old.clone(), &now[k + old.len()..]),
                        Some(now[..k].to_vec()),
                    )
                } else {
                    count.left.push(d.to_path_buf());
                    (old.clone(), None)
                }
            }
            (Rule::Merge, None) => (old.clone(), None),
            (_, Some(now)) => {
                if !now.starts_with(&old) {
                    count.replaced += 1;
                }
                (now, None)
            }
            (_, None) => {
                count.dropped += 1;
                remove(o)?;
                return Ok(());
            }
        };
        let body = match std::fs::read(to) {
            Ok(own) => joined(body, &own),
            Err(_) => body,
        };
        std::fs::write(to, &body).map_err(io(to))?;
        checked(to, &std::fs::read(to).map_err(io(to))?, &body)?;
        count.files += 1;
        count.rows += summed(&body).0.saturating_sub(summed(&old).0);
        match (rule, cut) {
            (Rule::Merge, Some(own)) if own.is_empty() => remove(d)?,
            (Rule::Merge, Some(own)) => std::fs::write(d, own).map_err(io(d))?,
            (Rule::Merge, None) => {}
            _ => remove(d)?,
        }
    }
    if theirs && rule != Rule::Merge && link(d) {
        remove(d)?;
    }
    if mine {
        remove(o)?;
    }
    Ok(())
}

// A file or link removed, a path not there left.
fn remove(p: &Path) -> Result<(), String> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", p.display())),
        _ => Ok(()),
    }
}

// The entry the move carried to `moved` (the checkout's or the coordinator's), its old copy `old` in the clone, put back at
// `live` by `rule` (the module's step 2). Its line, or the error.
fn back(old: &Path, live: &Path, moved: &Path, rule: Rule) -> Result<String, String> {
    writable(old)?;
    let mut rels = files(old)?;
    if rule != Rule::Merge {
        rels.extend(files(moved)?);
        rels.sort();
        rels.dedup();
    }
    let mut n = Count::default();
    for rel in &rels {
        file_back(&at(old, rel), &at(moved, rel), &at(live, rel), rule, &mut n)?;
    }
    if std::fs::symlink_metadata(old).is_ok_and(|m| m.is_dir()) {
        std::fs::remove_dir_all(old).map_err(io(old))?;
    }
    let mut kept = String::new();
    if rule != Rule::Merge {
        if std::fs::symlink_metadata(moved).is_ok_and(|m| m.is_dir()) {
            std::fs::remove_dir_all(moved).map_err(io(moved))?;
        }
        let mut pre = moved.as_os_str().to_owned();
        pre.push(PRE);
        let pre = PathBuf::from(pre);
        if std::fs::symlink_metadata(&pre).is_ok() {
            std::fs::rename(&pre, moved).map_err(io(&pre))?;
            kept = format!(", the checkout's namesake {} renamed back", pre.display());
        }
    }
    let left = n.left.iter().fold(String::new(), |mut s, p| {
        let _ = write!(
            s,
            "; {} left whole in the checkout: the clone's rows cannot be told apart in it",
            p.display()
        );
        s
    });
    Ok(format!(
        "{} carried back from {}: {} file{}, {} row{} appended since, {} replaced by the checkout's newer copy, {} dropped as the new layout dropped them; each checked by rows and SHA-256{kept}{left}",
        live.display(),
        moved.display(),
        n.files,
        if n.files == 1 { "" } else { "s" },
        n.rows,
        if n.rows == 1 { "" } else { "s" },
        n.replaced,
        n.dropped
    ))
}

// The refs the checkout moved since the cutover fetched back into the clone, fast-forward only, each read back.
fn carry_refs(
    w: &World,
    b: &Back,
    refs: &[(String, String, Option<String>)],
    done: &mut Vec<String>,
) -> Result<(), String> {
    if refs.is_empty() {
        done.push("no ref the checkout moved since the cutover".to_owned());
    } else {
        let checkout = w.checkout.to_string_lossy().into_owned();
        let specs: Vec<String> = refs.iter().map(|(r, _, _)| format!("{r}:{r}")).collect();
        let mut args = vec!["fetch", "-q", "--no-tags", checkout.as_str()];
        args.extend(specs.iter().map(String::as_str));
        git_ok(&b.clone, &args)?;
        let pairs: Vec<(String, String)> = refs
            .iter()
            .map(|(r, s, _)| (r.clone(), s.clone()))
            .collect();
        read_back(&pairs, |r| sha_in(&b.clone, r))?;
        done.push(format!(
            "carried back into the clone {} ref{} the checkout moved since, fast-forward only, each read back equal: {}",
            refs.len(),
            if refs.len() == 1 { "" } else { "s" },
            refs.iter().map(|(r, s, _)| format!("{r} {}", short(s))).collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(())
}

// Where the restore keeps, in the clone, a commit of the coordinator's tree that no carried ref reaches.
pub(super) const KEPT: &str = "refs/kept/coordinator";

// The coordinator's tree's HEAD, where no carried ref of the checkout reaches it (a commit made there after the cutover and never
// filed), fetched into the clone under [`KEPT`]`/<its short sha>`, read back, and said with how to take it. The restore frees
// that tree, and without this the commit would stand in no ref of the clone.
fn keep_coordinator(w: &World, b: &Back, done: &mut Vec<String>) -> Result<(), String> {
    let reached = |head: &str| {
        let mut args = vec!["for-each-ref", "--count=1", "--contains", head, "refs/karo"];
        args.extend(BRANCHES);
        !git_in(&w.checkout, &args)
            .unwrap_or_default()
            .trim()
            .is_empty()
    };
    let head = match sha_in(&b.coordinator(), "HEAD") {
        Some(head) if !reached(&head) => head,
        _ => return Ok(()),
    };
    let kept = format!("{KEPT}/{}", short(&head));
    let tree = b.coordinator().to_string_lossy().into_owned();
    let spec = format!("HEAD:{kept}");
    git_ok(
        &b.clone,
        &["fetch", "-q", "--no-tags", tree.as_str(), spec.as_str()],
    )?;
    read_back(&[(kept.clone(), head.clone())], |r| sha_in(&b.clone, r))?;
    done.push(format!(
        "kept the coordinator's HEAD {} in the clone as {kept}: no carried ref reaches it (a commit made after the cutover) - take it with git -C {} merge {kept}, or file it",
        short(&head),
        b.clone.display()
    ));
    Ok(())
}

// The runners restarted in the old trees by the gate binary's `lane start`.
fn restart(b: &Back, env: &Env, done: &mut Vec<String>) -> Result<(), String> {
    let Some(bin) = env.land.first() else {
        done.push(format!(
            "the runners NOT restarted: the gate binary is not known - make lane-start in {}",
            b.clone.display()
        ));
        return Ok(());
    };
    let out = crate::unstarted(
        karo_os::spawn::output(
            std::process::Command::new(bin)
                .args(["lane", "start"])
                .current_dir(&b.clone),
        ),
        "lane start: did not start: ",
    )?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(format!(
            "lane start in {} failed: {} - make lane-start there",
            b.clone.display(),
            said.trim()
        ));
    }
    done.push(format!(
        "restarted the runners in the old trees (lane start in {}): {}",
        b.clone.display(),
        said.trim()
    ));
    Ok(())
}

// The steps of the restore after its grounds stand (the module's doc); each done step's line pushed onto `done`.
fn steps(
    w: &World,
    b: &Back,
    env: &Env,
    refs: &[(String, String, Option<String>)],
    done: &mut Vec<String>,
) -> Result<(), String> {
    carry_refs(w, b, refs, done)?;
    let theirs: Vec<String> = refs_of(&w.checkout).into_iter().map(|(r, _)| r).collect();
    let gone: Vec<String> = refs_of(&b.clone)
        .into_iter()
        .map(|(r, _)| r)
        .filter(|r| !theirs.contains(r))
        .collect();
    if !gone.is_empty() {
        done.push(format!(
            "left in the clone, dropped from the checkout since: {}",
            gone.join(", ")
        ));
    }
    keep_coordinator(w, b, done)?;
    for (name, rule, old) in b.moved() {
        done.push(back(
            &old,
            &b.common.join(name),
            &b.home(name).join(name),
            rule,
        )?);
    }
    let pages = Layout::from_common(&b.common).role_tree("pages");
    if pages.join(".git").exists() && sha_in(&w.checkout, PAGES_REF).is_some() {
        git_ok(&w.checkout, &["update-ref", "-d", PAGES_REF])?;
        done.push(format!(
            "deleted {PAGES_REF} from the checkout: the pages clone {} holds its commits",
            pages.display()
        ));
    }
    let mut trees = builder_pool::read_all(&b.dest);
    let ours = [COORDINATOR, "land", "check"].map(|r| w.tree(r));
    let mut freed = 0;
    for t in &mut trees {
        if !t.free()
            && t.reserved()
            && ours
                .iter()
                .any(|o| entry_of(std::slice::from_ref(t), o).is_some())
        {
            t.tasks.clear();
            t.since.clone_from(&env.now);
            freed += 1;
        }
    }
    if freed > 0 {
        builder_pool::write(&b.dest, &trees)?;
        done.push(format!(
            "freed the coordinator's, the lane's and the correctness tier's trees in {}: the layout is today's again",
            b.dest.join(builder_pool::FILE).display()
        ));
    }
    let marker = b.common.join(PARKED_PENDING);
    if marker.exists() {
        remove(&marker)?;
        done.push(format!(
            "removed the parked-pending marker {}",
            marker.display()
        ));
    }
    restart(b, env, done)
}

// The restore's `layout` line on the lane's log in `lane`, written or not, said in `out`.
fn logged(out: &mut String, lane: &Path, written: Result<(), String>) {
    match written {
        Ok(()) => {
            let _ = writeln!(
                out,
                "layout-restore: a `layout` line written on the lane's log, {}",
                lane_log::write::path(lane).display()
            );
        }
        Err(e) => {
            let _ = writeln!(
                out,
                "layout-restore: the `layout` line could NOT be written: {e}"
            );
        }
    }
}

// `layout restore cutover` (the module's doc).
pub(crate) fn restore(p: &Pool, env: &Env) -> Reply {
    let w = World::of(p, env);
    let b = match Back::of(&w) {
        Ok(b) => b,
        Err(why) => {
            return refused(format!(
                "layout-restore: refused - nothing written: {why}\n"
            ))
        }
    };
    let refs = since(&w, &b);
    let held = grounds(&w, &b, &refs);
    if !held.is_empty() {
        let mut said = format!(
            "layout-restore: refused - nothing written: step cutover's restore (463 step 8's rollback) waits on {} ground{}:\n",
            held.len(),
            if held.len() == 1 { "" } else { "s" }
        );
        for h in &held {
            let _ = writeln!(said, "  - {h}");
        }
        return refused(said);
    }
    let turns = (
        lock(&b.common, env.lock_tries),
        lock(&b.dest, env.lock_tries),
    );
    let mut done = Vec::new();
    let failed = steps(&w, &b, env, &refs, &mut done).err();
    drop(turns);
    let mut out = String::new();
    for d in &done {
        let _ = writeln!(out, "layout-restore: {d}");
    }
    let lane = b.lane();
    let entry = json!({"verb": "restore", "step": "cutover", "checkout": w.checkout, "clone": b.clone, "done": done, "failed": failed});
    logged(
        &mut out,
        &lane,
        lane_log::write::append(&lane, &env.now, "layout", &entry),
    );
    match failed {
        Some(f) => reply(
            out,
            format!("layout-restore: STOPPED - {f}; what was done is named above and on the `layout` line - fix the cause and run make layout-restore STEP=cutover again\n"),
            1,
        ),
        None => reply(out, String::new(), 0),
    }
}

#[cfg(test)]
mod tests;
