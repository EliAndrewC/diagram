// PROCESS: WHO_MAY_WRITE_WHERE.spec_commits_own_feature
// PROCESS: WHO_MAY_WRITE_WHERE.ledger_by_tool
//
// `spec-commit-hooks` (467 T32): A SPEC AGENT'S COMMIT CARRIES ONLY ITS OWN FEATURE'S FILES. `spec-amend` and `spec-cycle` commit in
// the coordinating clone, and on 2026-12-01 several cycles ran there side by side (346, 358, 463 and 467-474): a plain `git commit`
// takes everything staged, so one cycle's commit could sweep in the files another had just staged (0 of 85 spec-agent commits had
// yet, 470 T04's count). So a `git commit` run by either agent (its payload's `agent_type`) is judged by what it would carry, asked
// of git: the staged paths (and the tracked changes under `-a`), or, given a pathspec, the changed paths it names (and the staged
// ones too under `-i`). Each must lie under `specs/<feature>-*/`, the feature the commit's message opens with (`<feature>:` or
// `<feature> <task>:`, the two agents' subjects), or, where no message is given, the one feature the carried paths name. Neither
// commits the review ledger (`docs/records/review-ledger/`, 484 T04) by git (467 T42): two cycles side by side append rows to the one working-tree ledger, and a pathspec
// commit of it takes the other's uncommitted rows too, so `spec-cycle`'s rows are committed by `make ledger-owed ... COMMIT=`, its
// own rows alone, which the refusal names. A path outside is refused, naming the commit limited to the agent's own paths (git leaves
// the rest staged, so the other cycle's commit still carries them) and the command that unstages a path staged by mistake. Every
// other session's and agent's commit passes, as does `SPEC_COMMIT_OK="<reason>"` in the command (recorded). The other side, the
// main session's broad `git add` or commit taking an agent's uncommitted edit, is `swept.rs` (477 T33). A commit of its own paths is
// read for the house style `make quick` holds, a British spelling outside a quotation refused (`style.rs`, 477 T512).
// GUARD_EDIT_OK: 467 T32 - adding a guard, the spec agents' own-paths commit

use std::path::Path;

use crate::protocol::{Answer, Event, Guard};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::shape::{shlex, strip_heredocs};
use crate::shared::spelled::{command_at, names};
use crate::shared::state::field;
use crate::shared::tool::ask_git_private;

