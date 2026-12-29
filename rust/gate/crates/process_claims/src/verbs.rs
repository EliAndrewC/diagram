// The command line both kinds of claim are asked by, `karo-gate claims [--root DIR] <command> [...]`, and what a command prints. A
// command's flags and its body are its own crate's ([`Verbs`]).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::record::args::{given_root, parse, Parsed, Spec};
use crate::record::repo::Fail;
use crate::Reply;

// What a command printed: its stdout and its stderr, in order.
#[derive(Default)]
pub struct Out {
    pub out: String,
    pub err: String,
}

impl Out {
    pub fn say(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }

    pub fn warn(&mut self, line: &str) {
        let _ = writeln!(self.err, "{line}");
    }
}

// A bundle's directory where no `OUT=` names one: `name` under the bundles' root (`/tmp/karo-check`; a test's own, never the real
// one), the tree's path in it with `-` for `/`. Each tree has its own because a verb removes its directory whole before it
// writes: with one for every tree, one session's `make claims-triage` could delete the reply another was about to record.
pub fn default_out(root: &Path, name: &str) -> PathBuf {
    let tree = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_owned());
    let tree = tree.to_string_lossy();
    let tree = tree.trim_matches('/').replace('/', "-");
    karo_gate_core::record::bundle::default_root().join(format!("{name}-{tree}"))
}

// `text` as a plain path: repeated and trailing slashes and `.` parts dropped, `.` where nothing is left; exactly two leading
// slashes are kept.
pub fn path_text(text: &str) -> String {
    if text.is_empty() {
        return ".".to_owned();
    }
    let abs = text.starts_with('/');
    let lead = if text.starts_with("//") && !text.starts_with("///") {
        "//"
    } else if abs {
        "/"
    } else {
        ""
    };
    let parts: Vec<&str> = text
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    let joined = parts.join("/");
    if joined.is_empty() {
        return if lead.is_empty() {
            ".".to_owned()
        } else {
            lead.to_owned()
        };
    }
    format!("{lead}{joined}")
}

pub fn usage(what: &str, why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("{what}: {why}\n"),
        code: 2,
    }
}

// The top level's `--root` and `--delta-base`, and the subcommand with its own arguments.
fn split_top(args: &[String]) -> Result<Top<'_>, String> {
    let mut root = ".".to_owned();
    let mut base = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(value) = a.strip_prefix(DELTA_BASE) {
            base = Some(value.to_owned());
            i += 1;
        } else if let Some(value) = a.strip_prefix("--root=") {
            value.clone_into(&mut root);
            i += 1;
        } else if a.len() > 2 && "--root".starts_with(a.as_str()) {
            match args.get(i + 1) {
                Some(value) if !value.starts_with('-') => root.clone_from(value),
                _ => return Err("argument --root: expected one argument".to_owned()),
            }
            i += 2;
        } else if a.starts_with('-') {
            return Err(format!("unrecognized arguments: {a}"));
        } else {
            return Ok((root, base, a, &args[i + 1..]));
        }
    }
    Err("the following arguments are required: cmd".to_owned())
}

// `--delta-base=<commit>`: the base a hand-in reads its delta from, given to a call in `make land`'s own process. Such a call
// does not see `KARO_DELTA_BASE`, which the hand-in hands its child processes alone; without the flag it would read the merge base
// with `develop` and judge every staged batch. Given, it stands in for the variable for the one call
// ([`karo_gate_core::delta_base::with`]); given empty, as a landing gives it, the call reads no base even where the variable is
// exported. Only the `=` form is read, so that an empty value is a value.
const DELTA_BASE: &str = "--delta-base=";

// The top level's root, its base given (None: none given), the subcommand and its arguments.
type Top<'a> = (String, Option<String>, &'a str, &'a [String]);

// The repository `--root` names: its top level, or `--root` as given outside one.
fn toplevel(root: &str) -> PathBuf {
    let top = crate::record::repo::git(Path::new(root), &["rev-parse", "--show-toplevel"]);
    let top = if top.is_empty() { root.to_owned() } else { top };
    PathBuf::from(karo_text::py_text::strip(&top))
}

// One kind of claim's commands.
pub struct Verbs<'a> {
    // What a command does as it starts, before its flags are read.
    pub start: &'a dyn Fn(&str),
    // The flags a command takes and those it requires; none for a word that is no command.
    pub specs: &'a dyn Fn(&str) -> Option<(Vec<Spec>, &'static [&'static str])>,
    // Why the flags read are refused.
    pub refused: &'a dyn Fn(&Parsed) -> Option<String>,
    // A command's body, at the repository's root.
    pub body: &'a dyn Fn(&str, &Parsed, &Path, &mut Out) -> Result<i32, Fail>,
}

// `karo-gate claims [--root DIR] <command> [...]`, answered by `verbs`.
#[must_use]
pub fn answer(args: &[String], verbs: &Verbs) -> Reply {
    let (root, base, cmd, rest) = match split_top(args) {
        Ok(t) => t,
        Err(why) => return usage("karo-gate claims", &why),
    };
    (verbs.start)(cmd);
    let Some((specs, required)) = (verbs.specs)(cmd) else {
        return usage(
            "karo-gate claims",
            &format!("argument cmd: invalid choice: '{cmd}'"),
        );
    };
    let parsed = match parse(rest, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&format!("karo-gate claims {cmd}"), &why),
    };
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|r| !parsed.has(r))
        .collect();
    if !missing.is_empty() {
        return usage(
            &format!("karo-gate claims {cmd}"),
            &format!(
                "the following arguments are required: {}",
                missing.join(", ")
            ),
        );
    }
    if let Some(why) = (verbs.refused)(&parsed) {
        return usage(&format!("karo-gate claims {cmd}"), &why);
    }
    if let Err(said) = given_root(&root) {
        return said;
    }
    let root = toplevel(&root);
    let mut out = Out::default();
    let ran = |out: &mut Out| (verbs.body)(cmd, &parsed, &root, out);
    let ran = match base {
        Some(base) => karo_gate_core::delta_base::with(&base, || ran(&mut out)),
        None => ran(&mut out),
    };
    let code = match ran {
        Ok(code) => code,
        Err(why) => {
            let _ = write!(
                out.err,
                "Traceback (most recent call last):\n  karo-gate claims {cmd}\n{why}\n"
            );
            1
        }
    };
    Reply {
        stdout: out.out,
        stderr: out.err,
        code,
    }
}

#[cfg(test)]
mod tests;
