// The engines a live map is drawn by, and each one's identity: its binary, taken once a run, and never its sources map by map.
//
// There are two: the hamlet driver (`rust/phases`' `hamlet`, which reads its spec and nothing else) and the building-map engine
// (`l7r-building-maps`, whose `hand-sheet` and `compound` draw the sheets and report every file they read). Each is identified by its binary's GNU
// build id, a hash the linker takes over the linked output, so any change to the engine or to what is compiled into it moves it. A binary
// with no such note is hashed whole.
//
// A stale binary is no engine: an id read from a binary older than its sources would answer `CACHED` after an engine edit. So the binary
// is asked of `scripts/gates/l7r-gate.sh <engine>` with `L7R_GATE_PRINT_FRESH=1`, which builds it where it is stale and prints its path. A
// check that must not build ([`super::is_current`]) sets `L7R_GATE_STALE_OK=1` and `L7R_GATE_NO_BUILD=1` too, so that neither a stale nor a
// missing binary is built and no path is printed for either; and a map whose engine cannot be named fresh is not current.
//
// Research: plumbing - NONE: names and identifies the engine binaries, deciding nothing about a map

use std::fmt::Write as _;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::walk::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Engine {
    Hamlet,
    BuildingMaps,
}

impl Engine {
    // The engine a map of `kind` is drawn by, or None (a frozen exhibit, an unclassified folder).
    #[must_use]
    pub fn of(kind: Kind) -> Option<Self> {
        match kind {
            Kind::Hamlet => Some(Self::Hamlet),
            Kind::Compound | Kind::HandSheet => Some(Self::BuildingMaps),
            Kind::Frozen | Kind::Report => None,
        }
    }

    // The engine's word to `l7r-gate.sh`, and its name in an entry's meta.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Hamlet => "hamlet",
            Self::BuildingMaps => "building-maps",
        }
    }
}

// Where an engine's binary is: the launcher's fresh build in a run, a stand-in in a test.
pub trait Binaries {
    // The engine's binary, fresh.
    //
    // # Errors
    // No fresh binary can be named: its build failed, or (a check that builds none) it is stale.
    fn binary(&mut self, engine: Engine) -> Result<PathBuf, String>;
}

// The launcher, `scripts/gates/l7r-gate.sh <engine>`, asked for each engine's fresh binary; `build` false builds none.
pub struct Launcher {
    pub root: PathBuf,
    pub build: bool,
}

impl Binaries for Launcher {
    fn binary(&mut self, engine: Engine) -> Result<PathBuf, String> {
        let mut cmd = Command::new(self.root.join("scripts/gates/l7r-gate.sh"));
        cmd.arg(engine.word())
            .env("L7R_GATE_PRINT_FRESH", "1")
            .current_dir(&self.root);
        if self.build {
            cmd.env_remove("L7R_GATE_STALE_OK")
                .env_remove("L7R_GATE_NO_BUILD");
        } else {
            // neither a stale binary built nor a missing one: the launcher builds where there is none unless told not to
            cmd.env("L7R_GATE_STALE_OK", "1")
                .env("L7R_GATE_NO_BUILD", "1");
        }
        let done = l7r_os::spawn::output(&mut cmd)
            .map_err(|e| format!("the {} engine's launcher did not start: {e}", engine.word()))?;
        let path = String::from_utf8_lossy(&done.stdout).trim().to_owned();
        if done.status.success() && !path.is_empty() {
            return Ok(PathBuf::from(path));
        }
        Err(if self.build {
            format!(
                "the {} engine could not be built - fix what the build names: {}",
                engine.word(),
                String::from_utf8_lossy(&done.stderr).trim()
            )
        } else {
            format!(
                "the {} engine's binary is older than its sources (built by the next make map)",
                engine.word()
            )
        })
    }
}

// The bytes a counted block of hashing stands for.
pub const BLOCK: u64 = 64;

// A little-endian integer of `n` bytes at `at` of `b`.
fn le(b: &[u8], at: usize, n: usize) -> Option<u64> {
    let bytes = b.get(at..at + n)?;
    Some(
        bytes
            .iter()
            .rev()
            .fold(0u64, |acc, x| (acc << 8) | u64::from(*x)),
    )
}

