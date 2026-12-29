// The rows asked again of a candidate on the git in memory, its launcher, its gates and its first pass answered by the test
// (`run/described.rs`). That they are asked until they name no change is `rounds/tests.rs`'s.

use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use serde_json::json;

use super::*;
use crate::run::described::{words, world, World};
use karo_os::kept_build::LAUNCHER;

const POINTER: &str =
    "sync-with-main: a pointer does not resolve (above) - it said: f/t2.md:1: no such page\n";

// A world whose main holds the launcher, the scripts of [`GATES`] and `f/t2.md`, its programs answered by `says`: given the tree, the
// program's name and the command.
fn launched(tag: &str, says: impl Fn(&Path, &str, &Command) -> (i32, String) + 'static) -> World {
    let gates = GATES.map(|g| format!("scripts/gates/{g}"));
    let mut files: Vec<(&str, &str)> = gates.iter().map(|g| (g.as_str(), "a gate\n")).collect();
    files.extend([(LAUNCHER, "the launcher\n"), ("f/t2.md", "held\n")]);
    world(tag, &files, move |tree, cmd| {
        let all = words(cmd);
        says(tree, all.split(' ').next().unwrap(), cmd)
    })
}

// The launcher's rows refused with `said`, every other program passing.
fn rows_alone(program: &str, said: &str) -> (i32, String) {
    if program == "karo-gate.sh" {
        return (1, said.to_owned());
    }
    (0, String::new())
}

fn holds(tree: &Path, rel: &str) -> bool {
    tree.join(rel).is_file()
}

// The rows asked again of the candidate that holds `of`, the refused attempt the batch's first.
fn again(w: &World, of: &[HandIn]) -> Again {
    let todo: Vec<&HandIn> = of.iter().collect();
    eject(&w.lane(), &w.snap(), &todo, (1, None)).unwrap()
}

fn gone(of: &HandIn) -> Again {
    Again::Ejected(Out {
        gone: vec![of.commit.clone()],
        ..Out::default()
    })
}

// The launcher is asked the first pass's own rows of the candidate, and the change they name is ejected as a refusal's, what they said
// kept in a file of its own. Asked again of the candidate made without it, they name none.
// Asserts RED_CHARGED_TO_ITS_CAUSE.refused_changes_ejected_together.
#[test]
fn a_change_an_ejection_brings_to_light_is_ejected_in_the_same_attempt() {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&asked);
    let w = launched("rows-again-one", move |tree, program, cmd| {
        if program == "karo-gate.sh" && cmd.get_args().next().is_some() {
            kept.borrow_mut().push(words(cmd));
            if holds(tree, "f/new.md") {
                return (1, POINTER.replace("t2", "new"));
            }
        }
        (0, String::new())
    });
    let one = w.change("T01", &[("f/t1.md", "1\n")]);
    let two = w.change("T02", &[("f/new.md", "2\n")]);
    let of = [one.clone(), two.clone()];
    assert_eq!(again(&w, &of), gone(&two));
    assert_eq!(again(&w, &of[..1]), Again::Clear);
    assert_eq!(w.each("eject", "change"), [json!(two.commit)]);
    assert_eq!(w.each("eject", "why"), ["refusal"]);
    let said = w.of(ROWS_AGAIN);
    let sets = said.iter().map(|x| x["set"].as_array().unwrap().len());
    assert_eq!(sets.collect::<Vec<_>>(), [2, 1], "{said:?}");
    let unit = said[0]["red"][0].as_str().unwrap();
    let opening = "first-pass push-checks: sync-with-main: a pointer";
    assert!(unit.starts_with(opening), "{unit}");
    assert_eq!(said[1]["red"], json!([]));
    let at = said[0]["attempt"].as_str().unwrap();
    assert!(at.ends_with("lane-1-1-rows-2.log"), "{at}");
    let text = std::fs::read_to_string(at).unwrap();
    assert!(text.contains("f/new.md:1"), "{text}");
    let first = &asked.borrow()[0];
    assert!(first.starts_with("karo-gate.sh push-checks /"), "{first}");
    let skips = "--every --skip gate-stamp selftest --skip gate-stamp --skip ledger-owed";
    assert!(first.ends_with(skips), "{first}");
}

