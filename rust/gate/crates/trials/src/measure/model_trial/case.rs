// `prepare` and `snapshot`: a case's own clone, its frozen inputs and its rebuilt review snapshots.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_os::listed::by_name;
use l7r_project::listed::MEASURES;
use l7r_text::layout::{Layout, Shape, CLONES, WORKTREES};
use serde_json::{json, Value};

use super::fair;
use super::{
    at, bundle_root, compiled, newest, outside_paths, read, records_of, text_of, Run, Trial, Words,
    REFLOG, SONNET,
};
use crate::measure::text_err;
use crate::plan::pretty;

const SNAP_SUFFIXES: [&str; 5] = [".json", ".svg", ".png", ".html", ".notes.md"];
const DISPATCH_END: &str = "as your last act, and quote the line it prints.";

static OMIT_LINE: LazyLock<Regex> = LazyLock::new(|| compiled(r"(?m)^omitClaudeMd:.*\n?"));
// A tree a recorded run names: a session clone, `/diagram/.clones/<name>`, or a worktree, `/diagram/.worktrees/<role>`. The recorded text
// names the real machine's paths, so `/diagram` stays literal.
static A_CLONE: LazyLock<Regex> = LazyLock::new(|| {
    compiled(&format!(
        r"/diagram/({}|{})/([\w-]+)",
        fancy_regex::escape(CLONES),
        fancy_regex::escape(WORKTREES)
    ))
});
// A review snapshot a recorded run read, in the git directory of a session clone or of the main checkout.
static SNAPSHOT_UNIT: LazyLock<Regex> = LazyLock::new(|| compiled(&snapshot_of(r"([\w.-]+)")));
static CHECKOUT: LazyLock<Regex> =
    LazyLock::new(|| compiled(&format!(r"{}(?!/\.git/)", any_tree())));
// A dispatch recorded before 2026-12-25 names the map data under `l7r/`.
static MIRROR: LazyLock<Regex> = LazyLock::new(|| {
    compiled(
        r"(?<![\w.-])/diagram(?=/(?:\.claude|specs|scripts|docs|research|l7r|map-data|pool|tests|dev)\b)",
    )
});
// Every root in a dispatch that the case's own clone stands in for: a session clone, a worktree, and the main checkout where its git
// directory follows.
static ANY_CLONE: LazyLock<Regex> =
    LazyLock::new(|| compiled(&format!(r"{}|/diagram(?=/\.git/)", any_tree())));

// The pattern of a session clone, `/diagram/.clones/<name>`, or a worktree, `/diagram/.worktrees/<role>`.
fn any_tree() -> String {
    format!(
        r"/diagram/(?:{}|{})/[\w-]+",
        fancy_regex::escape(CLONES),
        fancy_regex::escape(WORKTREES)
    )
}

// The pattern of `unit`'s review snapshot (`unit` a regex), in a session clone's git directory or the main checkout's.
fn snapshot_of(unit: &str) -> String {
    format!(
        r"/diagram/(?:{}/[\w-]+/)?\.git/review-snapshot/{unit}",
        fancy_regex::escape(CLONES)
    )
}
static LINE_NUMBER: LazyLock<Regex> = LazyLock::new(|| compiled(r"^\s*\d+\t"));

// `subject` with every match of `re` replaced by `by`, taken literally.
fn literally(re: &Regex, subject: &str, by: &str) -> String {
    re.replace_all(subject, |_: &Captures| by.to_owned())
        .into_owned()
}

// How a case is asked to be built.
pub struct Asked {
    pub model: String,
    pub at_head: bool,
    pub omit: Option<bool>,
    pub as_subagent: bool,
    pub at_commit: String,
    pub effort: Option<String>,
    // `none`, a commit, or empty: the one the recorded tree made next
    pub change: String,
}

impl Asked {
    pub fn from_words(w: &Words) -> Self {
        Self {
            model: w.get("--model").unwrap_or(SONNET).to_owned(),
            at_head: w.has("--head"),
            omit: w.get("--omit-claude-md").map(|v| v == "yes"),
            as_subagent: w.has("--as-subagent"),
            at_commit: w.get("--at").unwrap_or("").to_owned(),
            effort: w.get("--effort").map(str::to_owned),
            change: w.get("--change").unwrap_or("").to_owned(),
        }
    }
}

// A frontmatter's head and the rest; a text with no closing line is all head.
fn split_head(text: &str) -> (&str, &str) {
    text.find("\n---\n")
        .map_or((text, ""), |i| text.split_at(i))
}