// The guard.
pub const GUARD: Guard = Guard {
    name: "spec-commit-hooks",
    // 477 T54: a Bash call's end settles the records it made (`swept::settle`)
    events: &["PreToolUse", "PostToolUse", "PostToolUseFailure"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

const TOKEN: &str = "SPEC_COMMIT_OK";
// The agents held, and the paths outside their feature's directory each may commit: none (`.claude/agents/spec-cycle.md` step 5: the
// task line in `tasks.md` is the feature's own; the review ledger's rows go by `make ledger-owed ... COMMIT=`, 467 T42).
const HELD: [(&str, &[&str]); 2] = [("spec-amend", &[]), ("spec-cycle", &[])];
// The review ledger's folder (484 T04), whose rows a `spec-cycle` commits by `make ledger-owed`, never by git (467 T42).
const LEDGER: &str = crate::shared::ledger::folder::DIR;
// One `git commit` of the command: the directory git runs in, its message (if given inline) and its arguments after `commit`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Commit {
    pub(crate) repo: String,
    pub(crate) message: Option<String>,
    pub(crate) args: Vec<String>,
}

fn joined(base: &str, tail: &str) -> String {
    Path::new(base).join(tail).to_string_lossy().into_owned()
}

// Every `git commit` the command runs, each with the directory it runs in (a `cd` and `-C` followed). Heredoc bodies are payload.
pub(crate) fn commits(cmd: &str, base: &str) -> Vec<Commit> {
    calls(cmd, base, "commit")
}

// Every `git <wanted>` the command runs, as [`commits`] reads a commit (477 T33: `swept` reads `git add` the same way).
pub(crate) fn calls(cmd: &str, base: &str, wanted: &str) -> Vec<Commit> {
    let mut here = base.to_owned();
    let mut out = Vec::new();
    let body = strip_heredocs(cmd);
    for piece in body
        .split("&&")
        .flat_map(|p| p.split("||"))
        .flat_map(|p| p.split([';', '|', '\n']))
    {
        let toks =
            shlex(piece).unwrap_or_else(|| piece.split_whitespace().map(str::to_owned).collect());
        if toks.len() > 1 && toks[0] == "cd" {
            here = joined(&here, &toks[1]);
            continue;
        }
        let g = command_at(&toks);
        if !toks.get(g).is_some_and(|t| names(t, "git")) {
            continue;
        }
        let mut rest = &toks[g + 1..];
        let mut repo = here.clone();
        while rest.len() >= 2 && (rest[0] == "-C" || rest[0] == "-c") {
            if rest[0] == "-C" {
                repo = joined(&repo, &rest[1]);
            }
            rest = &rest[2..];
        }
        let Some((sub, tail)) = rest.split_first() else {
            continue;
        };
        if sub != wanted {
            continue;
        }
        out.push(Commit {
            repo,
            message: message_of(tail),
            args: tail.to_vec(),
        });
    }
    out
}

// The short options of `git commit` that take a value: attached (`-mtext`) or the next word (`-m text`, `-am text`).
const SHORT_VALUED: [char; 4] = ['m', 'F', 'C', 'c'];
// The long options whose value may be the next word.
const LONG_VALUED: [&str; 10] = [
    "--message",
    "--file",
    "--author",
    "--date",
    "--reuse-message",
    "--reedit-message",
    "--fixup",
    "--squash",
    "--template",
    "--trailer",
];

// One word of the commit's options: `Some((option, attached value))` where it takes a value, the option `-m` or `--message`
// style; the value None where it is the next word.
fn valued(a: &str) -> Option<(String, Option<String>)> {
    if let Some(long) = a.strip_prefix("--") {
        let (name, value) = long
            .split_once('=')
            .map_or((long, None), |(n, v)| (n, Some(v.to_owned())));
        let name = format!("--{name}");
        return LONG_VALUED
            .contains(&name.as_str())
            .then_some((name, value));
    }
    let cluster = a.strip_prefix('-').filter(|c| !c.is_empty())?;
    let (at, flag) = cluster
        .char_indices()
        .find(|(_, c)| SHORT_VALUED.contains(c))?;
    let rest = &cluster[at + flag.len_utf8()..];
    Some((
        format!("-{flag}"),
        (!rest.is_empty()).then(|| rest.to_owned()),
    ))
}

// The commit's first `-m`/`--message` value, in any of git's spellings.
fn message_of(args: &[String]) -> Option<String> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--" {
            break;
        }
        let Some((opt, value)) = valued(a) else {
            continue;
        };
        let value = match value {
            Some(v) => Some(v),
            None => it.next().cloned(),
        };
        if opt == "-m" || opt == "--message" {
            return value;
        }
    }
    None
}

// The feature a message opens with: its leading digits, followed by `:` or a space.
pub(crate) fn feature_of(message: &str) -> Option<String> {
    let t = message.trim_start();
    let digits: String = t.chars().take_while(char::is_ascii_digit).collect();
    let next = t[digits.len()..].chars().next();
    (!digits.is_empty() && matches!(next, Some(':' | ' '))).then_some(digits)
}

// The pathspec words of a commit: what is left once options and their values are dropped (everything after `--`).
pub(crate) fn pathspecs(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    let mut after = false;
    for a in args {
        if after {
            out.push(a.clone());
        } else if skip {
            skip = false;
        } else if a == "--" {
            after = true;
        } else if let Some((_, value)) = valued(a) {
            skip = value.is_none();
        } else if !a.starts_with('-') {
            out.push(a.clone());
        }
    }
    out
}

pub(crate) fn short_flag(args: &[String], long: &str, short: char) -> bool {
    args.iter().take_while(|a| *a != "--").any(|a| {
        let cluster = a
            .strip_prefix('-')
            .filter(|c| !c.starts_with('-'))
            .unwrap_or("");
        // in a cluster, the letters after a valued option are its value (`-mall` is a message, not `-a`)
        let flags = cluster
            .find(SHORT_VALUED)
            .map_or(cluster, |at| &cluster[..at]);
        a == long || flags.contains(short)
    })
}

