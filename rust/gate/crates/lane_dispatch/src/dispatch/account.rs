// THE ACCOUNT A BUILDER RUNS ON (feature 499 T26, the GM 2026-12-20: "when we launch builders we can specify whether they should
// inherit the currently logged in account or use an API key passed to them via environment variable"): the clone's knob
// `builder-account` (`l7r_lane::tiers::builder_account`: `inherit`, `julie`, `eli`) is read at each builder dispatch, the run
// list's (`super::run`) and a fix-up's or repair's (`super::builder::send_as`), before its brief takes a tree. At `inherit` the
// runner's environment passes through, the login with it. At a key account the builder's environment gets `ANTHROPIC_API_KEY`
// and `ANTHROPIC_CUSTOM_HEADERS: anthropic-workspace-id: <id>` from the secrets file [`FILE`] in the git directory, and the
// login's token (`CLAUDE_CODE_OAUTH_TOKEN`) is taken out of it: the keys are not workspace-scoped, and a request without the
// header was refused 400 (measured 2026-12-20, the task line).
//
// THE BUDGET GUARD (the GM, 2026-12-20: "stop assigning builders when we're within a certain distance from being out ... or better
// yet ... assign them to the other API key"): each key's month-to-date spend ([`spend`], its builders' transcripts at API prices,
// as the stopgap `~/.local/bin/l7r-key-spend` counted it, which matched the Console 2026-12-20) against its budget less the
// margin; a key past it is passed over for the next account of the knob's words, and with every key past it no builder starts
// (never one on the login). The account named but missing its key, workspace or budget refuses the start, naming the line to add.
// A key is never printed: [`Chosen`] has no `Debug` that shows it, and no refusal quotes the file's values but its dollars.
//
// Replaces the stopgap `~/.local/bin/l7r-claude-account` with `~/.config/l7r/`, which acted only where the runner was started with
// `L7R_LANE_CLAUDE` naming it. LABELS: the file's place in the git directory, outside every tree so never committed, and its
// variable names (the stopgap's own, so its file is moved as it stands) are DECISIONS; the margin's $30 default is the stopgap's,
// a GUESS.

use std::path::{Path, PathBuf};
use std::process::Command;

pub mod spend;

// The secrets file under the git common directory: `KEY=value` lines, `#` comments (the stopgap's `builder-keys.env`, moved).
pub const FILE: &str = "l7r-secrets/builder-keys.env";
// The variable a builder's API key is passed in.
pub const KEY_VAR: &str = "ANTHROPIC_API_KEY";
// The variable a builder's workspace header is passed in.
pub const HEADERS_VAR: &str = "ANTHROPIC_CUSTOM_HEADERS";
// The login's token, taken out of a key account's builder.
pub const OAUTH_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";
// The dollars kept back where the file names no `L7R_MARGIN`: the stopgap's, for builders still running when a start is decided.
// PROCESS: GUESS
pub const MARGIN: f64 = 30.0;

// The account a builder is started on: its name and, for a key account, the environment it is given. No `Debug`: it holds a key.
#[derive(Clone, PartialEq)]
pub struct Chosen {
    pub name: String,
    env: Vec<(String, String)>,
}

impl Chosen {
    // The logged-in account: the environment passed through.
    #[must_use]
    pub fn inherit() -> Self {
        Self {
            name: l7r_lane::tiers::INHERIT.to_owned(),
            env: Vec::new(),
        }
    }

    // Whether it runs on an API key.
    #[must_use]
    pub fn keyed(&self) -> bool {
        !self.env.is_empty()
    }

    // `cmd` given the account's environment: a key account's key and workspace header, the login's token taken out.
    pub fn apply(&self, cmd: &mut Command) {
        if self.keyed() {
            cmd.envs(self.env.iter().map(|(k, v)| (k, v)))
                .env_remove(OAUTH_VAR);
        }
    }

    // The names of the variables it sets, never their values (a test's and a reader's view).
    #[must_use]
    pub fn vars(&self) -> Vec<&str> {
        self.env.iter().map(|(k, _)| k.as_str()).collect()
    }
}

impl std::fmt::Debug for Chosen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Chosen({}, {:?})", self.name, self.vars())
    }
}

// The secrets file's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// The `KEY=value` lines of `text`, a value's surrounding quotes dropped; comments and blank lines skipped.
#[must_use]
pub fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| {
            let v = v.trim();
            let v = v
                .strip_prefix('\'')
                .and_then(|x| x.strip_suffix('\''))
                .or_else(|| v.strip_prefix('"').and_then(|x| x.strip_suffix('"')))
                .unwrap_or(v);
            (k.trim().to_owned(), v.to_owned())
        })
        .collect()
}

// One key account as the file gives it.
struct Key {
    secret: String,
    workspace: String,
    budget: f64,
    before: f64,
}

// The variable of `account`'s field `field` (`L7R_<FIELD>_<ACCOUNT>`).
fn var(field: &str, account: &str) -> String {
    format!("L7R_{field}_{}", account.to_uppercase())
}

