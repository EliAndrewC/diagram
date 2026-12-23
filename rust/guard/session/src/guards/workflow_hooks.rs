// `workflow-hooks` (feature 383 amendment 7, FR-045; ported from the shell of the same name and `lib/hm_workflow.py`, feature 449 T040): A WORKFLOW CALL IS
// HELD TO THE GUARDS ITS AGENTS WOULD MEET AS AGENT CALLS, because no Agent hook fires for an agent a workflow spawns (research R20). An untyped `agent(` is
// refused (`GP_OK` with a reason is the escape, its model decided as an ad-hoc Agent call's is: a reading tier named - an untyped stage may only read; a typed ad-hoc call the same, or no model and `SESSION_MODEL:` in the call where its type is measured to inherit, 451 T216, T217); a defined agent of this project runs through the saved `check-wave` workflow; and each unit of
// `check-wave` is put through every `PreToolUse` hook an Agent call meets, the first refusal refusing the whole run. A script the
// other rules pass has each ad-hoc `agent()` call put through `builder_brief_hooks::dispatched` (451 T360, 470 T116), so a builder sent into a pool
// tree from a workflow carries the brief's marker, and goes as the `builder` agent (no model, the one defined type not `GUARDED`), as an Agent dispatch must: its prompt is the call's first argument, read where it
// is a string literal or literals joined by `+`, escapes unescaped. NOT read: a prompt held in a variable or built by a call, and a
// tree or marker interpolated as `${...}` - such a call passes unseen.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use crate::guards::agent_model_hooks::{decided, inheriting, session_type, INHERITS, READING};
use crate::guards::builder_brief_hooks::{self, Said};
use l7r_base::builder_pool;
use l7r_base::layout;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::sha256;
use l7r_base::state::field;
use l7r_base::tool::ask;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane::builder_brief;
use l7r_tree_walk::tree::realpath;

// The guard.
pub const GUARD: Guard = Guard {
    name: "workflow-hooks",
    events: &["PreToolUse"],
    matcher: "Workflow",
    decide,
};

// The jobs the appended system prompt authorizes a workflow for (`rust/gate/crates/checks/src/checks/documents/agent_waves.rs` holds the two equal). Not spec-fidelity: its round hook rewrites the
// prompt, which a workflow cannot carry. The GM, 2026-10-26: "I also do pre-authorize the translation check as a wave job";
// 2026-12-11, of process-format: "yes you may add that to the list" (483 T38).
pub(crate) const WAVE_JOBS: [&str; 17] = [
    "source-applicability",
    "quote-check",
    "settlement-review",
    "entry-drift",
    "modal-depiction",
    "record-format",
    "impl-drift",
    "modal-research",
    "building-review",
    "source-reader",
    "glyph-check",
    "modal-form",
    "round-arbiter",
    "claims-triage",
    "modal-triage",
    "translation-check",
    "process-format",
];
const WAVE: &str = "check-wave";