// One `key: value` line of the agent file's frontmatter, replaced or added (the case's copy).
pub fn set_line(agent_file: &Path, key: &str, value: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(agent_file)
        .map_err(|e| format!("{}: {e}", agent_file.display()))?;
    let (head, rest) = split_head(&text);
    let (re, line) = (
        compiled(&format!(r"(?m)^{key}:.*$")),
        format!("{key}: {value}"),
    );
    let head = if re.is_match(head).unwrap_or(false) {
        literally(&re, head, &line)
    } else {
        format!("{head}\n{line}")
    };
    std::fs::write(agent_file, head + rest).map_err(text_err)
}

// `omitClaudeMd: true` written into the agent file's frontmatter, or taken out of it (the case's copy).
pub fn set_field(agent_file: &Path, omit: bool) -> Result<(), String> {
    let text = std::fs::read_to_string(agent_file)
        .map_err(|e| format!("{}: {e}", agent_file.display()))?;
    let (head, rest) = split_head(&text);
    let head = literally(&OMIT_LINE, head, "");
    let head = head.trim_end_matches('\n');
    let field = if omit { "\nomitClaudeMd: true" } else { "" };
    std::fs::write(agent_file, format!("{head}{field}{rest}")).map_err(text_err)
}

// A clone's HEAD at a moment, from its reflog ("" when the reflog does not reach back that far).
pub fn clone_head_at(clone: &Path, when: f64) -> String {
    let log = crate::cohort::git(
        clone,
        &["log", "-g", "--date=unix", "--format=%H %gd", "HEAD"],
    )
    .1;
    for line in log.lines() {
        let (sha, rest) = line.split_once(' ').unwrap_or((line, ""));
        let seconds = REFLOG
            .captures(rest)
            .ok()
            .flatten()
            .and_then(|c| c[1].parse::<f64>().ok());
        if seconds.is_some_and(|s| s <= when) {
            return sha.to_owned();
        }
    }
    String::new()
}

pub fn must_git(root: &Path, args: &[&str]) -> Result<String, String> {
    let (fine, out) = crate::cohort::git(root, args);
    if fine {
        Ok(out.trim().to_owned())
    } else {
        Err(format!(
            "git {} failed in {}",
            args.join(" "),
            root.display()
        ))
    }
}

// A case's own checkout, `<out>/<out's name>-<8 hex of its path>`, and with `side` `-main` the one of main at the time.
//
// The name has to be the case's own, since `scripts/gates/l7r-gate.sh` names a tree's build target by the tree's basename: checkouts of
// one name share a cargo lock and a tool binary, which skews the timings of a trial's arms. The path's digest tells apart two arms of one
// name under two trials (`A/d1-opus`, `B/d1-opus`). The price is that each arm's first gate call builds its own tool cold.
//
// The folder is read canonical, so `prepare`, `snapshot` and `run` name the same checkout from a relative or an absolute path. Once the
// case's folder is deleted, its build target is proven dead and the scratch sweep takes it
// (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/cargo.rs`).
pub fn arm_checkout(out: &Path, side: &str) -> PathBuf {
    let full = std::fs::canonicalize(out).unwrap_or_default();
    let name = full.file_name().unwrap_or_default().to_string_lossy();
    let id = &l7r_base::sha256::hex(text_path(&full).as_bytes())[..8];
    out.join(format!("{name}-{id}{side}"))
}

// A clone of its own, not a worktree: a check's last act writes review state into its git directory, which a worktree shares with this
// tree, so a trial would overwrite a real verdict.
// True where this call made it.
fn own_clone(source: &Path, tree: &Path, commit: &str) -> Result<bool, String> {
    let made = !tree.is_dir();
    if made {
        let (from, to) = (source.display().to_string(), tree.display().to_string());
        must_git(
            source,
            &["clone", "-q", "--shared", "--no-checkout", &from, &to],
        )?;
        must_git(tree, &["checkout", "-q", "--detach", commit])?;
    }
    Ok(made)
}

// `src` copied over `dest`, file by file.
pub fn copy_tree(src: &Path, dest: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let path = entry?.path();
        let to = dest.join(path.file_name().unwrap_or_default());
        if path.is_dir() {
            copy_tree(&path, &to)?;
        } else {
            std::fs::copy(&path, &to)?;
        }
    }
    Ok(())
}