// The GNU build id of the 64-bit little-endian ELF file at `path`, hex, from its program headers' notes; None where it has none.
fn gnu_build_id(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut head = [0u8; 64];
    f.read_exact(&mut head).ok()?;
    if head[..4] != *b"\x7fELF" || head[4] != 2 || head[5] != 1 {
        return None;
    }
    let (phoff, phentsize, phnum) = (
        le(&head, 0x20, 8)?,
        le(&head, 0x36, 2)?,
        le(&head, 0x38, 2)?,
    );
    let mut table = vec![0u8; usize::try_from(phentsize * phnum).ok()?];
    f.seek(SeekFrom::Start(phoff)).ok()?;
    f.read_exact(&mut table).ok()?;
    for ph in table.chunks(usize::try_from(phentsize).ok()?) {
        // PT_NOTE
        if le(ph, 0, 4)? != 4 {
            continue;
        }
        let (offset, size) = (le(ph, 0x08, 8)?, le(ph, 0x20, 8)?);
        let mut notes = vec![0u8; usize::try_from(size).ok()?];
        f.seek(SeekFrom::Start(offset)).ok()?;
        f.read_exact(&mut notes).ok()?;
        let mut at = 0usize;
        while at + 12 <= notes.len() {
            let namesz = usize::try_from(le(&notes, at, 4)?).ok()?;
            let descsz = usize::try_from(le(&notes, at + 4, 4)?).ok()?;
            let kind = le(&notes, at + 8, 4)?;
            let name_at = at + 12;
            let desc_at = name_at + namesz.next_multiple_of(4);
            let next = desc_at + descsz.next_multiple_of(4);
            // NT_GNU_BUILD_ID, its owner "GNU\0"
            if kind == 3 && notes.get(name_at..name_at + namesz) == Some(b"GNU\0") {
                let desc = notes.get(desc_at..desc_at + descsz)?;
                return Some(desc.iter().fold(String::new(), |mut s, b| {
                    let _ = write!(s, "{b:02x}");
                    s
                }));
            }
            at = next;
        }
    }
    None
}

// The engine binary's identity: `gnu:<its build id>`, or `sha256:<the whole file's>` for a binary without the note, with the bytes it
// hashed for that (0 for a build id).
//
// # Errors
// The binary cannot be read.
pub fn identity(path: &Path) -> Result<(String, u64), String> {
    if let Some(id) = gnu_build_id(path) {
        return Ok((format!("gnu:{id}"), 0));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((
        format!("sha256:{}", l7r_base::sha256::hex(&bytes)),
        bytes.len() as u64,
    ))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

// `binary args...` run from the tree's root with the tree named to it (`L7R_GATE_TREE`, the launcher's), its output kept.
//
// # Errors
// The binary did not start.
pub fn run(root: &Path, binary: &Path, args: &[String]) -> Result<Ran, String> {
    let mut cmd = Command::new(binary);
    cmd.args(args).env("L7R_GATE_TREE", root).current_dir(root);
    let done = l7r_os::spawn::output(&mut cmd)
        .map_err(|e| format!("{} did not start: {e}", binary.display()))?;
    Ok(Ran {
        code: done.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&done.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
    })
}

// What a live map's drawing is drawn from, as path prefixes from the tree's root. The review gate redraws maps only for a change that holds
// one of these, so that a change to a tooling crate draws none.
//
// They are each engine's build sources (the launcher's `SOURCES` for `building-maps` and `hamlet` in `scripts/gates/l7r-gate.sh`, the path crates
// that `rust/building_maps/Cargo.toml` names, and the workspace's manifest, lock and linker config), and what the engines read that changes a
// drawing: the pool (its specs, hand sheets and notes) and the building types' declaration. Every file of a crate counts, not its `.rs`
// files alone, because a data file compiled in (the `research` crate's `.tsv` tables) moves the binary's build id as code does.
//
// Two things are left out. What only the page reads (modal texts, `l7r/diagram/interactive/assets/choices.json`, the research fragments) does not change which
// elements a map draws, and that is all the review gate asks; the cache still draws the sheet again for it. And of `rust/guard` only
// `shared` is listed, the one part of it an engine links (the building-map engine; the hamlet driver links none); the launcher's staleness
// check for `building-maps` counts all of `rust/guard`, which errs toward a rebuild.
pub const DRAWN_FROM: [&str; 13] = [
    "rust/building_maps/",
    "rust/phases/",
    "rust/gate/crates/core/",
    "rust/gate/crates/pool/",
    "rust/gate/crates/registry/",
    "rust/gate/crates/research/",
    "rust/guard/shared/",
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    ".cargo/config.toml",
    "pool/",
    "l7r/diagram/buildings/types.json",
    "map-data/buildings/types.json",
];

// Whether a change to the repository-relative `path` can change a live map's drawing ([`DRAWN_FROM`]). A frozen map is never drawn.
#[must_use]
pub fn drawn_from(path: &str) -> bool {
    !path.starts_with("pool/legacy/") && DRAWN_FROM.iter().any(|p| path.starts_with(p))
}

#[cfg(test)]
mod tests;
