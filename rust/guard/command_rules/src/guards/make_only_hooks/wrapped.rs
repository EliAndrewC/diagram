// The entry points the Makefile wraps: its recipes read, and a command that runs one bare rewritten to its make target.

use super::*;

// The text after the invocation split at its first unquoted separator: (segment, rest).
pub(super) fn split_segment(tail: &str) -> (&str, &str) {
    let bytes = tail.as_bytes();
    let (mut i, mut quote) = (0, 0_u8);
    while i < bytes.len() {
        let ch = bytes[i];
        if quote != 0 {
            if ch == b'\\' && quote == b'"' {
                i += 2;
                continue;
            }
            if ch == quote {
                quote = 0;
            }
        } else if ch == b'"' || ch == b'\'' {
            quote = ch;
        } else if ch == b'\\' {
            i += 2;
            continue;
        } else if matches!(ch, b';' | b'\n' | b')' | b'|')
            || (ch == b'&' && (bytes.get(i + 1) == Some(&b'&') || i == 0 || bytes[i - 1] != b'>'))
        {
            return tail.split_at(i);
        }
        i += 1;
    }
    (tail, "")
}

// Shell-ish word split: (raw word, its unquoted value).
pub(super) fn words(seg: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = seg.chars().collect();
    let (len, mut start, mut out) = (chars.len(), 0, Vec::new());
    while start < len {
        while start < len && matches!(chars[start], ' ' | '\t') {
            start += 1;
        }
        if start >= len {
            break;
        }
        let (mut end, mut quote, mut buf) = (start, None, String::new());
        while end < len && (quote.is_some() || !matches!(chars[end], ' ' | '\t')) {
            let c = chars[end];
            match quote {
                Some(q) if c == q => quote = None,
                None if c == '"' || c == '\'' => quote = Some(c),
                _ => buf.push(c),
            }
            end += 1;
        }
        out.push((chars[start..end].iter().collect(), buf));
        start = end;
    }
    out
}

// One token of a recipe's arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Token {
    Args,
    Or(String),
    If(String, String),
    Literal(String),
}

// Each target's recipe lines, comments left out.
pub(super) fn recipes(text: &str) -> Vec<(String, Vec<String>)> {
    let (mut out, mut current): (Vec<(String, Vec<String>)>, Option<usize>) = (Vec::new(), None);
    for line in text.split('\n') {
        if let Some(rest) = line.strip_prefix('\t') {
            let body = rest.trim();
            if let Some(at) = current
                .filter(|_| !body.is_empty() && !body.starts_with('#') && !body.starts_with(": \""))
            {
                out[at].1.push(body.to_owned());
            }
        } else if let Some(name) = target_name(line).filter(|_| !line.contains(": export")) {
            let at = out.iter().position(|(t, _)| *t == name);
            current = Some(at.unwrap_or(out.len()));
            if at.is_none() {
                out.push((name.to_owned(), Vec::new()));
            }
        } else if !line.starts_with('#') {
            current = None;
        }
    }
    out
}

// The target a Makefile line opens, as the pattern `^([a-z][\w-]*):(?!=)` finds it. It is a scan because the Makefile's every line is
// asked, over a thousand of them for each entry point judged.
pub(super) fn target_name(line: &str) -> Option<&str> {
    let (name, rest) = line.split_once(':')?;
    let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
    (name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(word)
        && !rest.starts_with('='))
    .then_some(name)
}

pub(super) fn group(pattern: &Regex, text: &str) -> Option<String> {
    Some(pattern.captures(text).ok()??.get(1)?.as_str().to_owned())
}

type Table = BTreeMap<String, Vec<(String, Vec<Token>)>>;

