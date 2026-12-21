// The verbs' command lines of `l7r-gate arbiter` - `ruled`, `ruled-batch`, `ask`, `fix` and `nit` - each a ruling or an ask read,
// recorded through the parent's rules and said (moved from `arbiter.rs` past the 1,000-line bar by 461 T84, unchanged but
// `ruled`'s part B, which a red gate's landing now owes in its own feature).

use super::*;

fn feature_label(root: &Rooted) -> String {
    core::feature_dir_in(root, "", root.reader()).map_or_else(
        || "none".to_owned(),
        |d| {
            d.file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        },
    )
}

pub(super) fn ruled_cli(root: &Rooted, trigger: &str, file: &str, who: &str) -> Reply {
    let (row, d) =
        match load_ruling(file).and_then(|r| ruling_at(root, trigger, &r, who, None, false)) {
            Ok(r) => r,
            Err(stop) => return stop.reply("arbiter-ruled"),
        };
    let t = text(&row, "trigger");
    // the tree it was recorded in, where it is not the one this ran in (494 T63: a plan round's is the one that holds its task)
    let tree = d
        .ancestors()
        .nth(2)
        .filter(|at| *at != root.path())
        .map_or_else(String::new, |at| format!(" of {}", at.display()));
    let mut out = format!("arbiter-ruled: {t} - {} (binding; recorded in {}'s arbiter.jsonl{tree}; a for_gm question goes to escalation-check: make gm-review)\n", text(&row, "ruling"), home::name_of(&d));
    let owed = crate::plan::approach_ruled_for(root, t, &d, &landing_tasks(&row));
    out.push_str(&plan_accept(&d, &row));
    let claims_review = text(&row, "review");
    if let Some(keys) = claims_review
        .strip_prefix("claims:")
        .filter(|_| text(&row, "ruling") == "accept")
    {
        out.push_str(&claims_accept(root, keys, t));
    }
    out.push_str(&owed_line(owed));
    out.push_str(&super::filed::row_filed(&d, t)); // 499 T82: filed at once from the coordinator's tree
    ok(out)
}

// A plan review's accept or process-fault applied as its verdict (feature 385 T16, feature 409), a line, or nothing: the blocks and the
// tasks its question names (feature 451 T92), each block's heading listed - a bare count hid 28 blocks recorded CLEAR for one task's
// question (`ask:451-T79-third-plan-round`, measured 2026-11-21) - applied in `d`, the feature the ruling was filed in, never one
// resolved again (feature 451 T179).
fn plan_accept(d: &Path, row: &Value) -> String {
    let t = text(row, "trigger");
    let plan_review = t.starts_with("round:spec-fidelity|plan:") || text(row, "review") == "plan";
    if !plan_review || !matches!(text(row, "ruling"), "accept" | "process-fault") {
        return String::new();
    }
    accepted_line(&crate::plan::arbiter_accept_listed(d, t))
}

// What [`plan_accept`] says the accept recorded: its scope, each heading, the task verdict.
fn accepted_line(got: &crate::plan::Accepted) -> String {
    let heads: Vec<String> = got
        .blocks
        .iter()
        .map(|k| k.chars().take(60).collect())
        .collect();
    let listed = if heads.is_empty() {
        String::new()
    } else {
        format!(": {}", heads.join("; "))
    };
    let n = got.blocks.len();
    if got.whole {
        return format!("arbiter-ruled: {n} plan block(s) recorded CLEAR, the question the whole plan's{listed} - the accept is the plan's verdict\n");
    }
    if got.tasks.is_empty() && !got.unwritten.is_empty() {
        let blank = got.unwritten.join(" and ");
        return format!("arbiter-ruled: no verdict recorded - {blank}'s section is still the `make task-add` template, which decides nothing; it owes its first plan review once written (451 T462)\n");
    }
    // only an archived section reaches here: the filing refuses a trigger naming a task of no feature or of another (451 T179,
    // `home::named`), so "or not this feature's" was a case no ruling meets (474 T01)
    if got.tasks.is_empty() {
        return "arbiter-ruled: 0 plan block(s) recorded CLEAR - the task the question names has its section archived to plan-done.md, none in plan.md, so nothing is the accept's to record\n".to_owned();
    }
    let tasks = got.tasks.join(" and ");
    format!("arbiter-ruled: {n} plan block(s) of {tasks}'s section recorded CLEAR{listed}; and {tasks}'s task verdict CLEAR, declared round-arbiter - the accept is {tasks}'s plan-review verdict, the one the tick, the push and `plan decided` read\n")
}