fn text_path(p: &Path) -> String {
    p.display().to_string()
}

// Every text file under `root` put through `settle`; a file that is no UTF-8 is left as it is.
fn settle_files(root: &Path, settle: &dyn Fn(&str) -> String) -> std::io::Result<()> {
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            settle_files(&path, settle)?;
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            let settled = settle(&text);
            if settled != text {
                std::fs::write(&path, settled)?;
            }
        }
    }
    Ok(())
}

// The line of a bundle the prompt names that says which tree it was built from: a plan review's prompt names no tree of its own.
fn built_from(prompt: &str) -> Option<String> {
    outside_paths(prompt).iter().find_map(|path| {
        let manifest = bundle_root(Path::new(path)).join("MANIFEST.md");
        let text = std::fs::read_to_string(manifest).ok()?;
        text.lines()
            .find(|l| l.starts_with("Built from the tree "))
            .map(str::to_owned)
    })
}

// What a prompt became: its text, the outside paths gone (`missing`) or changed (`stale`) since the run, and the review snapshots to
// rebuild.
struct Frozen {
    prompt: String,
    missing: Vec<String>,
    stale: Vec<String>,
    rebuild: Vec<String>,
}

impl Trial {
    // The commit `home` stood at when the run started, fetched so that this clone has it; none where its reflog does not reach back.
    fn fetched_from(&self, home: &Path, started: f64) -> Option<String> {
        let at = clone_head_at(home, started);
        if at.is_empty() {
            return None;
        }
        let (mine, from) = (self.clone.clone(), text_path(home));
        let _ = crate::cohort::git(&mine, &["fetch", "-q", &from, &at]);
        Some(at)
    }

    // The worktree a recorded path names, where it still stands: one under `.worktrees`, whose `.git` exists (a worktree's is a file). A
    // session clone (`.clones`) names none, since what is left under that directory is no tree the run read.
    fn sibling(&self, kind: &str, name: &str) -> Option<PathBuf> {
        let layout = Layout::of(&self.clone).filter(|_| kind == WORKTREES)?;
        let there = (layout.shape() == Shape::Layout).then(|| layout.role_tree(name))?;
        there.join(".git").exists().then_some(there)
    }

    // The commit a case reads: the HEAD, when the run started, of the judged tree - the worktree its prompt names, else its bundle's
    // `MANIFEST.md`, else the one it ran in; today's HEAD where `--head` asks for it, and a commit named by hand over all of them. With it, the judged tree where that HEAD
    // was read from its reflog. Where it was not (the tree is gone, its reflog starts later, or the run names none), the commit is a
    // guess from the tree it ran in, else this clone, and no tree is answered.
    fn commit_for(&self, run: &Run, asked: &Asked) -> Result<(String, Option<PathBuf>), String> {
        let mut commit = must_git(&self.clone, &["rev-parse", "HEAD"])?;
        let mut from = None;
        if !asked.at_head {
            let started = at(&run.started);
            let cwd = run
                .records
                .iter()
                .find_map(|r| r["cwd"].as_str().filter(|s| !s.is_empty()))
                .unwrap_or("");
            let named = |text: &str| {
                let c = A_CLONE.captures(text).ok().flatten()?;
                Some((c[1].to_owned(), c[2].to_owned()))
            };
            let tree_of = |(kind, name): (String, String)| self.sibling(&kind, &name);
            let judged = named(&run.prompt)
                .or_else(|| built_from(&run.prompt).and_then(|line| named(&line)))
                .or_else(|| named(cwd))
                .and_then(tree_of)
                .and_then(|t| self.fetched_from(&t, started).map(|c| (c, t)));
            if let Some((found, tree)) = judged {
                (commit, from) = (found, Some(tree));
            } else {
                let home = named(cwd).and_then(tree_of);
                let home = home.unwrap_or_else(|| self.clone.clone());
                commit = self.fetched_from(&home, started).unwrap_or(commit);
            }
        }
        if !asked.at_commit.is_empty() {
            commit = must_git(&self.clone, &["rev-parse", &asked.at_commit])?;
            from = None;
        }
        Ok((commit, from))
    }