// THE SAVED CLOSE-OUT (485 T133; the GM 2026-12-16: "scripting the close-out sequence since making things mechanical is almost
// always a win"): `.claude/workflows/close-out.js` runs a procedure task's close-out, each judgment one of these defined types and
// each branch a condition on its structured verdict, so its prompts - bundle paths printed mid-run - are never known before the run
// as check-wave's are. It may dispatch these alone, by name, by its file or by a file holding its text (a resume's persisted copy,
// 485 T157); an inline script, or any other file, naming one is still the GUARDED rule's,
// and the stopping rule and round caps those guards held are the script's own conditions.
// GUARD_EDIT_OK: 485 T156 - adding an operation: spec-fidelity, the plan review of a fix round's builder, which has no Agent tool
// inside the workflow; one round, a BLOCKED stopping the close-out, so the round hook's later-round rewrite is never owed there.
const CLOSE_OUT: &str = "close-out";
const CLOSE_OUT_TYPES: [&str; 9] = [
    "close-out-runner",
    "process-format",
    "verdict-apply",
    // GUARD_EDIT_OK: 490 T68 - adding an operation: the set-aside findings' facts read between two applies, read-only
    "fix-reader",
    "claims-triage",
    "process-drift",
    "round-arbiter",
    "builder",
    // GUARD_EDIT_OK: 485 T156 - adding an operation: a fix round's plan review
    "spec-fidelity",
];

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static GP_ESCAPE: LazyLock<Regex> = LazyLock::new(|| re(r#"GP_OK\s*[=:]\s*["']?\S+\s+\S+"#));
static AGENT_TYPE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"\bagentType\s*:\s*(?:(['"`])([\w-]+)\1|(\S))"#));
static NAMES_WAVE: LazyLock<Regex> = LazyLock::new(|| re(r#"['"`]check-wave['"`]"#));
static MODEL: LazyLock<Regex> = LazyLock::new(|| re(r"\bmodel\s*:\s*"));
static MODEL_VALUE: LazyLock<Regex> = LazyLock::new(|| re(r#"^(?:(['"`])([\w.-]*)\1|(\S))"#));
// PROCESS: AGENT_MODEL_BY_WORK_KIND.scripts_held_alike
// `SESSION_MODEL: <reason>` in a call's text - its prompt or a comment (451 T216, `agent_model_hooks`' marker), also behind a
// prompt's escaped line break (`\nSESSION_MODEL:`, where no word boundary stands; 485 T145).
static SESSION_MODEL: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:\b|(?<=\\n))SESSION_MODEL:[ \t]*([^\n'"`*\\]*)"#));

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// The end of a call opened before `from`, its parentheses balanced (quotes and template strings skipped).
fn call_end(script: &[u8], from: usize) -> usize {
    let (mut depth, mut i, mut quote) = (1_usize, from, 0_u8);
    while i < script.len() && depth > 0 {
        let c = script[i];
        if quote != 0 {
            if c == b'\\' {
                i += 1;
            } else if c == quote {
                quote = 0;
            }
        } else if matches!(c, b'\'' | b'"' | b'`') {
            quote = c;
        } else if matches!(c, b'(' | b'[' | b'{') {
            depth += 1;
        } else if matches!(c, b')' | b']' | b'}') {
            depth -= 1;
        }
        i += 1;
    }
    i.min(script.len())
}

// The script with every comment's bytes blanked, its length kept: a `//` comment to its line's end, a `/* */` one whole, either
// only where it opens outside a string (485 T157: T136's close-out was refused for the words "an agent() of its defined type" in a
// comment, read as an untyped call; and a quote in a comment opened a string the scanner never closed).
fn comments_blanked(script: &str) -> String {
    let b = script.as_bytes();
    let mut out = b.to_vec();
    let (mut i, mut quote) = (0_usize, 0_u8);
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if quote != 0 {
            if c == b'\\' {
                i += 1;
            } else if c == quote {
                quote = 0;
            }
        } else if matches!(c, b'\'' | b'"' | b'`') {
            quote = c;
        } else if c == b'/' && matches!(next, Some(b'/' | b'*')) {
            let end = if next == Some(b'/') {
                b[i..]
                    .iter()
                    .position(|&x| x == b'\n')
                    .map_or(b.len(), |n| i + n)
            } else {
                b[i + 2..]
                    .windows(2)
                    .position(|w| w == b"*/")
                    .map_or(b.len(), |n| i + 2 + n + 2)
            };
            out[i..end].iter_mut().for_each(|x| *x = b' ');
            i = end;
            continue;
        }
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

// The text of each `name(...)` call in a script, as written - its own comments kept, where its `SESSION_MODEL:` may stand - each
// found, and its end balanced, on the script with its comments blanked.
fn calls(script: &str, name: &str) -> Vec<String> {
    let opening = re(&format!(r"(?<![\w.$]){name}\s*\("));
    let code = comments_blanked(script);
    let (bytes, blanked) = (script.as_bytes(), code.as_bytes());
    opening
        .find_iter(&code)
        .map_while(Result::ok)
        .map(|m| {
            let end = call_end(blanked, m.end());
            String::from_utf8_lossy(&bytes[m.start()..end]).into_owned()
        })
        .collect()
}

// A call's `agentType`: its literal, `?` when it is an expression, None when the call names none.
fn agent_type(call: &str) -> Option<String> {
    let m = AGENT_TYPE.captures(call).ok().flatten()?;
    Some(m.get(2).map_or("?", |g| g.as_str()).to_owned())
}

// The call with every string's contents blanked, byte for byte, its quotes kept: where a key of the options stands, apart from a
// prompt that only says `model: opus` (451 T216 - a prompt's words named the model, and a correct call was refused).
fn strings_blanked(call: &str) -> String {
    let mut quote = 0_u8;
    let mut skip = false;
    let out = call
        .bytes()
        .map(|c| {
            if quote == 0 {
                if matches!(c, b'\'' | b'"' | b'`') {
                    quote = c;
                }
                return c;
            }
            if skip {
                skip = false;
            } else if c == b'\\' {
                skip = true;
            } else if c == quote {
                quote = 0;
                return c;
            }
            b' '
        })
        .collect();
    String::from_utf8(out).unwrap_or_default()
}

// A call's `model` option: its literal, `?` when it is an expression, None when the call names none.
fn model_of(call: &str) -> Option<String> {
    let blanked = strings_blanked(call);
    let at = MODEL.find(&blanked).ok().flatten()?.end();
    let m = MODEL_VALUE.captures(&call[at..]).ok().flatten()?;
    Some(m.get(2).map_or("?", |g| g.as_str()).to_owned())
}

// Does the call carry `SESSION_MODEL:` with a reason that clears the escapes' floor?
fn session_marked(call: &str) -> bool {
    SESSION_MODEL
        .captures_iter(call)
        .map_while(Result::ok)
        .any(|c| c.get(1).is_some_and(|g| decided(g.as_str().trim())))
}

fn defined(root: &Path) -> Vec<String> {
    std::fs::read_dir(root.join(".claude/agents"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".md")?.to_owned()))
        .collect()
}

// A refused builder's call as its reader tells it apart: its prompt's first 40 characters, `...` where more follow (message-check,
// 2026-11-27: the whole call's 120 characters were a scratch path and a cut token).
fn opening(prompt: &str) -> String {
    let flat = prompt.replace('\n', " ");
    let head: String = flat.chars().take(40).collect();
    if head.len() < flat.len() {
        head + "..."
    } else {
        head
    }
}

fn short(call: &str) -> String {
    call.chars()
        .take(120)
        .collect::<String>()
        .replace('\n', " ")
}

// Why an inline or file script is refused, or "". `own`: the defined types the script may dispatch in place of the GUARDED rule - the
// saved close-out's list for its own file (485 T133), none for any other script.
fn script_verdict(script: &str, root: &Path, own: &[&str]) -> String {
    if calls(script, "workflow")
        .iter()
        .any(|c| found(&NAMES_WAVE, c))
    {
        return "SCRIPT check-wave is run by name from the Workflow tool, its args written out, never from inside a script".to_owned();
    }
    let gp = found(&GP_ESCAPE, script);
    let (mut used, mut marked) = (false, false);
    let ours = defined(root);
    for call in calls(script, "agent") {
        let kind = agent_type(&call);
        if kind.is_none() && !gp {
            return format!("UNTYPED {}", short(&call));
        }
        used = used || kind.is_none();
        // PROCESS: AGENT_MODEL_BY_WORK_KIND.scripts_held_alike
        // 470 T116: the builder's own agent is no check - a script sends it as an Agent dispatch does, on the session's model where its
        // file pins none (`agent_model_hooks::session_typed`'s rule), its brief held by `briefs` below
        let builder = kind.as_deref() == Some(builder_brief::AGENT)
            && session_type(&root.join(format!(".claude/agents/{}.md", builder_brief::AGENT)));
        if builder {
            match model_of(&call) {
                Some(m) => return format!("SESSION {} {m} {}", builder_brief::AGENT, short(&call)),
                None => continue,
            }
        }
        if kind.as_deref().is_some_and(|k| own.contains(&k)) {
            continue;
        }
        if let Some(k) = kind.as_ref().filter(|k| *k == "?" || ours.contains(k)) {
            return format!("GUARDED {k}");
        }
        // PROCESS: AGENT_MODEL_BY_WORK_KIND.scripts_held_alike
        // An ad-hoc call's model, by `agent_model_hooks`' rule (451 T216): a reading tier named, or none and the marker - the marker only on a
        // type measured to inherit (`INHERITS`, 451 T217). `agentType` is "resolved from the same registry as the Agent tool" (the
        // workflow-authoring reference, read 2026-11-24), so a typed call's definition can set its model as an Agent dispatch's does. A call with
        // NO type (`-` here) is "the default workflow subagent", not `general-purpose`: the reference says its omitted model "inherits the
        // main-loop model", but nobody probed it as the listed types were, so it is held as any unmeasured type is (spec-fidelity, 451 T217:
        // one standard for the unprobed) - it reads, on a named tier, or the call names `general-purpose`.
        let pinned = kind.map_or_else(
            || Some("-".to_owned()),
            |k| Some(k).filter(|k| !INHERITS.contains(&k.as_str())),
        );
        match (model_of(&call), pinned) {
            (Some(m), _) if READING.contains(&m.as_str()) => {}
            (_, Some(k)) => return format!("PINNED {k} {}", short(&call)),
            (m, None) => match m {
                Some(m) => return format!("NAMED {m} {}", short(&call)),
                None if session_marked(&call) => marked = true,
                None => return format!("MODEL {}", short(&call)),
            },
        }
    }
    match (used, marked) {
        (true, true) => "ESCAPED MARKED",
        (true, false) => "ESCAPED",
        (false, true) => "MARKED",
        (false, false) => "",
    }
    .to_owned()
}

// The string literal opening at `text[0]` (a quote), unescaped - `\n`, `\t` and an escaped character read as JavaScript reads them, a
// template's `${...}` left as written - and the rest of `text` after it; none where `text` opens no literal or the literal is open.
fn literal(text: &str) -> Option<(String, &str)> {
    let quote = text
        .chars()
        .next()
        .filter(|c| matches!(c, '\'' | '"' | '`'))?;
    let (mut out, mut chars) = (String::new(), text[1..].char_indices());
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                e => out.push(e),
            },
            c if c == quote => return Some((out, &text[i + 2..])),
            c => out.push(c),
        }
    }
    None
}

// An `agent(...)` call's prompt, its first argument, where that is a literal or literals joined by `+`; none where it is any other
// expression (a variable, a call), which this guard cannot read (451 T360).
fn prompt_of(call: &str) -> Option<String> {
    let mut rest = call[call.find('(')? + 1..].trim_start();
    let mut prompt = String::new();
    loop {
        let (part, after) = literal(rest)?;
        prompt.push_str(&part);
        match after.trim_start().strip_prefix('+') {
            Some(more) => rest = more.trim_start(),
            None => return Some(prompt),
        }
    }
}

// What `builder_brief_hooks` says of each ad-hoc `agent()` call whose prompt is a literal (451 T360): a builder sent from a workflow
// is held to the marker and to the builder agent's type as an Agent dispatch is (`dispatched`, 470 T116) - any other defined type is
// the `GUARDED` rule's. None of the pool's registries is read for
// a script that names no clone's tree, no marker and no STOP POINT line.
fn briefs(script: &str, clones: &Path) -> Vec<(Said, String)> {
    // a pool tree stands under the resolver's `.clones/` today and `.worktrees/` in the develop branch layout (463 T025, FR-008: a
    // script naming only `.worktrees/` passed unread before it)
    let tree_dir = [layout::CLONES, layout::WORKTREES]
        .iter()
        .any(|d| script.contains(&format!("{d}/")));
    let marked = [builder_brief::MARKER, builder_brief::STOP]
        .iter()
        .any(|s| script.contains(s));
    if !tree_dir && !marked {
        return Vec::new();
    }
    let pool = builder_pool::pools(clones);
    calls(script, "agent")
        .iter()
        .filter_map(|call| {
            let kind = agent_type(call).unwrap_or_default();
            let prompt = prompt_of(call)?;
            let label = opening(&prompt);
            let input = json!({"tool_name": "Agent", "tool_input": {"subagent_type": kind, "prompt": prompt}});
            // PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_required
            // PROCESS: BUILDER_BRIEF_FROM_TOOLING.builder_agent
            Some((builder_brief_hooks::dispatched(&input, &pool), label))
        })
        .filter(|(said, _)| *said != Said::Pass)
        .collect()
}

// The builder-brief rule's answer on a script the other rules passed: its first refusal, each escape logged.
fn brief_answers(event: &Event, session: &Session, ctx: &Ctx) -> Vec<Answer> {
    let script = script_of(event, ctx);
    // every registry from the resolver's main checkout: the checkout's own (the new layout's) first, then each clone's (463 T004)
    for (said, call) in briefs(&script, &session.main().join(layout::CLONES)) {
        if let Said::Escaped(why) = &said {
            log::fire(
                "builder-brief",
                "escaped",
                why,
                "builder-brief-ok",
                &event.input,
                session,
            );
        }
        if let Some((text, rule)) = builder_brief_hooks::refusal(&said) {
            log::fire(
                "builder-brief",
                "blocked",
                &call,
                rule,
                &event.input,
                session,
            );
            // a script names the type `agentType` (470 T116): the Agent tool's words, said in the script's
            let text = text
                .replace("Send the same prompt", "Send the same call")
                .replace("subagent_type", "agentType");
            return vec![Answer::Refuse(format!(
                "{text}\n(Workflow agent() call: '{call}')"
            ))];
        }
    }
    Vec::new()
}

// The `PreToolUse` hook commands an Agent call meets, in order; an entry with no matcher takes every tool, Agent among them.
fn agent_hooks(settings: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(settings).unwrap_or_default();
    let data: Value = serde_json::from_str(&text).unwrap_or_default();
    let mut out = Vec::new();
    let entries = data.pointer("/hooks/PreToolUse").and_then(Value::as_array);
    for m in entries.into_iter().flatten() {
        let matcher = field(m, "matcher");
        if matcher.is_empty() || found(&re(&format!("^(?:{matcher})$")), "Agent") {
            let hooks = m.get("hooks").and_then(Value::as_array);
            out.extend(
                hooks
                    .into_iter()
                    .flatten()
                    .filter(|h| !matches!(field(h, "type"), t if !t.is_empty() && t != "command"))
                    .map(|h| field(h, "command").to_owned()),
            );
        }
    }
    out
}

fn run_id(event: &Event) -> String {
    let given = field(&event.input, "tool_use_id");
    if !given.is_empty() {
        return given.to_owned();
    }
    let input = event
        .input
        .get("tool_input")
        .map(Value::to_string)
        .unwrap_or_default();
    sha256::hex(input.as_bytes())[..12].to_owned()
}

// What this guard needs from outside the call.
pub(crate) struct Ctx {
    pub(crate) root: PathBuf,
    pub(crate) settings: PathBuf,
}

// One prompt the run can launch.
struct Launch {
    tag: String,
    kind: String,
    prompt: String,
    label: String,
}

// Every prompt a run can launch - each unit, and each verify step it declares - or why the args are refused.
fn launches(args: &Value, kind: &str) -> Result<Vec<Launch>, String> {
    let mut out = Vec::new();
    for (n, u) in args
        .get("units")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let (label, prompt) = (field(u, "label"), u.get("prompt").and_then(Value::as_str));
        let Some(prompt) = prompt.filter(|_| u.is_object() && !label.is_empty()) else {
            return Err(format!("ARGS unit {n} needs a label and a prompt"));
        };
        out.push(Launch {
            tag: n.to_string(),
            kind: kind.to_owned(),
            prompt: prompt.to_owned(),
            label: label.to_owned(),
        });
        let then = u.get("then").filter(|t| !t.is_null());
        let steps = match then.map(Value::as_array) {
            None => &[][..],
            Some(Some(s)) => s,
            Some(None) => {
                return Err(format!(
                    "ARGS unit {label}: then is a list of {{agentType, prompt}}"
                ))
            }
        };
        for (k, step) in steps.iter().enumerate() {
            let typ = field(step, "agentType");
            let Some(asked) = step
                .get("prompt")
                .and_then(Value::as_str)
                .filter(|_| WAVE_JOBS.contains(&typ))
            else {
                return Err(format!("ARGS unit {label}: verify step {k} needs a prompt and an agentType among the wave jobs"));
            };
            out.push(Launch {
                tag: format!("{n}.{k}"),
                kind: typ.to_owned(),
                prompt: asked.to_owned(),
                label: format!("{label} / {typ}"),
            });
        }
    }
    Ok(out)
}

// A refused run launches nothing: its dispatches the check tracking recorded go. `hm_checks` by path until T048 ports it, on a refused wave alone.
fn drop_run(event: &Event, prefix: &str, _ctx: &Ctx) {
    l7r_check_rounds::checks::rounds::drop_run(field(&event.input, "cwd"), prefix);
}

// Why a `check-wave` run is refused, or "": its args' form, then each unit through the Agent hooks.
fn wave_verdict(event: &Event, ctx: &Ctx) -> String {
    let null = Value::Null;
    let args = event.input.pointer("/tool_input/args").unwrap_or(&null);
    if args.is_string() {
        return "ARGS args is a JSON string - pass the object itself: args: {agentType: ..., units: [...]}".to_owned();
    }
    if args
        .get("units")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
    {
        return "ARGS check-wave needs args {agentType: \"<job>\", units: [{label, prompt}, ...]}"
            .to_owned();
    }
    let kind = field(args, "agentType");
    if !WAVE_JOBS.contains(&kind) {
        return format!(
            "JOB `{kind}` is not an authorized wave job ({})",
            WAVE_JOBS.join(", ")
        );
    }
    let hooks = agent_hooks(&ctx.settings);
    let run = run_id(event);
    let all = match launches(args, kind) {
        Ok(all) => all,
        Err(why) => return why,
    };
    let cwd = field(&event.input, "cwd");
    let dir = if cwd.is_empty() {
        Path::new(".")
    } else {
        Path::new(cwd)
    };
    // the commands are the settings of `ctx.root`, run with that tree as the project dir, as the harness runs a tree's own (451 T169:
    // each entry is `"$CLAUDE_PROJECT_DIR"/scripts/hooks/l7r-hook <event>`, so under a session whose project dir is another tree, one
    // without the launcher, a replay ran nothing, exit 127, and its unit went through unguarded)
    let project = format!("CLAUDE_PROJECT_DIR={}", ctx.root.display());
    for launch in all {
        let unit = json!({
            "session_id": event.input.get("session_id"),
            "transcript_path": event.input.get("transcript_path"),
            "cwd": event.input.get("cwd"),
            "hook_event_name": "PreToolUse",
            "tool_name": "Agent",
            "tool_use_id": format!("wave:{run}:{}", launch.tag),
            "tool_input": {"subagent_type": launch.kind, "prompt": launch.prompt, "description": launch.label, "run_in_background": true},
        })
        .to_string();
        for cmd in &hooks {
            let said = ask(
                dir,
                "env",
                &["L7R_WAVE_UNIT=1", &project, "bash", "-c", cmd],
                &unit,
            );
            if said.code == 2 {
                drop_run(event, &format!("wave:{run}:"), ctx);
                return format!("UNIT {}\n{}", launch.label, said.err.trim());
            }
        }
    }
    String::new()
}

// What the decider says: "", `WAVE-PASSED`, `ESCAPED`, `MARKED` (a call on the session's model), both, or the refusal's kind and words.
pub(crate) fn verdict(event: &Event, ctx: &Ctx) -> String {
    let null = Value::Null;
    let ti = event.input.get("tool_input").unwrap_or(&null);
    let (name, path) = (field(ti, "name"), field(ti, "scriptPath"));
    let wave_file = realpath(
        &ctx.root
            .join(".claude/workflows")
            .join(format!("{WAVE}.js")),
    );
    if name == WAVE || (!path.is_empty() && realpath(Path::new(path)) == wave_file) {
        let why = wave_verdict(event, ctx);
        return if why.is_empty() {
            "WAVE-PASSED".to_owned()
        } else {
            why
        };
    }
    let close_out = realpath(
        &ctx.root
            .join(".claude/workflows")
            .join(format!("{CLOSE_OUT}.js")),
    );
    // by its file, or by any file holding its text: a resume runs by scriptPath, the run's persisted copy (485 T157: T136's resume
    // was refused `GUARDED`), and a copy changed from the saved text is any other script
    let saved = |p: &str| {
        let text = std::fs::read_to_string(p).unwrap_or_default();
        realpath(Path::new(p)) == close_out
            || (!text.is_empty() && std::fs::read_to_string(&close_out).ok() == Some(text))
    };
    let own: &[&str] = if name == CLOSE_OUT || (!path.is_empty() && saved(path)) {
        &CLOSE_OUT_TYPES
    } else {
        &[]
    };
    script_verdict(&script_of(event, ctx), &ctx.root, own)
}

// The script a Workflow call runs: its file, its saved workflow's or its inline text ("" where a file cannot be read).
fn script_of(event: &Event, ctx: &Ctx) -> String {
    let null = Value::Null;
    let ti = event.input.get("tool_input").unwrap_or(&null);
    let (name, path) = (field(ti, "name"), field(ti, "scriptPath"));
    if !path.is_empty() {
        std::fs::read_to_string(path).unwrap_or_default()
    } else if !name.is_empty() {
        std::fs::read_to_string(
            ctx.root
                .join(".claude/workflows")
                .join(format!("{name}.js")),
        )
        .unwrap_or_default()
    } else {
        field(ti, "script").to_owned()
    }
}

const TRAILER: &str = "(rust/guard/session/src/guards/workflow_hooks.rs; feature 383 amendment 7)";
const PASSED: &str = "check-wave: every unit passed the Agent guards. When this run finishes, `make wave-report` measures it - each agent's first-request cache read and write, and the main session's wakes - against the last hand-launched wave (feature 383 FR-046).";

// PROCESS: AGENT_MODEL_BY_WORK_KIND.scripts_held_alike
// An ad-hoc call's two compliant forms, as `agent_model_hooks` holds an ad-hoc Agent call to them (451 T216). Printed only for a call whose type
// is in `INHERITS` (any other is `PINNED`), so it names no types; and no file
// (message-check, 451 T217). It ends unstopped: `MODEL` adds whose model the call then runs on, which `NAMED`'s own why line already says.
const MODEL_RULE: &str = "Read, fetch, translate or extract: model: \"sonnet\". Judge or build: NO model and\n`SESSION_MODEL: <what it judges or builds, two words or more>` inside the call (prompt or comment)";

fn bold(line: &str) -> String {
    format!("\n\u{1b}[1mBLOCKED: {line}\u{1b}[0m\n")
}

fn refusal(got: &str) -> String {
    let (kind, rest) = got.split_once(' ').unwrap_or((got, ""));
    let body = match kind {
        // The ~35k: the default subagent loads every CLAUDE.md and every tool, a typed agent whose file omits them ~4k (feature 383 research R20).
        "UNTYPED" => format!("{}A default subagent costs ~35k tokens, a typed one ~4k. Pass agentType: \"<its .claude/agents/ name>\"\non every agent() call. A deliberate untyped stage, which may only read: GP_OK: <reason, two words or more> in the script and\nmodel: \"sonnet\" in the call.\n", bold(&format!("an agent() call with no agentType: {rest}"))),
        "MODEL" => format!("{}{MODEL_RULE}, so it runs on the\nsession's model.\n", bold(&format!("an ad-hoc agent() call names no model and carries no SESSION_MODEL: {rest}"))),
        "NAMED" => {
            let (model, call) = rest.split_once(' ').unwrap_or((rest, ""));
            let why = if model == "?" {
                "`?` is a model computed at run time, which nothing can read - name a literal.\n"
            } else {
                "A named model would not follow the session's when the GM switches it.\n"
            };
            format!("{}{why}{MODEL_RULE}.\n", bold(&format!("an ad-hoc agent() call names the model `{model}`: {call}")))
        }
        "PINNED" => {
            let (typ, call) = rest.split_once(' ').unwrap_or((rest, ""));
            let head = if typ == "-" {
                format!("an agent() call with no agentType is not measured to run on the session's model: {call}")
            } else {
                format!("an agent() call of type `{typ}` would not run on the session's model: {call}")
            };
            format!("{}Only {} inherit it. To read, fetch, translate or extract, name model: \"sonnet\"; for anything that judges or\nbuilds, agentType: \"general-purpose\" with NO model and `SESSION_MODEL: <what it judges or builds, two words or more>`\ninside the call - in its prompt or a comment.\n", bold(&head), inheriting())
        }
        "SESSION" => {
            let (typ, rest) = rest.split_once(' ').unwrap_or((rest, ""));
            let (model, call) = rest.split_once(' ').unwrap_or((rest, ""));
            format!("{}Its file pins no model so that it runs on the session's: omit model.\n", bold(&format!("an agent() call of type `{typ}` names the model `{model}`: {call}")))
        }
        "GUARDED" => format!("{}No Agent hook fires inside a workflow, so a defined check is held to its guards (bundle, owed, freeze, round caps,\ndecide-first) only when its units are known before the run - as check-wave's args are:\n  Workflow({{name: \"check-wave\", args: {{agentType: \"<job>\", units: [{{label: \"<unit>\", prompt: \"<its prompt>\"}}, ...]}}}})\nAn agentType computed at run time is refused the same way: name it literally.\n", bold(&format!("`{rest}` runs through the check-wave workflow, not a script of its own."))),
        "UNIT" => {
            let (label, why) = rest.split_once('\n').unwrap_or((rest, ""));
            format!("{}{why}\nThe whole wave is refused: fix or drop that unit, and run check-wave again.\n", bold(&format!("check-wave unit {label} - a guard of its type refused it:")))
        }
        _ => bold(rest),
    };
    // The model rule's refusals name no source: message-check (451 T216) ruled the trailer a word their reader can spare; and a
    // refused unit's wrapper, its inner refusal ending at its own way out (477 T130); and an unauthorized job, its list the way
    // out (message-check, 483 T38).
    if matches!(
        kind,
        "UNTYPED" | "MODEL" | "NAMED" | "PINNED" | "SESSION" | "UNIT" | "JOB"
    ) {
        return body.trim_end().to_owned();
    }
    format!("{body}{TRAILER}")
}

pub(crate) fn judge(event: &Event, session: &Session, ctx: &Ctx) -> Vec<Answer> {
    if event.tool() != "Workflow" || !ctx.settings.is_file() {
        return Vec::new();
    }
    let got = verdict(event, ctx);
    match got.as_str() {
        "" => brief_answers(event, session, ctx),
        "WAVE-PASSED" => vec![Answer::Notice(PASSED.to_owned())],
        "ESCAPED" | "MARKED" | "ESCAPED MARKED" => {
            if got.starts_with("ESCAPED") {
                log::fire(
                    "workflow",
                    "escaped",
                    "an untyped agent() stage, with a reason",
                    "escape",
                    &event.input,
                    session,
                );
            }
            if got.ends_with("MARKED") {
                log::fire(
                    "workflow",
                    "permitted",
                    "an ad-hoc agent() call on the session's model, by its SESSION_MODEL reason",
                    "session-model",
                    &event.input,
                    session,
                );
            }
            brief_answers(event, session, ctx)
        }
        _ => {
            let kind = got.split(' ').next().unwrap_or("");
            let first = got.split('\n').next().unwrap_or("");
            log::fire(
                "workflow",
                "blocked",
                first,
                &kind.to_lowercase(),
                &event.input,
                session,
            );
            vec![Answer::Refuse(refusal(&got))]
        }
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cwd = Some(field(&event.input, "cwd"))
        .filter(|c| !c.is_empty())
        .unwrap_or(".");
    let said = ask(
        Path::new("."),
        "git",
        &["-C", cwd, "rev-parse", "--show-toplevel"],
        "",
    );
    if !said.ok() {
        return Vec::new();
    }
    let root = PathBuf::from(said.out.trim());
    let settings = std::env::var("WORKFLOW_SETTINGS")
        .map_or_else(|_| root.join(".claude/settings.json"), PathBuf::from);
    judge(event, session, &Ctx { root, settings })
}

#[cfg(test)]
mod tests;
