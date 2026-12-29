// The command lines of `karo-gate arbiter`'s verbs `ruled`, `ruled-batch`, `ask`, `fix` and `nit`: each reads its arguments, acts by the
// parent module's rules and says what it did.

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
    // the tree it was recorded in, where that is not the one this ran in: a plan round's is the one that holds its task
    let at = karo_records::features::lookup::place_of(&d).0;
    let tree = if at == root.path() {
        String::new()
    } else {
        format!(" of {}", at.display())
    };
    let mut out = format!("arbiter-ruled: {t} - {} (binding; recorded in {}{tree}; a for_gm question goes to escalation-check: make gm-review)\n", text(&row, "ruling"), stands_in(&d, t));
    // PROCESS: TASK_APPROACH_ANSWERED.trigger_owes
    let owed = crate::plan::approach_ruled_for(root, t, &d, &landing_tasks(&row));
    out.push_str(&plan_accept(&d, &row));
    let claims_review = text(&row, "review");
    let mut unanswered = 0;
    if claims_review.starts_with("claims:") && text(&row, "ruling") == "accept" {
        let (said, red) = review_accept(root, claims_review, t);
        out.push_str(&said);
        unanswered = red;
    }
    out.push_str(&owed_line(owed));
    let (filed, code) = super::filed::row_filed(&d, t); // filed at once from the coordinator's tree
    out.push_str(&filed);
    Reply {
        code: code | unanswered,
        ..ok(out)
    }
}

// A plan review's accept or process-fault applied as its verdict: a line, or nothing. It clears the blocks and the tasks its
// question names in `d`, the feature the ruling was filed in, or the whole plan's blocks where it names none. Each block's heading
// is listed, since a count alone would hide blocks cleared beyond the question.
fn plan_accept(d: &Path, row: &Value) -> String {
    let t = text(row, "trigger");
    let plan_review = t.starts_with("round:spec-fidelity|plan:") || text(row, "review") == "plan";
    if !plan_review || !matches!(text(row, "ruling"), "accept" | "process-fault") {
        return String::new();
    }
    accepted_line(&crate::plan::arbiter_accept_listed(d, t))
}

// The file of feature directory `d` that the ruling on `trigger` stands in, from the root.
fn stands_in(d: &Path, trigger: &str) -> String {
    let at = karo_records::features::rulings::found(d, trigger);
    at.map_or_else(|| home::name_of(d), |(file, _)| file)
}

// What [`plan_accept`] says the accept recorded: its scope, each heading, the task verdict.
fn accepted_line(got: &crate::plan::Accepted) -> String {
    let ruled = got.rules_said();
    if got.tasks.is_empty() && !got.whole && !ruled.is_empty() {
        return ruled;
    }
    plan_line(got) + &ruled
}

// [`accepted_line`]'s words on the plan's own verdict.
fn plan_line(got: &crate::plan::Accepted) -> String {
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
    // only an archived section reaches here: a trigger that names a task of no feature, or of another, is refused at its filing
    // (`home::named`)
    if got.tasks.is_empty() {
        return "arbiter-ruled: 0 plan block(s) recorded CLEAR - the task the question names has its section archived to plan-done.md, none in plan.md, so nothing is the accept's to record\n".to_owned();
    }
    let tasks = got.tasks.join(" and ");
    format!("arbiter-ruled: {n} plan block(s) of {tasks}'s section recorded CLEAR{listed}; and {tasks}'s task verdict CLEAR, declared round-arbiter - the accept is {tasks}'s plan-review verdict, the one the tick, the push and `plan decided` read\n")
}

// The tasks a red gate's ruling names as its landing's, or none.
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

