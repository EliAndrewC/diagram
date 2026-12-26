// A capture the index has never seen: counted in a search's answer, added as the command that archived it ends, and its shard committed by
// the next build.

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_archive::store::Archive;
use l7r_gate_archive::testkit::{git, World};

use super::{after, lacking, note};
use crate::cli::Reach;
use crate::embed::Embed;
use crate::index::{build, commit, find};
use crate::testkit::{corpus, put, q, Fake};
use crate::{index_dir, npz, Reply};

const NEW: &str = "ab/new111/20261225T000000Z/text.txt";

// The world's index built whole, then a page archived in each of two shards and not indexed.
fn behind(tag: &str) -> World {
    let w = World::new(tag);
    let dir = w.store().dir;
    corpus(&dir, &w.root);
    let mut fake = Fake::default();
    build(&dir, &w.root, &mut fake, &[], 0, (0, 0), &mut |_| ()).unwrap();
    assert_eq!(note(&dir, &w.root).unwrap(), "");
    put(&dir.join("ab/old000/20261101T000000Z/text.txt"), "Wells.");
    put(&dir.join("cd/old999/20261101T000000Z/text.txt"), "Kilns.");
    w
}

// `after` over a step that archives `texts` and prints `out`: its reply and what was said.
fn archive(w: &World, texts: &[(&str, &str)], out: &str, fail: bool) -> (Reply, Vec<String>) {
    let said = RefCell::new(Vec::new());
    let dir = w.store().dir;
    let step = || {
        for (rel, text) in texts {
            put(&dir.join(rel), text);
        }
        Reply {
            stdout: out.to_owned(),
            stderr: "kept".to_owned(),
            code: 3,
        }
    };
    let reach = Reach {
        store: &|_: &Path, _: bool| -> Archive { w.store() },
        embed: &|_: &Path, _: &Path| -> Box<dyn Embed> {
            Box::new(Fake {
                fail,
                ..Fake::default()
            })
        },
        say: &|l: &str| said.borrow_mut().push(l.to_owned()),
        when: &|| (0, 0),
    };
    let reply = after(&step, &w.root, &reach);
    (reply, said.into_inner())
}

#[test]
fn the_pages_lacking_are_counted_and_an_empty_text_is_not() {
    let w = behind("sem-lag");
    let dir = w.store().dir;
    // two files of one capture are one page; a text of whitespace alone can never be indexed, so it is not counted as lacking, short or
    // longer than the part read first; one whose words begin past that part is
    let long = " ".repeat(5000);
    put(&dir.join("cd/old999/20261101T000000Z/served.txt"), "Kilns.");
    put(&dir.join("cd/blank/20261101T000000Z/text.txt"), " \n ");
    put(&dir.join("cd/wide/20261101T000000Z/text.txt"), &long);
    let count = || lacking(&dir, &w.root).unwrap();
    assert_eq!((count().archived, count().record), ((2, 8), (0, 7)));
    let late = format!("{long}Dyes.");
    put(&dir.join("cd/wide/20261101T000000Z/text.txt"), &late);
    assert_eq!(count().archived, (3, 8));
    // a folder named as a text cannot be read, and is counted; so is a record page written since
    std::fs::create_dir_all(dir.join("ef/odd/x.txt")).unwrap();
    put(&w.root.join(q("0103-wells.html")), "<p>Wells.</p>");
    let told = "the index lacks them: 4 of the archive's 9 pages, 1 of the record's 8 - ";
    assert!(note(&dir, &w.root).unwrap().contains(told));
    put(&index_dir(&dir).join("zz.npz"), "not a shard");
    assert!(note(&dir, &w.root).is_err());
}

#[test]
fn what_a_command_archives_is_added_and_nothing_else_lacking() {
    let w = behind("sem-after");
    let dir = w.store().dir;
    let words = "Charcoal kilns stood above the village.";
    let (r, said) = archive(&w, &[(NEW, words)], "archived\n", false);
    // its output said before the embedding, and not twice; its code and stderr its own
    assert_eq!(
        (r.stdout.as_str(), r.stderr.as_str(), r.code),
        ("", "kept", 3)
    );
    assert_eq!(
        said,
        ["archived", "semantic-index: ab - 3 passages, 1 embedded"]
    );
    let hits = find(&dir, words, &mut Fake::default(), 1).unwrap();
    assert_eq!(hits[0].1, NEW);
    assert_eq!(lacking(&dir, &w.root).unwrap().archived.0, 2);
    // a shard the index has not yet, from a command that prints nothing
    let (_, said) = archive(
        &w,
        &[("ef/e1/20261225T000000Z/text.txt", "Dyes.")],
        "",
        false,
    );
    assert_eq!(said, ["semantic-index: ef - 1 passages, 1 embedded"]);
    // the shards wait in the working copy, and the next build's commit takes them
    assert_eq!(commit(&w.store(), &mut |_| ()).unwrap(), "");
    assert!(git(&w.remote, &["log", "-1", "--format=%s", "main"]).contains("ab, cd, ef"));
}

#[test]
fn a_command_that_archives_nothing_or_whose_embedder_fails_ends_as_it_did() {
    let w = behind("sem-after-none");
    let dir = w.store().dir;
    let (r, said) = archive(&w, &[], "nothing new\n", false);
    assert_eq!((r.stdout.as_str(), said.len()), ("nothing new\n", 0));
    let (r, said) = archive(&w, &[(NEW, "Dyes.")], "archived\n", true);
    assert_eq!((r.code, said.len()), (3, 2));
    assert!(said[1].contains("not all added to the search by meaning: the stand-in refused"));
    assert_eq!(lacking(&dir, &w.root).unwrap().archived.0, 3);
    // no index: none is begun by a capture
    std::fs::remove_dir_all(index_dir(&dir)).unwrap();
    let (r, _) = archive(
        &w,
        &[("ab/n2/20261225T000000Z/text.txt", "x")],
        "out\n",
        false,
    );
    assert_eq!(r.stdout, "out\n");
    assert!(!index_dir(&dir).exists());
    assert!(npz::paths(&index_dir(&dir).join("ab.npz")).is_err());
}