    // Make the paths of the prompt and of its bundles the case's own: snapshots rebuilt in the case's git directory, bundles frozen into
    // `inputs/`, checkout paths rewritten.
    fn freeze(run: &Run, out: &Path, tree: &Path) -> Result<Frozen, String> {
        let mut rebuild: Vec<String> = SNAPSHOT_UNIT
            .captures_iter(&run.prompt)
            .map_while(Result::ok)
            .map(|c| c[1].to_owned())
            .collect();
        rebuild.sort();
        rebuild.dedup();
        let snapshots: Vec<(Regex, String)> = rebuild
            .iter()
            .map(|unit| {
                let to = text_path(&tree.join(".git/review-snapshot").join(unit));
                (compiled(&snapshot_of(&fancy_regex::escape(unit))), to)
            })
            .collect();
        let snapped = |text: &str| {
            snapshots
                .iter()
                .fold(text.to_owned(), |t, (re, to)| literally(re, &t, to))
        };
        let (mut missing, mut stale, mut moves) = (Vec::new(), Vec::new(), Vec::new());
        let started = at(&run.started);
        let case = text_path(out);
        // a path inside the case's own folder is one just rewritten, not an input
        for path in outside_paths(&snapped(&run.prompt))
            .into_iter()
            .filter(|p| !p.starts_with(&case))
        {
            let src = Path::new(&path);
            if !src.exists() {
                missing.push(path);
                continue;
            }
            // A BUNDLE IS FROZEN INTO THE CASE: only a bundle not written since the recorded run started is what that run read
            let root = bundle_root(src).to_owned();
            if newest(&root) > started {
                stale.push(path.clone());
            }
            let dest = out
                .join("inputs")
                .join(root.file_name().unwrap_or_default());
            if !dest.exists() {
                copy_tree(&root, &dest).map_err(text_err)?;
            }
            moves.push((text_path(&root), text_path(&dest)));
        }
        // the frozen inputs first, the checkout's paths after: a rewrite into the case's clone must not be mistaken for an outside input
        let there = text_path(tree);
        let settle = |text: &str| {
            let moved = moves
                .iter()
                .fold(snapped(text), |t, (from, to)| t.replace(from, to));
            literally(&MIRROR, &literally(&CHECKOUT, &moved, &there), &there)
        };
        let inputs = out.join("inputs");
        if inputs.is_dir() {
            settle_files(&inputs, &settle).map_err(text_err)?;
        }
        let prompt = settle(&run.prompt);
        Ok(Frozen {
            prompt,
            missing,
            stale,
            rebuild,
        })
    }

    fn agent_copies(&self, tree: &Path, agent: &str, asked: &Asked) -> Result<(), String> {
        copy_tree(
            &self.clone.join(".claude/agents"),
            &tree.join(".claude/agents"),
        )
        .map_err(text_err)?;
        let file = tree.join(".claude/agents").join(format!("{agent}.md"));
        set_line(&file, "model", &asked.model)?;
        if let Some(effort) = &asked.effort {
            set_line(&file, "effort", effort)?;
        }
        asked.omit.map_or(Ok(()), |omit| set_field(&file, omit))
    }