fn lines(repo: &str, args: &[&str]) -> Vec<String> {
    let dir = if Path::new(repo).is_dir() { repo } else { "." };
    ask_git_private(Path::new(dir), repo, args)
        .out
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

// What the commit would carry, as paths from the repository's root, asked of git.
pub(crate) fn carried(c: &Commit) -> Vec<String> {
    let specs = pathspecs(&c.args);
    let mut out = Vec::new();
    if specs.is_empty() || short_flag(&c.args, "--include", 'i') {
        out.extend(lines(&c.repo, &["diff", "--cached", "--name-only"]));
    }
    if specs.is_empty() && short_flag(&c.args, "--all", 'a') {
        out.extend(lines(&c.repo, &["diff", "--name-only"]));
    }
    if !specs.is_empty() {
        // porcelain v1 names every path from the root, a rename as `old -> new`
        let mut query = vec!["status", "--porcelain", "--untracked-files=no", "--"];
        query.extend(specs.iter().map(String::as_str));
        for l in lines(&c.repo, &query) {
            let path = l.get(3..).unwrap_or("");
            out.push(
                path.rsplit(" -> ")
                    .next()
                    .unwrap_or(path)
                    .trim_matches('"')
                    .to_owned(),
            );
        }
    }
    out.sort();
    out.dedup();
    out
}

// The feature directory a path lies under (`specs/<dir>/...`), or None.
fn spec_dir(path: &str) -> Option<&str> {
    let mut parts = path.split('/');
    (parts.next() == Some("specs"))
        .then(|| parts.next())
        .flatten()
        .filter(|_| path.matches('/').count() >= 2)
}

fn of_feature(dir: &str, feature: &str) -> bool {
    dir == feature
        || dir
            .strip_prefix(feature)
            .is_some_and(|r| r.starts_with('-'))
}

// The feature the commit is the agent's for: its message's, else the one feature its paths name.
pub(crate) fn feature_for(c: &Commit, paths: &[String]) -> Option<String> {
    if let Some(f) = c.message.as_deref().and_then(feature_of) {
        return Some(f);
    }
    let mut seen: Vec<String> = paths
        .iter()
        .filter_map(|p| spec_dir(p))
        .map(|d| {
            d.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .filter(|f| !f.is_empty())
        .collect();
    seen.sort();
    seen.dedup();
    (seen.len() == 1).then(|| seen.remove(0))
}

// The carried paths that are not the agent's own.
pub(crate) fn strays(paths: &[String], feature: Option<&str>, extra: &[&str]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| {
            let own = feature.is_some_and(|f| spec_dir(p).is_some_and(|d| of_feature(d, f)));
            !own && !extra.contains(&p.as_str())
        })
        .cloned()
        .collect()
}

// The feature's directory as the clone names it (`specs/467-guard-hook-correctness`), else a pattern.
fn dir_named(repo: &str, feature: &str) -> String {
    let root = lines(repo, &["rev-parse", "--show-toplevel"])
        .into_iter()
        .next()
        .unwrap_or_else(|| repo.to_owned());
    let found = std::fs::read_dir(Path::new(&root).join("specs"))
        .ok()
        .and_then(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| of_feature(n, feature))
                .min()
        });
    format!("specs/{}/", found.unwrap_or_else(|| format!("{feature}-*")))
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let base = Some(field(&event.input, "cwd"))
        .filter(|c| !c.is_empty())
        .map_or_else(
            || {
                std::env::current_dir()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            },
            str::to_owned,
        );
    if event.name != "PreToolUse" {
        swept::settle(event, &base);
        return Vec::new();
    }
    // 477 T33: a writer agent's edit recorded, the main session's broad add or commit judged against the records; 477 T38: the
    // records spent first, a discarded edit's among them
    swept::spend_at(&base);
    swept::record(event, &base);
    let swept = swept::judge(event, session, &base);
    if !swept.is_empty() {
        return swept;
    }
    judge(event, session, &base)
}