// `account`'s key, workspace and budget from `vars`, or the variables it lacks.
fn key_of(vars: &[(String, String)], account: &str) -> Result<Key, Vec<String>> {
    let get = |f: &str| {
        let name = var(f, account);
        let v = vars
            .iter()
            .rev()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.clone());
        (name, v.filter(|v| !v.is_empty()))
    };
    let (kn, key) = get("KEY");
    let (wn, workspace) = get("WORKSPACE");
    let (bn, budget) = get("BUDGET");
    let budget = budget.and_then(|b| b.parse::<f64>().ok());
    let before = get("SPENT_BEFORE")
        .1
        .and_then(|b| b.parse::<f64>().ok())
        .unwrap_or(0.0);
    match (key, workspace, budget) {
        (Some(key), Some(workspace), Some(budget)) => Ok(Key {
            secret: key,
            workspace,
            budget,
            before,
        }),
        (k, w, b) => Err([(kn, k.is_none()), (wn, w.is_none()), (bn, b.is_none())]
            .into_iter()
            .filter_map(|(n, missing)| missing.then_some(n))
            .collect()),
    }
}

// The words a knob takes; none where it takes no words.
fn words_of(takes: &l7r_lane::tiers::Takes) -> &'static [&'static str] {
    match takes {
        l7r_lane::tiers::Takes::Words(w) => w,
        _ => &[],
    }
}

// The accounts tried for `named`, in order: it, then the knob's other key accounts in their order.
#[must_use]
pub fn order(named: &str) -> Vec<String> {
    let words = l7r_lane::tiers::knob(l7r_lane::tiers::BUILDER_ACCOUNT)
        .map(|k| words_of(&k.takes).to_vec())
        .unwrap_or_default();
    std::iter::once(named)
        .chain(
            words
                .into_iter()
                .filter(|w| *w != named && *w != l7r_lane::tiers::INHERIT),
        )
        .map(str::to_owned)
        .collect()
}

// THE CHOICE (the module's doc) in the clone of `common`, `spent` each key account's month-to-date dollars ([`spend::spent`]).
//
// # Errors
//
// The words of a refused start: no secrets file, the account named missing a variable (each named), or every key past its budget
// less the margin (each one's dollars), each with its fix.
pub fn choose(common: &Path, spent: &dyn Fn(&str) -> f64) -> Result<Chosen, String> {
    let named = l7r_lane::tiers::builder_account(common);
    if named == l7r_lane::tiers::INHERIT {
        return Ok(Chosen::inherit());
    }
    let file = path(common);
    let inherit = "or make tiers SET=builder-account=inherit REASON=\"<why>\" to run builders on the logged-in account";
    let text = std::fs::read_to_string(&file).map_err(|e| {
        format!("builder-account is {named} but its secrets file {} does not read ({e}) - no builder started; write it (mode 600) with L7R_KEY_{}=, L7R_WORKSPACE_{}= and L7R_BUDGET_{}=, {inherit}", file.display(), named.to_uppercase(), named.to_uppercase(), named.to_uppercase())
    })?;
    let vars = parse(&text);
    let margin = vars
        .iter()
        .rev()
        .find(|(k, _)| k == "L7R_MARGIN")
        .and_then(|(_, v)| v.parse::<f64>().ok())
        .unwrap_or(MARGIN);
    let mut passed = Vec::new();
    for account in order(&named) {
        let key = match key_of(&vars, &account) {
            Ok(key) => key,
            Err(missing) if account == named => {
                return Err(format!("builder-account is {named} but {} has no {} - no builder started; add {} to it, {inherit}", file.display(), missing.join(", "), missing.iter().map(|m| format!("{m}=")).collect::<Vec<_>>().join(" ")));
            }
            Err(missing) => {
                passed.push(format!("{account}'s key has no {}", missing.join(", ")));
                continue;
            }
        };
        let usd = spent(&account) + key.before;
        if usd < key.budget - margin {
            return Ok(keyed(account, key));
        }
        passed.push(format!(
            "{account}'s key has spent ${usd:.2} of ${:.2} this month (margin ${margin:.2})",
            key.budget
        ));
    }
    Err(format!("builder-account is {named} but no API key has budget left - {} - no builder started; raise L7R_BUDGET_<ACCOUNT> in {}, {inherit}", passed.join("; "), file.display()))
}

// The chosen key account `account` given `key`.
fn keyed(account: String, key: Key) -> Chosen {
    Chosen {
        name: account,
        env: vec![
            (KEY_VAR.to_owned(), key.secret),
            (
                HEADERS_VAR.to_owned(),
                format!("anthropic-workspace-id: {}", key.workspace),
            ),
        ],
    }
}

// [`choose`] at a dispatch in the clone of `common`, `env` the runner's environment (its `HOME` or `CLAUDE_CONFIG_DIR` naming the
// transcripts [`spend::spent`] reads), this month's spend.
//
// # Errors
//
// [`choose`]'s.
pub fn at_dispatch(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<Chosen, String> {
    let projects = spend::projects(env);
    let month = l7r_gate_core::record::repo::utc_now()[..7].to_owned();
    choose(common, &|a| {
        spend::spent(common, projects.as_deref(), a, &month)
    })
}

#[cfg(test)]
mod tests;
