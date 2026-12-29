// The command line's answer modes (`--answer`, `--fixed-by`, `--ruled-since`), and the notes a check's reply makes outside the change it
// judged.

use super::*;

// A line that says its section is empty: `None.` or `none (every block and note is listed under THE CHANGE).`, but never `None of the
// pages ...`, which is a note's own words.
static NONE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?i)none\s*(?:$|[.:(,;-])"));

// One line under a reply's `OUTSIDE THE CHANGE` or `NOTED, NOT FILED` heading: its file, block and finding where it takes the row form, its
// bare words, and whether it may be filed. An OUTSIDE line may; a NOTED one never, by the check's own choice.
struct Note {
    row: Option<(String, String, String)>,
    bare: String,
    may_file: bool,
}

impl Note {
    // Its finding and effect where it is filed in `found.jsonl`: an OUTSIDE row that names the wrong outcome its reader meets. Any other is
    // None, and is listed and kept in `noted.jsonl`.
    fn filed(&self) -> Option<(String, String)> {
        self.row
            .as_ref()
            .filter(|_| self.may_file)
            .and_then(|(_, _, f)| crate::record::effect::named(f))
    }
}

// Whether the reply holds a note that [`file_outside_with`] would keep in a feature's `noted.jsonl`. `make claims-checked` refuses a record
// that names no feature only where there is such a note to keep.
#[must_use]
pub fn keeps_notes(reply: &str) -> bool {
    outside(reply).iter().any(|n| n.filed().is_none())
}

// Every line under the reply's `OUTSIDE THE CHANGE` and `NOTED, NOT FILED` headings, in the row form or in prose. A section ends at any
// other `#` heading, at a `---` rule, or at a prose line after a blank one, which is a closing paragraph and no note; a bullet after a
// blank line still belongs to it.
fn outside(reply: &str) -> Vec<Note> {
    let (mut under, mut broke, mut seen) = (None, false, false);
    let mut notes = Vec::new();
    for line in crate::record::py_lines(reply) {
        let open = |r: &Regex| r.is_match(line).unwrap_or(false);
        if open(&OUTSIDE) || open(&NOTED) {
            (under, broke, seen) = (Some(open(&OUTSIDE)), false, false);
            continue;
        }
        let Some(may_file) = under else { continue };
        let t = line.trim();
        let bullet = t.starts_with("- ") || t.starts_with("* ");
        if t.starts_with('#') || t.starts_with("---") || (broke && !bullet && !t.is_empty()) {
            under = None;
            continue;
        }
        if t.is_empty() {
            broke = seen;
            continue;
        }
        seen = true;
        let row = ROW.captures(line).ok().flatten().map(|r| {
            (
                karo_text::py_text::strip(&r[1]).to_owned(),
                r[2].to_owned(),
                r[3].to_owned(),
            )
        });
        let bare = if bullet { &t[2..] } else { t }.trim().to_owned();
        // A section that says it is empty holds no note. Its line still counts as the section's text, so that a paragraph after it, such
        // as a `Files:` list, ends the section and is not read as notes.
        if NONE.is_match(&bare).unwrap_or(false) {
            continue;
        }
        notes.push(Note {
            row,
            bare,
            may_file,
        });
    }
    notes
}

// What came of the lines a reply lists outside its change: the rows filed, each naming the wrong outcome that a reader of the map, the
// sheet or the page, or the user of a tool, would meet; the lines naming none and the `NOTED, NOT FILED` lines, which are only listed;
// and the file those are kept in, where there were any.
#[derive(Debug, Default)]
pub struct Outside {
    pub filed: Vec<Map<String, Value>>,
    pub dropped: Vec<String>,
    pub kept: Option<String>,
}

impl Outside {
    // What `make <cmd>` says of them: each row filed, each line dropped, and the form a filed line takes.
    #[must_use]
    pub fn said(&self, cmd: &str) -> String {
        let mut out = String::new();
        for row in &self.filed {
            let text = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or("");
            let _ = writeln!(
                out,
                "{cmd}: filed, not fixed - {} | {} | {} | effect: {}",
                text("file"),
                text("block"),
                text("finding"),
                text("effect")
            );
        }
        for line in &self.dropped {
            let _ = writeln!(out, "{cmd}: listed, not filed - {line}");
        }
        if !self.dropped.is_empty() {
            let _ = writeln!(
                out,
                "{cmd}: a note outside the change is filed only where it ends `| {}` (451 T219); the rest are listed, not filed, and kept in {} (451 T229)",
                crate::record::effect::FORM,
                self.kept.as_deref().unwrap_or("no file")
            );
        }
        out
    }
}

// Keeps each listed note in a feature's `noted.jsonl`, beside `found.jsonl` and never in it: a found row is open work, and these are not.
// A note already kept for the same check, unit and words is not written again, since a reply is recorded again after a refused line or a
// hold. The feature is the one whose directory `home` gives, as a claims round names the feature its notes are on, else the active one.
// Returns the file's path from the root, or None where nothing was listed.
fn keep_noted(root: &Rooted, rows: &[Value], home: Option<&Path>) -> Result<Option<String>, Fail> {
    if rows.is_empty() {
        return Ok(None);
    }
    let dir = home.map_or_else(
        || {
            checks::arbiter::feature_dir_in(root, "", root.reader())
                .unwrap_or_else(|| root.join("specs/_unfiled"))
        },
        Path::to_path_buf,
    );
    let target = dir.join("noted.jsonl");
    let had = std::fs::read_to_string(&target).unwrap_or_default();
    let same = |a: &Value, b: &Value| {
        ["check", "file", "block", "units", "note"]
            .iter()
            .all(|k| a.get(k) == b.get(k))
    };
    let old: Vec<Value> = had
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let mut body = String::new();
    for row in rows.iter().filter(|r| !old.iter().any(|o| same(o, r))) {
        body.push_str(&pyjson::dumps(row, None, false));
        body.push('\n');
    }
    std::fs::create_dir_all(&dir).map_err(fail)?;
    std::io::Write::write_all(
        &mut std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&target)
            .map_err(fail)?,
        body.as_bytes(),
    )
    .map_err(fail)?;
    let shown = target.strip_prefix(root.path()).unwrap_or(&target);
    Ok(Some(shown.display().to_string()))
}