pub(crate) fn judge(event: &Event, session: &Session, base: &str) -> Vec<Answer> {
    let kind = field(&event.input, "agent_type");
    let Some((agent, extra)) = HELD.iter().find(|(a, _)| *a == kind) else {
        return Vec::new();
    };
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if !cmd.contains("git") || !cmd.contains("commit") {
        return Vec::new();
    }
    match escape_or_refuse(cmd, TOKEN) {
        Escape::Escaped(why) => {
            log::fire("spec-commit", "escaped", &why, TOKEN, &event.input, session);
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "spec-commit",
                "blocked",
                agent,
                "SPEC_COMMIT_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    for c in commits(cmd, base) {
        let paths = carried(&c);
        let feature = feature_for(&c, &paths);
        let bad = strays(&paths, feature.as_deref(), extra);
        if bad.is_empty() {
            // 477 T512: its own paths, read for the house style `make quick` holds
            let hits = style::hits(&c, &paths);
            if hits.is_empty() {
                continue;
            }
            log::fire(
                "spec-commit",
                "blocked",
                agent,
                "house-style",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(style::refusal(agent, &hits))];
        }
        log::fire(
            "spec-commit",
            "blocked",
            agent,
            "outside-own-feature",
            &event.input,
            session,
        );
        return vec![Answer::Refuse(refusal(
            &c,
            agent,
            feature.as_deref(),
            extra,
            &bad,
        ))];
    }
    Vec::new()
}

// The refusal: the stray paths, the commit limited to the agent's own paths, the unstage, the escape.
pub(crate) fn refusal(
    c: &Commit,
    agent: &str,
    feature: Option<&str>,
    extra: &[&str],
    bad: &[String],
) -> String {
    let listed = bad
        .iter()
        .take(10)
        .map(|p| format!("  {p}"))
        .collect::<Vec<_>>()
        .join("\n");
    let more = if bad.len() > 10 {
        format!("\n  ... and {} more", bad.len() - 10)
    } else {
        String::new()
    };
    let own = match feature {
        Some(f) => {
            let mut spec = vec![dir_named(&c.repo, f)];
            spec.extend(extra.iter().map(|e| (*e).to_owned()));
            let msg = c.message.clone().unwrap_or_else(|| format!("{f}: <the amendment in a line>"));
            format!(
                "Commit your own paths only:\n  \
git -C {} commit -m {} -- {}\n",
                c.repo,
                quoted(&msg),
                spec.join(" ")
            )
        }
        None => "No feature: open the message with it (`-m \"<feature>: ...\"`) and limit the commit to its paths:\n  \
git -C <clone> commit -m \"<feature>: ...\" -- specs/<feature dir>/\n"
            .to_owned(),
    };
    let ledger = if agent == "spec-cycle"
        && bad
            .iter()
            .any(|p| crate::shared::ledger::folder::is_ledger(p))
    {
        format!(
            "Your ledger rows alone (another cycle's rows in the tree stay its own):\n  \
make ledger-owed WRITE=\"<...>\" AGENT=\"<ids>\" COMMIT=\"{f} <task>: its ledger rows\"\n\
Rows already written without COMMIT=: if `git -C {repo} status --short -- {LEDGER}` shows only yours (a new month file among them), add and commit it whole:\n  \
git -C {repo} add -- {LEDGER} && {TOKEN}=\"<reason>\" git -C {repo} commit -m '{f} <task>: its ledger rows' -- {LEDGER}\n",
            repo = c.repo,
            f = feature.unwrap_or("<feature>"),
        )
    } else {
        String::new()
    };
    format!(
        "\n\u{1b}[1mBLOCKED: a {agent} commit carries only its own feature's files.\u{1b}[0m\n\
Outside {}:\n{listed}{more}\n\n\
{own}{ledger}\
A path you staged by mistake:  git -C {} restore --staged -- <path>\n\
To commit as it stands: {TOKEN}=\"<reason, two words or more>\" in the command.\n",
        feature.map_or_else(
            || "any one feature's directory".to_owned(),
            |f| format!("feature {f}'s directory")
        ),
        c.repo,
    )
}

fn quoted(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

mod style;
pub(crate) mod swept;
#[cfg(test)]
mod tests;