// Rows naming no change eject nothing: the next attempt runs, and reads what it meets.
#[test]
fn rows_naming_no_change_are_left_to_the_next_attempt() {
    let said = "sync-with-main: a review is owed (above)\n";
    let w = launched("rows-again-loose", |_, program, _| {
        rows_alone(program, said)
    });
    let of = [w.change("T01", &[("f/loose", "1\n")])];
    assert_eq!(again(&w, &of), Again::Clear);
    let red = w.each(ROWS_AGAIN, "red");
    assert_eq!(red[0].as_array().unwrap().len(), 1, "{red:?}");
    assert!(w.of("eject").is_empty());
}

// The first pass's other gates are asked beside the rows, told the tasks the landing tells them: the plan gate's change is ejected,
// and the change a claims check is owed on is held for its wait; a gate that passes says nothing.
#[test]
fn a_change_another_gate_names_goes_or_waits_in_the_same_attempt() {
    let w = launched("rows-again-gates", |tree, program, cmd| {
        let plan = holds(tree, "f/plan.md");
        let said = match program {
            "plan-gate.sh" if plan => {
                let mut env = cmd.get_envs();
                let ticks = env.find(|(k, _)| *k == "KARO_LAND_TICKS").unwrap().1;
                let ticks = ticks.unwrap().to_string_lossy();
                format!("f/plan.md:1: no CLEAR review of {ticks}\n")
            }
            "claims-gate.sh" if holds(tree, "f/claim.md") && !plan => {
                "owed (code changed): f/claim.md::one\n".to_owned()
            }
            _ => return (0, String::new()),
        };
        (1, said)
    });
    let of = [
        w.change("T01", &[("f/t1.md", "1\n")]),
        w.change("T02", &[("f/plan.md", "2\n")]),
        w.change("T04", &[("f/claim.md", "4\n")]),
    ];
    assert_eq!(again(&w, &of), gone(&of[1]));
    let left = [of[0].clone(), of[2].clone()];
    let Again::Waits(waiting, hold) = again(&w, &left) else {
        panic!("no hold: {:?}", w.of(ROWS_AGAIN))
    };
    assert_eq!(waiting, [1]);
    assert!(hold.rows[0].contains("a claim is owed a check"));
    let red = w.each(ROWS_AGAIN, "red");
    let first = red[0][0].as_str().unwrap();
    assert!(first.contains("review of T01 T02 T04"), "{first}");
}

// The rows are traced as an attempt's are: the change that brought the row, and not the one that edited its file, is ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_row_an_ejection_brings_to_light_is_charged_to_the_change_that_brought_it() {
    let w = launched("rows-again-earlier", |tree, program, cmd| {
        let said = match program {
            _ if !holds(tree, "rule.txt") => return (0, String::new()),
            "karo-gate.sh" if cmd.get_args().next().is_some() => POINTER.to_owned(),
            "make" => crate::run::bare::row("push-checks: f/t2.md:1: no such page"),
            _ => return (0, String::new()),
        };
        (1, said)
    });
    let rule = w.change("T01", &[("rule.txt", "1\n")]);
    let edit = w.change("T02", &[("f/t2.md", "more\n")]);
    assert_eq!(again(&w, &[rule.clone(), edit.clone()]), gone(&rule));
    assert_eq!(w.each("spared", "change"), [json!(edit.commit)]);
}