// Keeps `rows` in the active feature's `noted.jsonl`, as a reply's NOTED lines are kept: the re-run EDITs that `make apply-edits` holds.
// Returns the file's path from the root, or None where `rows` is empty.
//
// # Errors
//
// Where what it reads or writes fails: the error says which and why.
pub fn keep_noted_rows(root: &Rooted, rows: &[Value]) -> Result<Option<String>, Fail> {
    keep_noted(root, rows, None)
}

// PROCESS: DEFECT_IS_WRONG_OUTCOME.outside_note_filed
// Appends the findings a reply lists outside its change to the active feature's `found.jsonl` as open rows, and keeps its other notes.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn file_outside(root: &Path, check: &str, reply: &str, units: &str) -> Result<Outside, Fail> {
    file_outside_with(&Rooted::process(root), check, reply, units)
}

// [`file_outside_with`] naming no units: a note in no row form is listed under the check's name alone.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn file_outside_in(root: &Rooted, check: &str, reply: &str) -> Result<Outside, Fail> {
    file_outside_with(root, check, reply, "")
}

// [`file_outside`] with the environment its root carries given, from which the active feature is read. `units` are the reply's units: a
// listed note that names no file and block is printed and kept with them.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn file_outside_with(
    root: &Rooted,
    check: &str,
    reply: &str,
    units: &str,
) -> Result<Outside, Fail> {
    file_outside_home(root, check, reply, units, None)
}