// Module to (target, recipe tokens) for every one-line `$(RUN).<module>` recipe, and for a `$(SWITCH)` one as `switches`. A recipe that
// builds no tool for its read opens with `$(UNBUILT)`, environment settings alone, so it is stepped over (S2371).
pub(super) fn wrapped_modules(text: &str) -> Table {
    let mut out: Table = BTreeMap::new();
    for (target, lines) in recipes(text) {
        let [only] = &lines[..] else {
            continue;
        };
        // a recipe that asks for no fresh build of its tool opens with that setting
        let line = only.trim_start_matches('@');
        let line = line
            .strip_prefix("$(UNBUILT)")
            .map_or(line, str::trim_start);
        let (module, rest) = if let Some(rest) = line.strip_prefix("$(SWITCH)") {
            ("switches".to_owned(), rest.to_owned())
        } else if let Ok(Some(m)) = RUN_LINE.captures(line) {
            (
                m.get(1).map_or("", |g| g.as_str()).to_owned(),
                m.get(2).map_or("", |g| g.as_str()).to_owned(),
            )
        } else {
            continue;
        };
        let tokens = RECIPE_ARG
            .captures_iter(&rest)
            .map_while(Result::ok)
            .map(|a| {
                let at = |n: usize| a.get(n).map_or("", |g| g.as_str()).to_owned();
                if a.get(1).is_some() {
                    Token::Or(at(1))
                } else if a.get(3).is_some() {
                    Token::If(at(3), at(4))
                } else if a.get(5).is_some() {
                    Token::Literal(at(5))
                } else {
                    Token::Args
                }
            })
            .collect();
        out.entry(module).or_default().push((target, tokens));
    }
    out
}

// The `VAR=value` assignments that reproduce `args` through `tokens`, or None.
pub(super) fn lay(args: &[String], tokens: &[Token]) -> Option<Vec<String>> {
    let (mut out, mut i) = (Vec::new(), 0);
    for token in tokens {
        let arg = args.get(i);
        match token {
            Token::Literal(l) => {
                if arg != Some(l) {
                    return None;
                }
                i += 1;
            }
            Token::Or(var) => {
                if let Some(a) = arg.filter(|a| !a.starts_with('-')) {
                    out.push(format!("{var}={a}"));
                    i += 1;
                }
            }
            Token::If(var, flag) => {
                if arg == Some(flag) {
                    out.push(format!("{var}=1"));
                    i += 1;
                }
            }
            Token::Args => {
                let rest = &args[i..];
                i = args.len();
                if !rest.is_empty() {
                    if rest.iter().any(|r| r.contains(['"', '\'', '$', '`'])) {
                        return None;
                    }
                    out.push(format!("ARGS=\"{}\"", rest.join(" ")));
                }
            }
        }
    }
    (i == args.len()).then_some(out)
}

// The Makefile of the tree the command runs in, walking up from `cwd`, else this tree's own.
pub(super) fn makefile_for(cwd: &str, tree: &Path) -> String {
    let start = if cwd.is_empty() {
        None
    } else {
        Path::new(cwd).canonicalize().ok()
    };
    let found = start
        .as_deref()
        .into_iter()
        .flat_map(Path::ancestors)
        .find(|d| d.join("Makefile").is_file());
    karo_text::makefile::text(found.unwrap_or(tree)).unwrap_or_default()
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten
// The make target an engine entry point becomes, or why not.
pub fn wrapped(cmd: &str, makefile: &str) -> Result<String, String> {
    let view = masked(cmd);
    let Ok(Some(found)) = ENTRY_RUN.captures(&view) else {
        return Err("no engine entry point".to_owned());
    };
    let (start, end) = found.get(0).map_or((0, 0), |w| (w.start(), w.end()));
    let module = found.get(1).map_or("", |g| g.as_str());
    let (head, tail) = (&cmd[..start], &cmd[end..]);
    let (seg, rest) = split_segment(tail);
    let body = seg.trim_end();
    let ending = &seg[body.len()..];
    let (mut args, mut redirs) = (Vec::new(), Vec::new());
    for (raw, w) in words(body) {
        if hit(&REDIR, &w) {
            redirs.push(raw);
        } else if raw != w {
            return Err(format!("the quoted argument {raw}"));
        } else {
            args.push(w);
        }
    }
    let table = wrapped_modules(makefile);
    let Some(entries) = table.get(module) else {
        let listed: Vec<String> = table
            .iter()
            .flat_map(|(m, list)| {
                list.iter()
                    .map(move |(t, _)| format!("`{m}` -> `make {t}`"))
            })
            .collect();
        return Err(format!(
            "no make target wraps `l7r.diagram.{module}` (wrapped: {})",
            listed.join(", ")
        ));
    };
    for (target, tokens) in entries {
        if let Some(laid) = lay(&args, tokens) {
            let mut out = format!("{head}make {target}");
            for value in &laid {
                out.push(' ');
                out.push_str(value);
            }
            if !redirs.is_empty() {
                out.push(' ');
                out.push_str(&redirs.join(" "));
            }
            return Ok(format!("{out}{ending}{rest}"));
        }
    }
    Err(format!(
        "`make {}` cannot carry these arguments",
        entries[0].0
    ))
}
