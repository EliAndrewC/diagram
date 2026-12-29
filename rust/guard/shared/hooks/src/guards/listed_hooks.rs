// PROCESS: MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
//
// `listed-hooks`: the guards a project hands over (`.settings/project/guards.toml`), asked beside the ones built in here. A line's name is
// the event its program is asked at, `PreToolUse`, or `PreToolUse-<what>` where an event has more than one.
//
// The program is a hook of its own: the event stands on its input as Claude Code gave it, with what the guards before this one rewrote, and
// it answers by the hook protocol - exit 2 and its words on stderr refuse, exit 0 with JSON on stdout holds, rewrites, notes or shows, exit 0
// with nothing lets the call go on. `permissionDecision` `deny` and `ask` refuse too, and JSON that says something not read here is no answer. One thing is added: `onPass` in that JSON is kept until every guard has let the call through, and the
// program is then started once more with `{"hook_event_name": "OnPass", "with": <it>}`, so that what it counts is never spent on a call
// another guard refused.
//
// No answer - it could not be started, is not built (exit 75; its launcher starts the build), or ended by any other exit - is told to the
// agent once a session and logged each time, and the call goes on, as it does past a guard of ours that crashed: refused, every tree would
// stand still until a build of `develop` mended it. A list that this tree itself holds and that does not parse, or names no event of ours, refuses the call, since its
// guards are off by an edit made here. The call that names the list's file passes, and so does one with [`ESCAPE`].
//
// A program kept with develop's tools is built after the guard is, so for some minutes a new guard may ask the program of the build before.
// That is accepted: the two share the hook protocol alone, and an answer the guard does not read is said.
//
// The project is that of the first of these that lists a guard: the directory the call works in, the one the session was opened in
// (`CLAUDE_PROJECT_DIR`), and the checkout this guard serves (`KARO_GUARD_TREE`). So a command run in a scratch repository is still judged.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::protocol::{notice_once, Answer, Event, Guard, OnPass, Reply, ONLY};
use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::once;
use karo_base::state::field;
use karo_os::listed::{asked, start_in_hook};
use karo_os::log;
use karo_os::session::Session;
use karo_os::tool::Said;
use karo_project::listed::{self, Listed};
use karo_text::layout::common_git_dir;

// The guard.
pub const GUARD: Guard = Guard {
    name: "listed-hooks",
    events: &[
        "PreToolUse",
        "PostToolUse",
        "PostToolUseFailure",
        "UserPromptSubmit",
        "SubagentStart",
        "SubagentStop",
        "Stop",
    ],
    matcher: "*",
    decide,
};

// The kind of the list that holds a project's guards.
pub const KIND: &str = "guards";

// The escape from the refusal over a broken list.
pub const ESCAPE: &str = "LISTED_OK";

// The event's name on the input of the second start, after every guard has let the call through.
pub const ON_PASS: &str = "OnPass";

// The event's name on the input that asks a program for the messages of its guards that grow with a list, at their worst case: `root` names
// the tree whose git directory keeps such a list, and it answers `{"messages": [{"guard", "kind", "text"}]}`, or nothing where it has none.
pub const WORST: &str = "WorstMessages";

// The key on the input for the directory the hook was called in: a program is started at the top of its project.
pub const CALLED_IN: &str = "called_in";

// The top of the repository `place` stands in.
fn top(place: &Path) -> Option<PathBuf> {
    let mut all = place.ancestors();
    all.find(|a| a.join(".git").exists()).map(Path::to_path_buf)
}

// The first of `places` whose project lists a guard, and the guards it lists; else why the first list that cannot be read cannot, and the
// tree that asked for it.
fn found(places: &[PathBuf]) -> Result<Option<(PathBuf, Vec<Listed>)>, (PathBuf, String)> {
    let mut failed = None;
    for root in places.iter().filter_map(|p| top(p)) {
        match listed::read(&root, KIND) {
            Ok(all) if all.is_empty() => {}
            Ok(all) => {
                return unasked(&all).map_or(Ok(Some((root.clone(), all))), |why| Err((root, why)))
            }
            Err(why) if root.join(listed::file(KIND)).exists() => return Err((root, why)),
            Err(why) => failed = failed.or(Some((root, why))),
        }
    }
    failed.map_or(Ok(None), Err)
}

// Why `all` holds a program that no event of ours asks, which its project would take for a guard at work.
fn unasked(all: &[Listed]) -> Option<String> {
    let asks = |l: &&Listed| !GUARD.events.iter().any(|e| asked_at(&l.name, e));
    let line = all.iter().find(asks)?;
    let events = GUARD.events.join(", ");
    Some(line.failed(&format!(
        "its line names no event that guards are asked at: {events}"
    )))
}

// Whether the program of the line `name` is asked at `event`.
fn asked_at(name: &str, event: &str) -> bool {
    let more = name.strip_prefix(event);
    more.is_some_and(|m| m.is_empty() || m.starts_with('-'))
}