// What a ruling owes the active task's part B, a line, or nothing (`if owed: print(owed)`).
// The tasks a red gate's ruling names as its landing's (461 T84), or none.
fn landing_tasks(row: &Value) -> Vec<String> {
    row.get("tasks")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn owed_line(owed: Option<String>) -> String {
    owed.filter(|o| !o.is_empty())
        .map_or_else(String::new, |o| o + "\n")
}

// `make claims-accept`'s command, in process (`l7r-gate claims accept`, feature 449 T82): its stdout then its stderr.
fn claims_accept(root: &Path, keys: &str, trigger: &str) -> String {
    let args = [
        "--root",
        &root.to_string_lossy(),
        "accept",
        "--keys",
        keys,
        "--trigger",
        trigger,
    ]
    .map(str::to_owned);
    let done = crate::claims::cli(&args);
    format!("{}\n", (done.stdout + &done.stderr).trim())
}

pub(super) fn ruled_batch_cli(root: &Rooted, file: &str, who: &str) -> Reply {
    let rows = match load_ruling(file).and_then(|r| batch_at(root, &r, who, None)) {
        Ok(r) => r,
        Err(stop) => return stop.reply("arbiter-ruled"),
    };
    let mut out = String::new();
    for (row, d) in &rows {
        let t = text(row, "trigger");
        let _ = writeln!(out, "arbiter-ruled: {t} - {}", text(row, "ruling"));
        // a batch's plan-review accept is that review's verdict as a single ruling's is (feature 451 T92: it was recorded, never applied)
        out.push_str(&plan_accept(d, row));
        out.push_str(&owed_line(crate::plan::approach_ruled_for(
            root,
            t,
            d,
            &landing_tasks(row),
        )));
    }
    let _ = writeln!(out, "arbiter-ruled: the batch's {} triggers recorded (binding; each in arbiter.jsonl; a for_gm question goes to escalation-check: make gm-review)", rows.len());
    // 499 T82: each feature's rows filed at once from the coordinator's tree, one filing a feature
    let mut homes: Vec<&PathBuf> = rows.iter().map(|(_, d)| d).collect();
    homes.sort();
    homes.dedup();
    for d in homes {
        out.push_str(&super::filed::row_filed(d, "a batch"));
    }
    ok(out)
}

// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first
pub(super) fn ask_cli(root: &Rooted, args: &[String]) -> Reply {
    let (subject, why) = (args[0].trim(), args[1].trim());
    let review = args.get(2).map_or("", |r| r.trim());
    if !ASK_SUBJECT.is_match(subject).unwrap_or(false)
        || why.split_whitespace().count() < 2
        || why.chars().count() < 8
    {
        return fail("arbiter-ask: SUBJECT is one short id (letters, digits, . _ -) and WHY the question, two words or more\n".to_owned(), 2);
    }
    if !review.is_empty()
        && !REVIEWS.contains(&review)
        && (!review.starts_with("claims:") || review.len() <= "claims:".len())
    {
        return fail(format!("arbiter-ask: REVIEW= is spec, plan or claims:<key>;<key> (the review whose verdict the ruling stands as), or left out - not {}\n", py_repr(review)), 2);
    }
    let trigger = format!("ask:{subject}");
    // THE FEATURE IT WAS GIVEN (477 T379, `make arbiter-ask F=`): `make arbiter-ask F=483 SUBJECT=refs-json-cascade` dropped F=, so
    // its ruling's open fix went into the active 477's log and refused every 477 tick until 483 T12 settled it (r452)
    let given = match args.get(3).map(String::as_str) {
        None => None,
        Some("--feature") if args.len() == 5 => {
            let home = home::home_of(root, &trigger, review);
            match home::given(root, &home, args[4].trim()) {
                Ok(d) => Some(d),
                Err(why) => return fail(format!("arbiter-ask: refused - {why}\n"), 2),
            }
        }
        Some(other) => {
            return fail(
                format!(
                    "arbiter-ask: takes --feature <feature> after REVIEW, not {}\n",
                    py_repr(other)
                ),
                2,
            );
        }
    };
    // an ask is filed in the feature it names, or the one it was given, or the active one, or refused - never feature "" (451 T179)
    let named = match home::named_given(root, &trigger, review, given.as_deref()) {
        Ok(d) => d,
        Err(why) => return fail(format!("arbiter-ask: refused - {why}\n"), 2),
    };
    if let Some(g) = &given {
        let words = named
            .clone()
            .or_else(|| core::asked_feature(root, &trigger));
        if let Some(w) = words.filter(|w| home::name_of(w) != home::name_of(g)) {
            return fail(format!("arbiter-ask: refused - {trigger} names {} and --feature {}: name its feature once, in SUBJECT or F=\n", home::name_of(&w), home::name_of(g)), 2);
        }
    }
    let by_words = named.is_some() || given.is_some() || core::lane_ask(&trigger);
    let Some(d) = named.or_else(|| given.clone()).or_else(|| {
        let home = home::home_of(root, &trigger, review);
        core::feature_dir_in(root, &trigger, root.reader()).map(|d| home::at_home(root, &home, d))
    }) else {
        return fail(format!("arbiter-ask: refused - no feature to file {trigger} under: none is active (.tooling/feature.json) and its SUBJECT names none (`<NNN>-...`)\n"), 2);
    };
    // an ask filed under a closed active feature holds its folder back from filing (477 T282: the coordinator's pointer still named
    // closed 484 on 2026-12-09, and ask:staging-tip-does-not-compile's open fix went into 484's arbiter.jsonl)
    if !by_words && l7r_records::features::closed_by_status(&d).unwrap_or(false) {
        return fail(format!("arbiter-ask: refused - the active feature {} is closed (its spec's Status), so {trigger} would be filed in a closed feature's arbiter.jsonl: name the open feature it belongs to in SUBJECT, `ask:<NNN>-<slug>` (ask:<NNN>-{subject}), or by F=<NNN>, or point .tooling/feature.json at it\n", home::name_of(&d)), 2);
    }
    if home::ruled_in(&d).contains_key(&trigger) {
        return fail(format!("arbiter-ask: {trigger} is already ruled - one ruling per trigger, binding; ask a new SUBJECT for a new question\n"), 1);
    }
    let stands = if review.is_empty() {
        String::new()
    } else {
        format!("(REVIEW={review}: an accept stands as the {review} review's verdict)")
    };
    let detail = format!("{why} {stands}");
    // filed under the feature it was given: its directory read as the tree's own pointer, which a trigger naming its feature
    // (refused above where it differs) still stands before
    let pointed = given.as_ref().map(|g| g.to_string_lossy().into_owned());
    let base = root.reader();
    let reader = |name: &str| match &pointed {
        Some(g) if name == "L7R_FEATURE_DIRECTORY" => Some(g.clone()),
        _ => base(name),
    };
    if let Err(why) = core::try_trip_in(
        root,
        &trigger,
        "ask",
        "",
        detail.trim(),
        &Value::Null,
        review,
        &reader,
    ) {
        return fail(format!("arbiter-ask: {trigger} was not filed - {why}\n"), 1);
    }
    let name = home::name_of(&d);
    let mut out = format!("arbiter-ask: {trigger} recorded under {name} (its ruling goes to specs/{name}/arbiter.jsonl) - the round arbiter rules on it, not the GM (its ruling reaches him only as a kept for_gm question, feature 432); dispatch `round-arbiter` with the MANIFEST below\n");
    if !stands.is_empty() {
        let _ = writeln!(out, "arbiter-ask: {stands}");
    } else if ASK_HINT.is_match(subject).unwrap_or(false)
        || ASK_WORDS.is_match(why).unwrap_or(false)
    {
        out.push_str("arbiter-ask: hint - if this asks about a spec or plan review, ask it with REVIEW=spec or REVIEW=plan, so an accept stands as its verdict (feature 409)\n");
    }
    ok(out)
}

// `fix done|declined <ids> <note> [<test>] [--landing <task>|<feature>:<task> --files "<paths>" [--feature <f>]]`: the test and the landing's flags
// (451 T182) after the note, or None for an argument it does not take.
fn fix_args(rest: &[String]) -> Option<(&str, Option<Landing>)> {
    let mut test = "";
    let (mut task, mut feature, mut files) = (None, String::new(), Vec::new());
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--landing" => task = Some(it.next()?.clone()),
            "--feature" => it.next()?.clone_into(&mut feature),
            "--files" => files = it.next()?.split_whitespace().map(str::to_owned).collect(),
            t if test.is_empty() && !t.starts_with("--") => test = t,
            _ => return None,
        }
    }
    Some((
        test,
        task.map(|task| Landing {
            task,
            feature,
            files,
            hand_in: false,
        }),
    ))
}