    // # Errors
    //
    // Where what it reads, writes or runs fails: the error says which and why.
    pub fn prepare(
        &self,
        transcript: &Path,
        out: &Path,
        asked: &Asked,
    ) -> Result<(String, i32), String> {
        let run = read(transcript);
        std::fs::create_dir_all(out).map_err(text_err)?;
        let (commit, from) = self.commit_for(&run, asked)?;
        let reached = from.is_some();
        let tree = arm_checkout(out, "");
        let made = own_clone(&self.clone, &tree, &commit)?;
        let change = match asked.change.as_str() {
            "none" => None,
            "" => from.and_then(|t| fair::change_after(&t, &commit, &run.started)),
            named => Some(must_git(&self.clone, &["rev-parse", named])?),
        };
        // a case prepared before has it already
        let applied = change
            .as_deref()
            .filter(|_| made)
            .map(|c| fair::apply(&tree, &commit, c));
        let gate = fair::hand_gate(&self.tools, out);
        self.agent_copies(&tree, &run.agent, asked)?;
        let frozen = Self::freeze(&run, out, &tree)?;
        let sections = fair::place_sections(&tree, &out.join("inputs"))?;
        let meta = json!({"agent": run.agent, "recorded": text_path(transcript), "started": run.started, "commit": commit, "model": asked.model, "effort": asked.effort, "change": change,
            "missing": frozen.missing, "stale": frozen.stale, "rebuild": frozen.rebuild, "omitClaudeMd": asked.omit, "as_subagent": asked.as_subagent});
        let writes = [
            ("prompt.txt", frozen.prompt.clone()),
            ("recorded-reply.md", run.reply.clone()),
            ("meta.json", pretty(&meta).trim_end().to_owned()),
        ];
        for (name, body) in writes {
            std::fs::write(out.join(name), body).map_err(text_err)?;
        }
        let mut shown = format!(
            "{} @ {} ({}) -> {}\n",
            run.agent,
            &commit[..commit.len().min(9)],
            run.started.chars().take(16).collect::<String>(),
            out.display()
        );
        if !frozen.missing.is_empty() {
            let _ = writeln!(
                shown,
                "  MISSING (not a fair re-run): {}",
                frozen.missing.join(", ")
            );
        }
        if !frozen.stale.is_empty() {
            let _ = writeln!(
                shown,
                "  CHANGED SINCE the run (not a fair re-run): {}",
                frozen.stale.join(", ")
            );
        }
        let mut unfair = !frozen.missing.is_empty() || !frozen.stale.is_empty();
        // what the run read is not on record, so the commit is a guess and no change was looked for
        if !asked.at_head && asked.at_commit.is_empty() && !reached {
            unfair = true;
            let _ = writeln!(shown, "  THE JUDGED TREE CANNOT BE READ AT THE RUN (not a fair re-run): name what it read with --at <commit> --change <commit>|none");
        }
        let short = change.as_deref().map(|c| &c[..c.len().min(9)]);
        match applied {
            Some(Ok(left)) => {
                let _ = writeln!(
                    shown,
                    "  change applied, uncommitted: {} (--change none leaves it out); what was written in it after the run is in it too",
                    short.unwrap_or("")
                );
                if !left.is_empty() {
                    let _ = writeln!(
                        shown,
                        "  left out, as telling the outcome: {}",
                        left.join(", ")
                    );
                }
            }
            Some(Err(why)) => {
                unfair = true;
                let _ = writeln!(shown, "  CHANGE NOT APPLIED (not a fair re-run): {why}");
            }
            None if change.is_none() => {
                let _ = writeln!(shown, "  no change taken");
            }
            None => {}
        }
        if !sections.is_empty() {
            let _ = writeln!(shown, "  the judged section, from the bundle:{sections}");
        }
        if !gate {
            let _ = writeln!(
                shown,
                "  no good gate to hand on: a replayed `make` compiles one"
            );
        }
        Ok((shown, i32::from(unfair)))
    }
}

// The folder of map or sheet `name` in the checkout `tree`, from its top, as the project that `clone` is a tree of answers it; none where the
// checkout has no such map, or the project no maps.
//
// # Errors
// The project's program failed or gave no answer.
pub fn folder_of(clone: &Path, tree: &Path, name: &str) -> Result<Option<String>, String> {
    let asked = [&*text_path(tree), name];
    let said = by_name((clone, clone), (MEASURES, "map-folder"), &asked, "")?.unwrap_or_default();
    if said.code != 0 {
        return Err(format!("map-folder {name} failed: {}", said.err.trim_end()));
    }
    let folder = said.out.trim_end();
    Ok((!folder.is_empty()).then(|| folder.to_owned()))
}

// Draws map or sheet `name` in the checkout `tree`, since renders are not tracked: its folder, or none.
//
// # Errors
// As [`folder_of`]'s.
fn render(clone: &Path, tree: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let Some(folder) = folder_of(clone, tree, name)? else {
        return Ok(None);
    };
    let _ = Command::new("make")
        .args(["--no-print-directory", "map", &format!("MAP={folder}")])
        .current_dir(tree)
        .output();
    Ok(Some(tree.join(folder)))
}

// A file's text as the recorded agent read it whole (its Read result, line numbers stripped), or "".
pub fn read_back(records: &[Value], suffix: &str) -> String {
    let blocks = |kind: &'static str| {
        records
            .iter()
            .filter(move |r| r["type"] == kind)
            .filter_map(|r| r["message"]["content"].as_array())
            .flatten()
    };
    let wanted: Vec<&Value> = blocks("assistant")
        .filter(|b| {
            b["type"] == "tool_use"
                && b["name"] == "Read"
                && b["input"]["file_path"]
                    .as_str()
                    .unwrap_or("")
                    .ends_with(suffix)
        })
        .map(|b| &b["id"])
        .collect();
    blocks("user")
        .filter(|b| b["type"] == "tool_result")
        .find(|b| wanted.contains(&&b["tool_use_id"]))
        .map_or_else(String::new, |b| {
            let body = text_of(&b["content"]);
            body.lines()
                .map(|l| literally(&LINE_NUMBER, l, ""))
                .collect::<Vec<_>>()
                .join("\n")
                + "\n"
        })
}