// An accept that stands as the verdict of a review of the project's own, recorded by its program: what it said, and 1 where it recorded
// nothing, as the ruling itself stands by then.
fn review_accept(root: &Path, review: &str, trigger: &str) -> (String, i32) {
    let on = json!({"review": review, "trigger": trigger});
    match project::asked(root, "accept-review", &on) {
        Ok(Some(said)) => (format!("{}\n", said.trim()), 0),
        Ok(None) => (format!("arbiter-ruled: nothing recorded on {review}: the project lists no `accept-review` in .settings/project/bundles.toml\n"), 1),
        Err(why) => (format!("arbiter-ruled: nothing recorded on {review}: {why}\n"), 1),
    }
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
        // a batch's plan-review accept is that review's verdict, as a single ruling's is
        out.push_str(&plan_accept(d, row));
        // PROCESS: TASK_APPROACH_ANSWERED.trigger_owes
        out.push_str(&owed_line(crate::plan::approach_ruled_for(
            root,
            t,
            d,
            &landing_tasks(row),
        )));
    }
    let _ = writeln!(out, "arbiter-ruled: the batch's {} triggers recorded (binding; each with its task or subject; a for_gm question goes to escalation-check: make gm-review)", rows.len());
    // each feature's rows are filed at once from the coordinator's tree, one filing a feature
    let mut homes: Vec<&PathBuf> = rows.iter().map(|(_, d)| d).collect();
    homes.sort();
    homes.dedup();
    let mut code = 0;
    for d in homes {
        let (filed, red) = super::filed::row_filed(d, "a batch");
        out.push_str(&filed);
        code |= red;
    }
    Reply { code, ..ok(out) }
}

// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first
pub(super) fn ask_cli(root: &Rooted, args: &[String]) -> Reply {
    let (subject, why) = (args[0].trim(), args[1].trim());
    let review = args.get(2).map_or("", |r| r.trim());
    if !ASK_SUBJECT.is_match(subject).unwrap_or(false) || !karo_base::escape::enough(why) {
        return fail("arbiter-ask: SUBJECT is one short id (letters, digits, . _ -) and WHY the question, two words and eight characters or more\n".to_owned(), 2);
    }
    if !review.is_empty()
        && !REVIEWS.contains(&review)
        && (!review.starts_with("claims:") || review.len() <= "claims:".len())
    {
        return fail(format!("arbiter-ask: REVIEW= is spec, plan or claims:<key>;<key> (the review whose verdict the ruling stands as), or left out - not {}\n", py_repr(review)), 2);
    }
    let trigger = format!("ask:{subject}");
    // The feature the ask was given (`make arbiter-ask F=`). Filed anywhere else, its ruling's open fix would refuse every tick of a
    // feature it has nothing to do with.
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
    // an ask is filed in the feature it names, or the one it was given, or the active one, or it is refused: never under no feature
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
    // an ask filed under a closed active feature leaves its open fix there, which holds that feature's folder back from filing
    // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature
    if !by_words && karo_records::features::closed_by_status(&d).unwrap_or(false) {
        return fail(format!("arbiter-ask: refused - the active feature {} is closed (its spec's Status), so {trigger} would be filed in a closed feature: name the open feature it belongs to in SUBJECT, `ask:<NNN>-<slug>` (ask:<NNN>-{subject}), or by F=<NNN>, or point .tooling/feature.json at it\n", home::name_of(&d)), 2);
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
        Some(g) if name == "KARO_FEATURE_DIRECTORY" => Some(g.clone()),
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
    let number = name.split('-').next().unwrap_or_default();
    let mut out = format!("arbiter-ask: {trigger} recorded under {name} (its ruling goes to feature {number}, in the file of the task it is about, else rulings/) - the round arbiter rules on it, not the GM (its ruling reaches him only as a kept for_gm question, feature 432); dispatch `round-arbiter` with the MANIFEST below\n");
    if !stands.is_empty() {
        let _ = writeln!(out, "arbiter-ask: {stands}");
    } else if ASK_HINT.is_match(subject).unwrap_or(false)
        || ASK_WORDS.is_match(why).unwrap_or(false)
    {
        out.push_str("arbiter-ask: hint - if this asks about a spec or plan review, ask it with REVIEW=spec or REVIEW=plan, so an accept stands as its verdict (feature 409)\n");
    }
    ok(out)
}

// `fix done|declined <ids> <note> [<test>] [--landing <task>|<feature>:<task> --files "<paths>" [--feature <f>]]`: the test and the
// landing's flags after the note, or None for an argument it does not take.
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
        let found: Vec<String> = karo_records::features::rulings::homes(root)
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
        return fail(format!("{label}: refused - no open tooling fix: {wanted}; searched the active feature ({}), the feature an hour trigger names, every feature and the standalone tasks; open now: {open_now}\n", feature_label(root)), 1);
    }
    let mut last = Value::Null;
    // a LANDING= on a task already ticked settles its fix at once, and is said for each fix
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
            "{label}: {} fix(es) pending - {}: each a pending row naming {}, beside its ruling in this tree for its filing onto staging; done where that task's hand-in is (486 T11)\n",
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
