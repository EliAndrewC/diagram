// `blocked-fetch-hooks`: a blocked domain is never fetched. The record's own commands ask the same list; this covers what they
// never see: an agent's `WebFetch`, a shell fetch, and a make fetch target before it starts. Every other `WebFetch` or shell fetch
// is written to the clone's log as an attempt, and the URL's earlier attempts come back as context. A mention of a domain is not a
// fetch.
//
// There is no escape, on purpose: a domain leaves the list only by the GM's edit of `research/blocked-domains.json`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::guards::finished_run_hooks::runs::realpath;
use l7r_base::blocked::{blocked, domains, refusal, Rule};
use l7r_base::cited_url::url_id;
use l7r_base::layout::{Layout, Shape};
use l7r_base::listed;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_check_rounds::checks;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_records::attempts;

pub const GUARD: Guard = Guard {
    name: "blocked-fetch-hooks",
    events: &["PreToolUse"],
    matcher: "WebFetch|Bash",
    decide,
};

// CONVENTION: how many characters of what was sought an attempt keeps.
const SOUGHT_CHARS: usize = 300;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static FETCHER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:^|[\s;&|(`$])(?:curl|wget|lynx|w3m|xh|https?)\s|python3?\s+-m\s+urllib")
});
// The make targets that fetch, looked for among the targets `l7r_base::make::invoked` reads: a pattern over the text would take
// `echo make archive` for a run.
const MAKE_FETCH: [&str; 6] = [
    "source-pages",
    "archive",
    "archive-sources",
    "reserve",
    "source-outcome",
    "quote-verbatim",
];
static URL: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?i)(?:https?://)?(?:[a-z0-9-]+\.)+[a-z]{2,}(?:/[^\s'"<>)]*)?"#));
static HEREDOC: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?ms)<<-?\s*(['"]?)(\w+)\1[^\n]*\n.*?^\s*\2\s*$"#));
static HTTP_URL: LazyLock<Regex> = LazyLock::new(|| re(r#"(?i)https?://[^\s'"<>)]+"#));

// What this guard needs from outside the call.
pub(crate) struct Ctx {
    pub(crate) here: PathBuf,
    pub(crate) tree: PathBuf,
}

// The list, through the one reader the record's commands share. A missing file is an empty list. A list that cannot be trusted is
// None, and every fetch then passes here; the record's commands are the ones that refuse on it.
fn rules(tree: &Path) -> Option<Vec<Rule>> {
    domains(&tree.join("research")).ok()
}

// `cmd` with each heredoc gone: a fetch named only in a body is a script's text, refused if blocked yet never logged as an attempt.
fn sans_heredocs(cmd: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for m in HEREDOC.find_iter(cmd).map_while(Result::ok) {
        out.push_str(&cmd[from..m.start()]);
        from = m.end();
    }
    out + &cmd[from..]
}

fn all(pattern: &Regex, cmd: &str) -> Vec<String> {
    pattern
        .find_iter(cmd)
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

// A call's fetch: its URLs, what was sought, whether the guard records it.
struct Fetch {
    urls: Vec<String>,
    sought: String,
    record: bool,
}

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

fn fetch_of(event: &Event) -> Option<Fetch> {
    let input = event.input.get("tool_input")?;
    if event.tool() == "WebFetch" {
        return Some(Fetch {
            urls: vec![field(input, "url").to_owned()],
            sought: field(input, "prompt").trim().to_owned(),
            record: true,
        });
    }
    if event.tool() != "Bash" {
        return None;
    }
    let cmd = field(input, "command");
    let maker = l7r_base::make::invoked(cmd)
        .iter()
        .any(|t| MAKE_FETCH.contains(&t.as_str()));
    let fetcher = found(&FETCHER, cmd);
    if !(fetcher || maker) {
        return None;
    }
    let mut urls = if maker {
        Vec::new()
    } else {
        all(&HTTP_URL, cmd)
    };
    if urls.is_empty() {
        urls = all(&URL, cmd);
    }
    // As the shell will fetch them: a `;` or `&` ending the command is not the URL's, and a URL built from a shell variable is no page anyone can open.
    let urls = urls
        .iter()
        .filter(|u| !u.contains('$'))
        .map(|u| u.trim_end_matches([';', '&', '|']).to_owned())
        .collect();
    Some(Fetch {
        urls,
        sought: cmd.trim().to_owned(),
        record: fetcher && !maker && found(&FETCHER, &sans_heredocs(cmd)),
    })
}

// The session clone a command runs in; None for the main checkout, where nothing is recorded, and for anything outside a clone. In
// the develop branch layout ([`Shape::Layout`]) the clone is the work tree `cwd` stands in, and the main checkout is the one that
// holds the common directory. In the older layout a clone is a repository under `.clones/`.
fn clone_of(cwd: &str, here: &Path) -> Option<PathBuf> {
    let p = realpath(&here.join(cwd));
    if let Some(layout) = Layout::of(&p).filter(|l| l.shape() == Shape::Layout) {
        let main = layout.main_checkout();
        return p
            .ancestors()
            .find(|d| d.join(".git").exists())
            .filter(|t| *t != main)
            .map(Path::to_path_buf);
    }
    p.ancestors()
        .find(|d| {
            d.parent()
                .and_then(Path::file_name)
                .is_some_and(|n| n == ".clones")
                && d.join(".git").exists()
        })
        .map(Path::to_path_buf)
}

// Whether the source archive holds a copy of the URL: its row, found by the archive's own id ([`url_id`]), names a capture's path
// or a copy the GM gave. A row alone is no copy: a page that could not be reached has one too.
fn archived(root: &Path, url: &str) -> bool {
    let uid = url_id(url);
    let row: Value = std::fs::read_to_string(
        root.join("research/archive")
            .join(&uid[..2])
            .join(format!("{uid}.json")),
    )
    .ok()
    .and_then(|t| serde_json::from_str(&t).ok())
    .unwrap_or_default();
    let held = |k: &str| match row.get(k) {
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        _ => false,
    };
    held("path") || held("gm_copies")
}

// PROCESS: PAGE_FETCH_CHECKED_FIRST.every_read_recorded
// PROCESS: PAGE_FETCH_CHECKED_FIRST.earlier_attempts_told
// Each URL's earlier attempts, this fetch written to the log where the guard records it. A log that cannot be read gives None and
// the fetch goes on with nothing said, since the notice only informs.
fn earlier(
    root: &Path,
    urls: &[String],
    fetch: &Fetch,
    route: &str,
    ctx: &Ctx,
) -> Option<Vec<Value>> {
    let kept: String = fetch.sought.chars().take(SOUGHT_CHARS).collect();
    let sought = if kept.is_empty() {
        "(no prompt)"
    } else {
        &kept
    };
    attempts::seen(
        root,
        urls,
        sought,
        route,
        fetch.record,
        &ctx.tree.join("research"),
    )
    .ok()
}

pub(crate) fn judge(event: &Event, session: &Session, ctx: &Ctx) -> Vec<Answer> {
    let Some(fetch) = fetch_of(event) else {
        return Vec::new();
    };
    let Some(list) = rules(&ctx.tree) else {
        return Vec::new();
    };
    let tool = event.tool();
    // PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused
    if let Some((url, rule)) = fetch
        .urls
        .iter()
        .find_map(|u| Some((u, blocked(u, &list)?)))
    {
        let input = event.input.get("tool_input");
        let shown: String = input
            .map_or("", |t| field(t, "command"))
            .chars()
            .take(200)
            .collect();
        log::fire(
            "blocked-fetch",
            "blocked",
            &shown,
            "blocked-domain",
            &event.input,
            session,
        );
        return vec![Answer::Refuse(format!(
            "BLOCKED: {}",
            refusal(url, rule, &format!("this {tool}"))
        ))];
    }
    let urls: Vec<String> = fetch
        .urls
        .iter()
        .filter(|u| {
            if tool == "Bash" {
                u.starts_with("http")
            } else {
                !u.is_empty()
            }
        })
        .cloned()
        .collect();
    let Some(root) = clone_of(field(&event.input, "cwd"), &ctx.here).filter(|_| !urls.is_empty())
    else {
        return Vec::new();
    };
    let Some(reports) = earlier(&root, &urls, &fetch, &tool.to_lowercase(), ctx) else {
        return Vec::new();
    };
    let mut blocks = Vec::new();
    for (url, report) in urls.iter().zip(reports) {
        let said: Vec<String> = report
            .get("lines")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let mut block = attempts_said(url, &said);
        // PROCESS: ARCHIVE_READ_BEFORE_WEB.held_fetch_told
        if archived(&root, field(&report, "plain")) {
            if !block.is_empty() {
                block.push('\n');
            }
            let _ = write!(block, "archive: a copy of {url} is archived - read it with `make archive-find URL='{url}'` before the web");
        }
        if !block.is_empty() {
            blocks.push(block);
        }
    }
    if blocks.is_empty() {
        return Vec::new();
    }
    // PROCESS: GUARD_MESSAGE_TERSE.list_capped
    // the first URL's attempts are said and every URL's kept in a file; where that is no shorter, all are said, since a cap that
    // does not shorten only hides them
    let all = blocks.join("\n");
    let rest = if blocks.len() > 1 {
        listed::kept(&checks::common_dir(&root), &blocks)
    } else {
        String::new()
    };
    let short = format!(
        "{}\nand {} more URL(s)' attempts: `{rest}`",
        blocks[0],
        blocks.len() - 1
    );
    let said = if rest.is_empty() || short.chars().count() >= all.chars().count() {
        all
    } else {
        short
    };
    vec![Answer::Notice(said)]
}

// One URL's attempts as the notice says them: its head and the filter's verdict, then its first attempt and the `make attempts`
// that prints every one, since a URL can have dozens.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn attempts_said(url: &str, said: &[String]) -> String {
    let heads = 1 + usize::from(
        said.get(1)
            .is_some_and(|l| l.starts_with("  filter verdict:")),
    );
    let (head, tried) = said.split_at(heads.min(said.len()));
    let mut out = head.to_vec();
    // the head says what an attempt's line holds, since a line read bare (`Q unknown: unknown`) is cryptic
    if let Some(first) = out.first_mut() {
        *first = first.replacen(
            " earlier attempt(s):",
            " earlier attempt(s) (date Q question: outcome - what was sought):",
            1,
        );
    }
    if !tried.is_empty() {
        out.push(listed::capped_n(
            tried,
            1,
            "  ",
            &format!("make attempts URL='{url}'"),
        ));
    }
    out.join("\n")
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree =
        std::env::var("L7R_GUARD_TREE").map_or_else(|_| here.clone(), l7r_base::kept_tree::files);
    judge(event, session, &Ctx { here, tree })
}

#[cfg(test)]
mod tests;