// The dispatch prompt as the recorded agent saw it: its Read, or any tool output holding the whole prompt (a `cat` serves as well as a Read).
pub fn read_dispatch(transcript: &Path, unit: &str) -> String {
    let records = records_of(transcript);
    let text = read_back(&records, &format!("/{unit}/dispatch.md"));
    if !text.is_empty() {
        return text;
    }
    let mark = format!("UNIT: {unit}");
    for block in records
        .iter()
        .filter_map(|r| r["message"]["content"].as_array())
        .flatten()
    {
        let body = text_of(&block["content"]);
        if block["type"] != "tool_result" {
            continue;
        }
        if let Some(i) = body.find(&mark) {
            if let Some(j) = body[i..].find(DISPATCH_END) {
                return format!("{}\n", &body[i..i + j + DISPATCH_END.len()]);
            }
        }
    }
    String::new()
}

impl Trial {
    fn rebuild_side(
        &self,
        tree: &Path,
        name: &str,
        side: &str,
        dest: &Path,
    ) -> Result<bool, String> {
        let Some(folder) = render(&self.clone, tree, name)? else {
            return Ok(false);
        };
        let to = dest.join(side);
        let _ = std::fs::create_dir_all(&to);
        for path in std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            let file = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if SNAP_SUFFIXES.iter().any(|s| file.ends_with(s)) {
                let _ = std::fs::copy(&path, to.join(&file));
            }
        }
        Ok(true)
    }

    // Rebuild each review snapshot the recorded run read: the map drawn at the case's commit (`clone/`) and at main's commit of the time (`main/`),
    // and the dispatch prompt as the recorded agent read it.
    //
    // # Errors
    //
    // Where what it reads, writes or runs fails: the error says which and why.
    pub fn snapshot(&self, out: &Path) -> Result<(String, i32), String> {
        let meta: Value = std::fs::read_to_string(out.join("meta.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .ok_or("meta.json does not read")?;
        let (tree, main_tree) = (arm_checkout(out, ""), arm_checkout(out, "-main"));
        let commit = meta["commit"].as_str().unwrap_or("");
        // the main checkout, or this clone itself where it stands in no git tree
        let mirror =
            Layout::of(&self.clone).map_or_else(|| self.clone.clone(), |l| l.main_checkout());
        // main's tip AT THE TIME, from the mirror's reflog: a commit's own date says when it was made, not when it landed
        let at_main = clone_head_at(&mirror, at(meta["started"].as_str().unwrap_or("")));
        let main_commit = if at_main.is_empty() { commit } else { &at_main };
        own_clone(&self.clone, &main_tree, main_commit)?;
        let (mut shown, mut code) = (String::new(), 0);
        for unit in meta["rebuild"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let name = unit.rsplit("--").next().unwrap_or(unit);
            let dest = tree.join(".git/review-snapshot").join(unit);
            for (side, checkout) in [("clone", &tree), ("main", &main_tree)] {
                if !self.rebuild_side(checkout, name, side, &dest)? {
                    let _ = writeln!(shown, "{unit}: no {name} in the {side} checkout");
                    code = 1;
                }
            }
            let text = read_dispatch(Path::new(meta["recorded"].as_str().unwrap_or("")), unit);
            if !text.is_empty() {
                let _ = std::fs::create_dir_all(&dest);
                let _ = std::fs::write(
                    dest.join("dispatch.md"),
                    literally(&ANY_CLONE, &text, &text_path(&tree)),
                );
            }
            let (a, b) = (
                &commit[..commit.len().min(9)],
                &main_commit[..main_commit.len().min(9)],
            );
            let _ = writeln!(
                shown,
                "{unit}: rebuilt at {a} (main {b}){}",
                if text.is_empty() {
                    "; no dispatch.md read in the recorded run"
                } else {
                    ""
                }
            );
        }
        // The recorded run was dispatched on a green gate. A case's own clone has no gate record, and the reviewer's contract stops on a
        // red `make review-paired-gate`, so the stamp is written, in the case's clone alone.
        let _ = Command::new("scripts/gates/l7r-gate.sh")
            .args(["stamp", "--write", "diagram"])
            .current_dir(&tree)
            .output();
        Ok((shown, code))
    }
}