// A row over the fix-up's own delta ejects nothing though a change of the set holds the file too: the next attempt drops the fix-up.
#[test]
fn a_row_over_the_fix_up_s_own_delta_ejects_no_change() {
    let w = launched("rows-again-own", |_, program, _| {
        rows_alone(program, POINTER)
    });
    let of = [w.change("T01", &[("f/t2.md", "1\n")])];
    let fixed = w.filing("f/t2.md", "2\n");
    let l = w.lane();
    let batch = json!({"batch": "lane-1", "n": 1, "base": of[0].commit});
    l.append(fixup::KIND, &batch).unwrap();
    let arrived = json!({"batch": "lane-1", "commit": fixed, "code": 0});
    l.append("fixed", &arrived).unwrap();
    assert_eq!(again(&w, &of), Again::Clear);
    let red = w.each(ROWS_AGAIN, "red");
    assert_eq!(red[0].as_array().unwrap().len(), 1, "{red:?}");
    assert!(w.of("eject").is_empty());
}

// The tasks the gates are told are the first feature's, plain, as the landing tells them.
#[test]
fn the_gates_are_told_the_first_feature_s_tasks_by_their_plain_ids() {
    let told = |f: &str, t: &str| {
        ticks(&LandArgs {
            spec: String::new(),
            mixed: f.contains(' '),
            f_arg: f.to_owned(),
            t_arg: t.to_owned(),
            note: String::new(),
        })
    };
    assert_eq!(told("F=501", "T=T1 T2"), "T1 T2");
    assert_eq!(told("F=501 499", "T=501:T1 499:T3 501:T2"), "T1 T2");
}

// A tree with no launcher has no rows to ask, and nothing is written.
#[test]
fn a_tree_with_no_launcher_asks_nothing() {
    let b = crate::run::bare::bare("rows-again-none");
    let s = Snap {
        id: "lane-1",
        d: "d1",
        tree: &b.tree,
    };
    assert_eq!(eject(&b.lane(), &s, &[], (1, None)), Ok(Again::Clear));
    assert!(b.lines().is_empty());
}

// The rows asked of a launcher that is a `sh`: a refusal is said as the first pass says it; a build that failed is what it printed, the
// gates not asked; and rows that hold are what was printed, no row of it.
#[test]
fn the_rows_command_s_refusal_is_a_row_and_its_failed_build_is_none() {
    let b = crate::run::bare::bare("rows-again-asked");
    let s = Snap {
        id: "lane-1",
        d: "d1",
        tree: &b.tree,
    };
    let args = LandArgs {
        spec: "461-x".to_owned(),
        mixed: false,
        f_arg: "F=461".to_owned(),
        t_arg: "T=T01".to_owned(),
        note: String::new(),
    };
    let launcher = b.tree.join("launcher");
    let gate = b.tree.join("scripts/gates").join(GATES[0]);
    std::fs::create_dir_all(gate.parent().unwrap()).unwrap();
    let put = |at: &Path, text: &str| {
        std::fs::write(at, format!("#!/bin/sh\n{text}\n")).unwrap();
        let exec = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(at, exec).unwrap();
    };
    put(
        &gate,
        "touch gate-asked; echo \"$KARO_PROJECT_TREE\" > told",
    );
    let marked = b.tree.join("gate-asked");
    let of = |text: &str| {
        put(&launcher, text);
        asked(&s, &launcher, &args)
    };
    assert_eq!(of("echo 'error: no build'; exit 1"), "error: no build\n");
    assert_eq!(
        of("echo 'sync-with-main: half built'; exit 101"),
        "sync-with-main: half built\n"
    );
    assert!(!marked.exists());
    assert_eq!(of("echo clean"), "clean\n");
    assert!(marked.exists());
    let said = of(
        "echo 'sync-with-main: a pointer does not resolve - it said: f/a.md:1: no page'; exit 1",
    );
    assert!(said.starts_with(REFUSED), "{said}");
    assert!(said.contains("f/a.md:1: no page"), "{said}");
    // a project with no scripts of its own is asked of the running build's, each told the tree it judges
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    karo_os::testkit::tools_elsewhere(&b.tree, &b.tree.join("kept"));
    std::fs::remove_file(&marked).unwrap();
    let _ = of("echo \"sync-with-main: $KARO_PROJECT_TREE\"");
    assert!(marked.exists());
    let told = std::fs::read_to_string(b.tree.join("told")).unwrap();
    assert_eq!(told, format!("{}\n", b.tree.display()));
}