// Whether the programs of `all` are asked at `event` though no line says so: a list of `SubagentStart` alone is one from before the project's
// guards left this program (F532.T63), which named theirs there so that it was built and kept. A tree that still holds it is judged at a
// call and at a turn's end as one that has the lines, so that no guard goes unasked until every tree has taken them.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
fn from_before(all: &[Listed], event: &str) -> bool {
    matches!(event, "PreToolUse" | "Stop") && all.iter().all(|l| l.name == "SubagentStart")
}

// `karo-guard dropped <word>...`, which the recipe of `make dispatch-dropped` asks in a tree from before the guards moved: answered by the
// program that judges for the tree, whose line ends in `judge`. The refusal that names the recipe still holds there, so a call that
// recorded nothing and exited 0 would leave its session held with no way on. A tree that has the move asks its own list, not this.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
#[must_use]
pub fn dropped(args: &[String]) -> Reply {
    // the recipe names its tree, and a tree with no list is judged by the one this guard serves
    let named = args.iter().skip_while(|a| *a != "--root").nth(1).cloned();
    let served = karo_text::env::opt("KARO_GUARD_TREE");
    let places: Vec<PathBuf> = [named, served]
        .into_iter()
        .flatten()
        .map(PathBuf::from)
        .collect();
    let failed = |why: String| Reply {
        stdout: String::new(),
        stderr: format!("dispatch-dropped: not recorded: {why}\n"),
        code: 1,
    };
    let (root, all) = match found(&places) {
        Ok(Some(found)) => found,
        Ok(None) => return failed("no project here lists its guards".to_owned()),
        Err((_, why)) => return failed(why),
    };
    let judge = all.iter().find_map(|l| {
        let program = l.command.strip_suffix(" judge")?;
        Some((l, program))
    });
    let Some((line, program)) = judge else {
        return failed(format!("no line of {} is a `judge`", listed::file(KIND)));
    };
    // the words are the program's own and hold spaces, so they go beside its line and not in it
    let command = format!("{program} dropped");
    let program = Listed {
        command,
        ..line.clone()
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match asked(&root, &program, &words, "") {
        Ok(said) if said.unbuilt() => failed(program.failed(&said.err)),
        Ok(said) => Reply {
            stdout: said.out,
            stderr: said.err,
            code: said.code,
        },
        Err(why) => failed(why),
    }
}

// The second start of a program whose answer kept something until the call had passed. What it answers is not read: the call is through.
fn passed(with: &Value) {
    let of = |k: &str| with[k].as_str().unwrap_or_default().to_owned();
    let program = Listed {
        name: of("name"),
        command: of("command"),
        list: of("list").into(),
        top: of("top").into(),
    };
    let input = json!({"hook_event_name": ON_PASS, "with": with["with"]}).to_string();
    if let Err(why) = start_in_hook(Path::new(&of("root")), &program, &input) {
        eprintln!("{why}");
    }
}

// What `said`, the exit and output of `program`, answers by the hook protocol.
//
// # Errors
// It is no answer: another exit than 0 and 2.
fn answers(root: &Path, program: &Listed, said: &Said) -> Result<Vec<Answer>, String> {
    match said.code {
        0 => {}
        2 => return Ok(vec![Answer::Refuse(said.err.clone())]),
        code => return Err(program.failed(&format!("exit {code}: {}", said.err))),
    }
    let out = match serde_json::from_str::<Value>(&said.out) {
        Ok(out) if out.is_object() => out,
        _ if said.out.trim().is_empty() => return Ok(Vec::new()),
        _ => return Ok(vec![Answer::Print(said.out.clone())]),
    };
    let mut all = Vec::new();
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let verdict = &out["hookSpecificOutput"]["permissionDecision"];
    // no agent here has anyone to put the question to, so `ask` refuses as `deny` does
    if verdict == "deny" || verdict == "ask" {
        let why = text(&out["hookSpecificOutput"]["permissionDecisionReason"]);
        return Ok(vec![Answer::Refuse(why.unwrap_or_else(|| {
            program.failed("it refused the call and gave no reason")
        }))]);
    }
    if out["decision"] == "block" {
        let why = text(&out["reason"]);
        let bare = || program.failed("it blocked and gave no reason");
        all.push(Answer::StopBlock(why.unwrap_or_else(bare)));
    }
    let more = &out["hookSpecificOutput"];
    all.extend(more.get("updatedInput").cloned().map(Answer::Rewrite));
    all.extend(text(&more["additionalContext"]).map(Answer::Notice));
    all.extend(text(&out["systemMessage"]).map(Answer::Show));
    if let Some(with) = out.get("onPass") {
        let (list, top) = (&program.list, &program.top);
        all.push(Answer::OnPass(OnPass {
            apply: passed,
            with: json!({"root": root, "name": program.name, "command": program.command, "list": list, "top": top, "with": with}),
        }));
    }
    match unread(&out) {
        // a held turn stays held, whatever else was said
        Some(what) if !all.iter().any(|a| matches!(a, Answer::StopBlock(_))) => Err(program
            .failed(&format!(
                "its answer holds `{what}`, which is not understood"
            ))),
        _ => Ok(all),
    }
}

// What `out`, a program's JSON, says that [`answers`] does not read, so that no verdict in a form unknown here passes for none.
fn unread(out: &Value) -> Option<String> {
    let said = |v: &Value, known: &[(&str, Option<&str>)]| {
        let fits = |k: &str, v: &Value| {
            known
                .iter()
                .any(|(n, only)| *n == k && only.is_none_or(|o| v.to_string() == o))
        };
        let mut all = v.as_object().into_iter().flatten();
        all.find(|(k, v)| !fits(k, v))
            .map(|(k, v)| format!("{k}: {v}"))
    };
    let top = [
        ("decision", Some("\"block\"")),
        ("decision", Some("\"approve\"")),
        ("continue", Some("true")),
        ("reason", None),
        ("systemMessage", None),
        ("suppressOutput", None),
        ("hookSpecificOutput", None),
        ("onPass", None),
    ];
    let more = [
        ("permissionDecision", Some("\"allow\"")),
        ("permissionDecisionReason", None),
        ("hookEventName", None),
        ("updatedInput", None),
        ("additionalContext", None),
    ];
    said(out, &top).or_else(|| said(&out["hookSpecificOutput"], &more))
}

// This guard's line in the guard log: what it did, by which rule, and `detail`.
fn fired(event: &Event, session: &Session, (did, rule): (&str, &str), detail: &str) {
    // the log names a guard without its `-hooks`
    log::fire("listed", did, detail, rule, &event.input, session);
}

// What is said of guards that did not judge the call, `why`: once a session, and at a Stop to the GM's screen, since a notice there keeps
// the turn going.
fn unanswered(event: &Event, session: &Session, root: &Path, why: &str) -> Vec<Answer> {
    fired(event, session, ("failed-open", "unanswered"), why);
    let line = format!("listed-hooks: {why}. The project's guards did not judge this call, and it goes on: keep their rules yourself.");
    if event.name.ends_with("Stop") {
        return vec![Answer::Show(line)];
    }
    let file = once::file(&common_git_dir(root), &event.input);
    notice_once(file.as_deref(), GUARD.name, why, line)
}

// A call judged while this tree's own list does not parse.
fn broken(event: &Event, session: &Session, root: &Path, why: &str) -> Vec<Answer> {
    let input = &event.input["tool_input"];
    let list = root.join(listed::file(KIND));
    if event.name != "PreToolUse" {
        return unanswered(event, session, root, why);
    }
    if Path::new(field(input, "file_path")) == list {
        return Vec::new();
    }
    let fix = format!("Mend that file with Edit; a call that names it passes. Another call that cannot wait: {ESCAPE}=\"<reason: 2+ words, 8+ characters>\" in a Bash command.");
    let text = match escape_or_refuse(field(input, "command"), ESCAPE) {
        Escape::Escaped(reason) => {
            // ESCAPE RECORDED HERE: LISTED_OK
            fired(event, session, ("escaped", "list-broken"), &reason);
            return Vec::new();
        }
        Escape::Refused(no_reason) => no_reason,
        Escape::None => {
            format!("BLOCKED (listed-hooks): the project's guards are off: {why}\n{fix}")
        }
    };
    fired(event, session, ("blocked", "list-broken"), &text);
    vec![Answer::Refuse(text)]
}

// The verdict for a call whose project is looked for from `places`, in order.
fn judge(event: &Event, session: &Session, places: &[PathBuf]) -> Vec<Answer> {
    let (root, all) = match found(places) {
        Ok(None) => return Vec::new(),
        Ok(Some(found)) => found,
        Err((root, why)) if root.join(listed::file(KIND)).exists() => {
            return broken(event, session, &root, &why);
        }
        Err((root, why)) => return unanswered(event, session, &root, &why),
    };
    let mut input = event.input.clone();
    // the event's name as this process was told it, which a caller's input may leave out
    input["hook_event_name"] = json!(event.name);
    input[CALLED_IN] = json!(std::env::current_dir().unwrap_or_default());
    let mut out = Vec::new();
    let older = from_before(&all, &event.name);
    let asked = |l: &&Listed| older || asked_at(&l.name, &event.name);
    for program in all.iter().filter(asked) {
        let said = start_in_hook(&root, program, &input.to_string());
        match said.and_then(|s| answers(&root, program, &s)) {
            Ok(said) => {
                // the next program sees the call as this one left it, as the guards built in here do
                if let Some(Answer::Rewrite(to)) =
                    said.iter().rfind(|a| matches!(a, Answer::Rewrite(_)))
                {
                    input["tool_input"] = to.clone();
                }
                out.extend(said);
            }
            Err(why) => out.extend(unanswered(event, session, &root, &why)),
        }
    }
    out
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let env = |k: &str| karo_text::env::opt(k).unwrap_or_default();
    let served = env("KARO_GUARD_TREE");
    // a suite tries the guards of the checkout it stands in, wherever its call is made
    let places = match event.input.get(ONLY) {
        Some(_) => vec![served],
        None => vec![session.cwd.clone(), env("CLAUDE_PROJECT_DIR"), served],
    };
    let places = places.into_iter().filter(|p| p.starts_with('/'));
    judge(
        event,
        session,
        &places.map(PathBuf::from).collect::<Vec<_>>(),
    )
}

#[cfg(test)]
mod tests;
