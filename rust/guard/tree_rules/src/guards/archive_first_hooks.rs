// PROCESS: ARCHIVE_READ_BEFORE_WEB.held_page_read_first
//
// `archive-first-hooks`: THE FIRST WEBFETCH OF A PAGE THE SOURCE ARCHIVE ALREADY HOLDS IS REFUSED WITH THE ARCHIVED TEXT'S PATH, so
// what we have is read before the web is asked again. The same URL fetched again by the same actor passes: the actor has been told of
// the archived copy and wants the live page.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::cited_url::{held_texts, url_id};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_text::layout::Layout;

// The guard.
pub const GUARD: Guard = Guard {
    name: "archive-first-hooks",
    events: &["PreToolUse"],
    matcher: "WebFetch",
    decide,
};

// The archived text's path and its capture date, where the archive holds readable text of `url`. Where
// the capture holds two texts, the second is named on a line of its own: the page's words may stand in it alone.
// The store's home is the main checkout, whichever tree `root` is, a scratch clone inside a tree included; where no `.git` stands above
// `root`, a `.clones/` directory holding it is cut off its path.
pub(crate) fn held(url: &str, root: &Path, store: Option<&str>) -> Option<(String, String)> {
    let mirror = match Layout::project_of(root).or_else(|| Layout::of(root)) {
        Some(layout) => layout.main_checkout(),
        None if root
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|n| n == ".clones") =>
        {
            root.parent()?.parent()?.to_path_buf()
        }
        None => root.to_path_buf(),
    };
    let store = store.map_or_else(
        || l7r_os::tooling_home::path(&mirror, "source-archive"),
        PathBuf::from,
    );
    // the archive's own id, from the function that files a page there: a second reading of a URL here could miss a page that is held
    let uid = url_id(url);
    let row: Value = serde_json::from_str(
        &std::fs::read_to_string(
            root.join("research/archive")
                .join(&uid[..2])
                .join(format!("{uid}.json")),
        )
        .ok()?,
    )
    .ok()?;
    let texts = held_texts(&store.join(row.get("path")?.as_str()?));
    let mut text = texts.first()?.to_string_lossy().into_owned();
    if let Some(second) = texts.get(1) {
        text = format!("{text}\n  {}  (read it too)", second.display());
    }
    let captured: String = field(&row, "captured").chars().take(10).collect();
    Some((text, captured))
}

// PROCESS: ARCHIVE_READ_BEFORE_WEB.second_fetch_live
// Has this actor been refused this URL already, so this fetch is the deliberate second? Records it if not.
fn seen_before(state: &Path, actor: &str, url: &str) -> bool {
    let _ = std::fs::create_dir_all(state);
    let name: String = actor
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "_.-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .take(120)
        .collect();
    let path = state.join(format!("{name}.txt"));
    if std::fs::read_to_string(&path).is_ok_and(|t| t.lines().any(|l| l == url)) {
        return true;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "{url}");
    }
    false
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let state = std::env::var("L7R_ARCHIVE_FIRST_STATE")
        .unwrap_or_else(|_| "/tmp/l7r-archive-first".to_owned());
    judge(
        event,
        session,
        &here,
        Path::new(&state),
        std::env::var("L7R_ARCHIVE_STORE").ok().as_deref(),
    )
}

pub(crate) fn judge(
    event: &Event,
    session: &Session,
    here: &Path,
    state: &Path,
    store: Option<&str>,
) -> Vec<Answer> {
    let url = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "url"));
    if event.tool() != "WebFetch" || !(url.starts_with("http://") || url.starts_with("https://")) {
        return Vec::new();
    }
    let root = here
        .ancestors()
        .find(|d| d.join(".git").exists())
        .unwrap_or(here);
    let Some((text, when)) = held(url, root, store) else {
        return Vec::new();
    };
    // PROCESS: ARCHIVE_READ_BEFORE_WEB.each_actor_first
    let agent = Some(field(&event.input, "agent_id"))
        .filter(|a| !a.is_empty())
        .unwrap_or("main");
    let actor = format!("{}.{agent}", field(&event.input, "session_id"));
    if seen_before(state, &actor, url) {
        return Vec::new();
    }
    log::fire(
        "archive-first",
        "blocked",
        "first-fetch",
        "archived-page",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "\nThe source archive already holds this page (captured {when}) - read it first:\n  {text}\n\n\
It is exact text (a PDF's extracted); a fetch only summarizes.\n\
If you need the LIVE page - is the link still public, has it changed - fetch the same URL again: the second\n\
fetch passes.\n"
    ))]
}

#[cfg(test)]
mod tests;
