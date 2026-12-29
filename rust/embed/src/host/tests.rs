// The container's one server.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use karo_os::tempdir::TempDir;

use super::{connect, host, name, take};
use crate::testkit::{own, stand};
use crate::{Network, Options};

// The environment of servers whose places stand in `dir`.
fn places_in(dir: &Path) -> impl Fn(&str) -> String + Sync {
    let places = dir.join("places").display().to_string();
    move |k| {
        if k == "KARO_EMBED_PLACES_DIR" {
            places.clone()
        } else {
            String::new()
        }
    }
}

// No environment: no place asked for.
fn none(_: &str) -> String {
    String::new()
}

// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn one_host_holds_the_model_and_answers_until_it_is_idle() {
    let dir = TempDir::new("embed-host");
    let o = own(dir.path(), 1);
    let loads = AtomicUsize::new(0);
    let load = || {
        loads.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(200));
        Ok((crate::tok::load(&o.model_dir)?, stand(&o)?))
    };
    let began = Instant::now();
    std::thread::scope(|s| {
        // four started at once: one takes the name and loads, the others end having loaded nothing
        let hosts: Vec<_> = (0..4)
            .map(|_| s.spawn(|| host(&o, &none, &|_| (), &load)))
            .collect();
        let ask = |line: &str| {
            let mut to = loop {
                if let Ok(to) = connect(&o) {
                    break to;
                }
                std::thread::sleep(Duration::from_millis(5));
            };
            to.write_all(line.as_bytes()).unwrap();
            let mut said = Vec::new();
            to.read_to_end(&mut said).unwrap();
            said
        };
        // a caller that sends nothing and goes takes no one's turn; one there before the model is loaded waits for it
        drop(connect(&o));
        let said = ask("[\"a\"]\n");
        assert!(said.starts_with(b"ok 1 3\n") && said.len() == 7 + 12);
        assert!(ask("what\n").starts_with(b"err a request is a JSON array"));
        assert!(hosts.into_iter().all(|h| h.join().unwrap().is_ok()));
    });
    assert!(began.elapsed() >= Duration::from_secs(1));
    assert_eq!(loads.load(Ordering::SeqCst), 1);
    // gone, its name is free: no server answers, and the next host's own failure is said
    assert!(connect(&o).is_err());
    assert_eq!(
        host(&o, &none, &|_| (), &|| Err("no runtime".to_owned())),
        Err("no runtime".to_owned())
    );
}

// A network that counts itself held for as long as it lives, as a loaded model does.
struct Counted(Arc<AtomicUsize>);

impl Network for Counted {
    fn cls(
        &mut self,
        _: Vec<i64>,
        _: Vec<i64>,
        n: usize,
        _: usize,
    ) -> Result<(Vec<f32>, usize), String> {
        // the models held as this one answers
        #[expect(clippy::cast_precision_loss, reason = "one or two")]
        let held = self.0.load(Ordering::SeqCst) as f32;
        Ok((vec![held; n], 1))
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

// Two trees whose embedders differ (here in an option): the second's server loads its model only once the first's is gone, which goes
// as the second waits, not after its idle minute.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn servers_of_different_code_never_hold_two_models() {
    let dir = TempDir::new("embed-slot");
    let first = own(dir.path(), 60);
    let mut second = first.clone();
    second.batch += 1;
    second.idle = 1;
    let held = Arc::new(AtomicUsize::new(0));
    let most = AtomicUsize::new(0);
    let var = places_in(dir.path());
    let serve = |o: &Options| {
        host(o, &var, &|_| (), &|| {
            most.fetch_max(held.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            let net: Box<dyn Network> = Box::new(Counted(held.clone()));
            Ok((crate::tok::load(&o.model_dir)?, net))
        })
    };
    let began = Instant::now();
    std::thread::scope(|s| {
        let up = |o: &Options| {
            let mut to = loop {
                if let Ok(to) = connect(o) {
                    break to;
                }
                std::thread::sleep(Duration::from_millis(5));
            };
            to.write_all(b"[\"a\"]\n").unwrap();
            let mut said = Vec::new();
            to.read_to_end(&mut said).unwrap();
            said
        };
        let one = s.spawn(|| serve(&first));
        assert!(up(&first).starts_with(b"ok 1 1\n"));
        let two = s.spawn(|| serve(&second));
        assert!(up(&second).starts_with(b"ok 1 1\n"));
        assert!(one.join().unwrap().is_ok() && two.join().unwrap().is_ok());
    });
    assert_eq!(most.load(Ordering::SeqCst), 1);
    assert!(began.elapsed() < Duration::from_secs(30));
}

// A search killed as its server waited for a place: nobody takes an answer, so the model goes at once, not after its idle minute.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn a_model_no_caller_waits_for_any_more_is_let_go_at_once() {
    let dir = TempDir::new("embed-orphan");
    let o = own(dir.path(), 60);
    let began = Instant::now();
    let load = || {
        let mut to = connect(&o).map_err(|e| e.to_string())?;
        to.write_all(b"[\"a\"]\n").map_err(|e| e.to_string())?;
        Ok((crate::tok::load(&o.model_dir)?, stand(&o)?))
    };
    let var = places_in(dir.path());
    assert_eq!(host(&o, &var, &|_| (), &load), Ok(()));
    // its place with it
    assert!(crate::places::held(&var, &|_| ()).is_some());
    assert!(began.elapsed() < Duration::from_secs(30));
}

// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn a_server_is_named_by_everything_its_vectors_rest_on() {
    let dir = TempDir::new("embed-name");
    let o = own(dir.path(), 1);
    assert_eq!(name(&o), name(&o.clone()));
    let mut other = o.clone();
    other.batch += 1;
    assert_ne!(name(&o), name(&other));
    // a name no socket can have (past 107 bytes) is said
    let said = take(&"s".repeat(200)).unwrap_err();
    assert!(said.starts_with("the server's socket: "), "{said}");
}

// Catches a model loaded into a container with no room for it: the load comes only once the memory in use has fallen.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_room.
#[test]
fn a_model_is_loaded_only_once_there_is_room_for_it() {
    let dir = TempDir::new("embed-no-room");
    let o = own(dir.path(), 1);
    let at = dir.path().display().to_string();
    let used = |gib: u64| {
        let stat = format!("anon {}\n", gib << 30);
        std::fs::write(dir.path().join("memory.stat"), stat).unwrap();
    };
    std::fs::write(dir.path().join("memory.max"), format!("{}\n", 10_u64 << 30)).unwrap();
    used(9);
    let var = |k: &str| match k {
        "KARO_EMBED_CGROUP" | "HOME" => at.clone(),
        _ => String::new(),
    };
    let waits = AtomicUsize::new(0);
    let say = |s: &str| {
        assert!(s.contains("1024 MiB are free"), "{s}");
        waits.fetch_add(1, Ordering::SeqCst);
        used(1);
    };
    let load = || {
        assert_eq!(waits.load(Ordering::SeqCst), 1);
        Err("loaded".to_owned())
    };
    assert_eq!(host(&o, &var, &say, &load), Err("loaded".to_owned()));
}