pub(super) fn fix_cli(root: &Rooted, args: &[String]) -> Reply {
    let status = args[0].as_str();
    let ids: Vec<&str> = args[1].split_whitespace().collect();
    let note = &args[2];
    let Some((test, landing)) = fix_args(&args[3..]) else {
        return fail(format!("usage: fix {status} <trigger(s)> <note> [<test>] [--landing <task>|<feature>:<task> --files \"<the fix's files>\" [--feature <f>]]\n"), 2);
    };
    let label = format!("arbiter-fix-{status}");
    let unknown: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|i| fix_home(root, i).is_none())
        .collect();
    if !unknown.is_empty() || ids.is_empty() {
        let found: Vec<String> = core::spec_dirs(root, "")
            .iter()
            .flat_map(|f| open_fixes(f).into_iter().map(|(t, _)| t))
            .collect();
        let open_now = if found.is_empty() {
            "none".to_owned()
        } else {
            found.join(", ")
        };
        let wanted = if unknown.is_empty() {
            "(no ID)".to_owned()
        } else {
            unknown.join(", ")
        };
        return fail(format!("{label}: refused - no open tooling fix: {wanted}; searched the active feature ({}), the feature an hour trigger names, and every feature; open now: {open_now}\n", feature_label(root)), 1);
    }
    let mut last = Value::Null;
    // 477 T250: a LANDING= on a ticked task settles its fix at once, said per fix
    let mut settled = Vec::new();
    for id in &ids {
        match settle_fix(root, id, status, note, test, landing.as_ref()) {
            Ok(row) if row.get("settled").is_some() => {
                settled.push(format!("{id}: {}", text(&row, "settled")));
            }
            Ok(row) => last = row,
            Err(Stop::Declined(why) | Stop::Refused(why)) => {
                return fail(format!("{label}: refused - {why}\n"), 1)
            }
        }
    }
    if !settled.is_empty() {
        return ok(format!(
            "{label}: {} fix(es) settled - {}\n",
            settled.len(),
            settled.join("; ")
        ));
    }
    if landing.is_some() {
        return ok(format!(
            "{label}: {} fix(es) pending - {}: each a pending row naming {}, in this tree's arbiter.jsonl for its filing onto staging; done where that task's hand-in is (486 T11)\n",
            ids.len(),
            ids.join(", "),
            text(&last, "task")
        ));
    }
    let tail = if status == "declined" {
        " - each a question owed escalation-check (make gm-review)"
    } else {
        ""
    };
    ok(format!(
        "{label}: {} fix(es) settled - {}{tail}\n",
        ids.len(),
        ids.join(", ")
    ))
}

pub(super) fn nit_cli(root: &Rooted, args: &[String]) -> Reply {
    match nit_answers(root, &args[0], &args[1], &args[2]) {
        Err(Stop::Declined(why) | Stop::Refused(why)) => {
            fail(format!("arbiter-nit: refused - {why}\n"), 1)
        }
        Ok(done) => {
            let listed = if done.is_empty() {
                "none owed".to_owned()
            } else {
                done.join(", ")
            };
            ok(format!(
                "arbiter-nit: {} unit(s) answered at today's words - {listed}\n",
                done.len()
            ))
        }
    }
}