// [`file_outside_with`], its listed notes kept in `home` where that names their feature's directory, else in the active one's.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub fn file_outside_home(
    root: &Rooted,
    check: &str,
    reply: &str,
    units: &str,
    home: Option<&Path>,
) -> Result<Outside, Fail> {
    let mut out = Outside::default();
    let mut body = String::new();
    let mut noted = Vec::new();
    let utc = utc_now();
    // The check's words are written in the house style of a JSON record, a straight-quoted word corrected too: the push's check of prose
    // files does not read `found.jsonl`. The file and block name things and are written as given.
    let style = karo_hooks::guards::house_style_hooks::americanize_record;
    let units = if units.is_empty() {
        format!("{check}'s reply, no unit named")
    } else {
        units.to_owned()
    };
    for note in outside(reply) {
        // A note is filed only where it names the wrong outcome its reader or user meets; `effect: none` names none.
        let named = note.filed();
        let (Some((file, block, _)), Some((finding, effect))) = (&note.row, named) else {
            let (line, row) = match &note.row {
                Some((file, block, finding)) => (
                    format!("{file} | {block} | {finding}"),
                    json!({"check": check, "file": file, "block": block, "note": style(finding), "utc": utc}),
                ),
                None => (
                    format!("{units} | {}", note.bare),
                    json!({"check": check, "units": units, "note": style(&note.bare), "utc": utc}),
                ),
            };
            out.dropped.push(line);
            noted.push(row);
            continue;
        };
        let row = json!({"check": check, "file": file, "block": block, "finding": style(&finding), "effect": style(&effect), "status": "open", "utc": utc});
        body.push_str(&pyjson::dumps(&row, None, false));
        body.push('\n');
        out.filed.push(row.as_object().cloned().unwrap_or_default());
    }
    out.kept = keep_noted(root, &noted, home)?;
    if out.filed.is_empty() {
        return Ok(out);
    }
    let target = checks::arbiter::feature_dir_in(root, "", root.reader())
        .unwrap_or_else(|| root.join("specs/_unfiled"))
        .join("found.jsonl");
    std::fs::create_dir_all(target.parent().unwrap_or(root)).map_err(fail)?;
    std::io::Write::write_all(
        &mut std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&target)
            .map_err(fail)?,
        body.as_bytes(),
    )
    .map_err(fail)?;
    Ok(out)
}

fn fail_line(code: i32, stderr: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("{stderr}\n"),
        code,
    }
}

// Why a declaration is refused for the check it names, or "". Its words before the first colon name the check: they open with one of
// `OTHER_CHECKS`, and none of them is quote-check. What the finding after the colon mentions is not read.
// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared
fn misnamed(fixed_by: &str) -> String {
    let named = fixed_by.split(':').next().unwrap_or("").to_lowercase();
    let mut words = named
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty());
    if words.clone().any(|w| w == "quote-check") {
        return "a fix of quote-check's own finding owes its confirming pass".to_owned();
    }
    if words.next().is_some_and(|w| OTHER_CHECKS.contains(&w)) {
        return String::new();
    }
    format!(
        "FIXED_BY= opens with the check whose finding was fixed, one of {}",
        OTHER_CHECKS.join(", ")
    )
}

// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared
fn run_fixed(root: &Path, parsed: &Parsed) -> Result<Reply, Fail> {
    let (q, notes) = (parsed.text("--q", ""), parsed.text("--notes", ""));
    if parsed.text("--answer", "") != "quote-check" || q.is_empty() || notes.is_empty() {
        return Ok(fail_line(2, "record-checked: FIXED_BY= declares a fix of another check's finding on quote-check notes: CHECK=quote-check Q=<NNNN> NOTES=<k,k> FIXED_BY=\"<check>: <its finding>\""));
    }
    let fixed_by = parsed.text("--fixed-by", "");
    let why = misnamed(fixed_by);
    if !why.is_empty() {
        return Ok(fail_line(
            2,
            &format!(
                "record-checked: REFUSED - {why}; nothing recorded. Run the check: make check-bundle Q={} FOR=quote-check NOTES={notes}",
                zfill4(q)
            ),
        ));
    }
    let (done, refused) = fixed_answer(root, q, notes, fixed_by)?;
    if !refused.is_empty() {
        return Ok(fail_line(
            2,
            &format!(
                "record-checked: REFUSED - the link, the quotation or its claim changed, so quote-check is owed (feature 399): {} - check it: make check-bundle Q={} FOR=quote-check NOTES={notes}",
                refused.join(" "),
                zfill4(q)
            ),
        ));
    }
    if done.is_empty() {
        return Ok(fail_line(
            3,
            &format!("_record_owed: no owed quote-check unit on {notes} - nothing recorded"),
        ));
    }
    Ok(Reply {
        stdout: format!(
            "record-checked: {} unit(s) answered as another check's fix - {}\n",
            done.len(),
            done.join(" ")
        ),
        stderr: String::new(),
        code: 0,
    })
}

fn run_answer(root: &Rooted, parsed: &Parsed) -> Result<Reply, Fail> {
    let (check, result, bundle) = (
        parsed.text("--answer", ""),
        parsed.text("--result", ""),
        parsed.text("--bundle", ""),
    );
    if result.is_empty() {
        return Ok(fail_line(
            2,
            "_record_owed: --answer needs --result \"<the check's counts>\"",
        ));
    }
    let (notes, reason) = (parsed.text("--notes", ""), parsed.text("--reason", ""));
    let refusal = if bundle.is_empty() {
        bundle_less_refusal(check, notes, reason)
    } else if bundle_manifest(bundle).is_file() {
        String::new()
    } else {
        format!("no bundle manifest at {} - BUNDLE= is the directory `make check-bundle` printed, or its MANIFEST.md (477 T123)", bundle_manifest(bundle).display())
    };
    if !refusal.is_empty() {
        return Ok(fail_line(
            2,
            &format!("record-checked: REFUSED - {refusal}"),
        ));
    }
    let reply_arg = parsed.text("--reply", "");
    let reply = if reply_arg.is_empty() {
        String::new()
    } else {
        reply_of(root, reply_arg)?
    };
    let named = Named {
        q: parsed.text("--q", ""),
        notes,
        key: parsed.text("--key", ""),
        kind: parsed.text("--kind", ""),
    };
    let done = answer(root, check, result, bundle, &named, &reply)?;
    let mut out = rerun_said(&store_in(root), &done);
    if !reply.is_empty() {
        out.push_str(
            &file_outside_with(root, check, &reply, &done.join(", "))?.said("record-checked"),
        );
    }
    if !done.is_empty() && bundle.is_empty() && !reason.is_empty() {
        bypass_log(
            root,
            "record-checked",
            &format!("{check} on {}: {reason}", done.join(" ")),
        )?;
    }
    if done.is_empty() {
        return Ok(Reply { stdout: out, stderr: format!("_record_owed: no owed {check} unit matched - nothing recorded (`make record-owed` lists what is owed)\n"), code: 3 });
    }
    let _ = writeln!(
        out,
        "record-checked: {} unit(s) answered - {}",
        done.len(),
        done.join(" ")
    );
    Ok(Reply {
        stdout: out,
        stderr: String::new(),
        code: 0,
    })
}

// The command line's modes after `--root`, with the root's environment carried.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn run_in(root: &Rooted, parsed: &Parsed) -> Result<Reply, Fail> {
    // A page-session queue ends by answering the units that its own arbiter's ACCEPTs closed.
    let since = parsed.text("--ruled-since", "");
    if !since.is_empty() {
        return super::super::ruled::run(root, since);
    }
    if !parsed.text("--answer", "").is_empty() && !parsed.text("--fixed-by", "").is_empty() {
        return run_fixed(root, parsed);
    }
    if !parsed.text("--answer", "").is_empty() {
        return run_answer(root, parsed);
    }
    listing(root, parsed)
}
