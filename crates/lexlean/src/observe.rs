//! The record of what the compiler read for one answer of `serve`
//! (SPEC.md §23.4).
//!
//! An answer of `serve` is a function of the files the compiler read, so the
//! reads have to be known. Every read of a project file goes through
//! [`read`], every look for one through [`symlink_metadata`] (a file that is
//! looked for and absent is part of the answer: were it to appear, the
//! answer could change), the walk of the source roots reports what it found
//! through [`listed`], and the linker names each module it read through
//! [`module`].
//! While a [`record`] is open on a directory, they are noted against it,
//! for the reads made under the owner that opened it (that thread, and the
//! compile thread it spawns); with none open they cost one atomic load.
//!
//! The record is of paths beneath the directory it is open on, `/`
//! separated. A file outside that directory is not recorded (a workspace
//! file above a member project, when the record is open on the member), and
//! neither is a file's identity or a symbolic link: the compiler refuses
//! both where they matter (§25.1).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::artifact::content_id::Kappa;

/// What was read while a record was open.
#[derive(Default, Clone)]
pub(crate) struct Observed {
    /// Each file read, with the κ-label of the bytes read.
    pub(crate) read: BTreeMap<String, Kappa>,
    /// Each path looked for, and whether it was there.
    pub(crate) probed: BTreeMap<String, bool>,
    /// Each module file read, with the module's name.
    pub(crate) modules: BTreeMap<String, String>,
    /// Every module path found beneath the source roots.
    pub(crate) listed: BTreeSet<String>,
    /// Whether the source roots were walked: an answer refused before its
    /// project's modules were looked for does not depend on them.
    pub(crate) walked: bool,
    /// Each directory walked whole, with every entry the walk found beneath
    /// it: a file that appears or goes there can change the answer.
    pub(crate) enumerated: BTreeMap<String, BTreeSet<String>>,
}

struct Open {
    id: usize,
    /// The owner the record was opened under; only its reads are noted.
    owner: usize,
    root: PathBuf,
    observed: Observed,
}

std::thread_local! {
    /// Whose reads this thread makes: its own, unless it adopted the owner
    /// of the thread that spawned it.
    static OWNER: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The owner of this thread's reads.
pub(crate) fn owner() -> usize {
    OWNER.with(|owner| {
        if owner.get() == 0 {
            owner.set(NEXT.fetch_add(1, Ordering::SeqCst));
        }
        owner.get()
    })
}

/// Make this thread's reads count as `owner`'s: a thread spawned to do part
/// of another's work (the compile thread of a check) calls it first. WASI
/// has no threads, so nothing there adopts an owner.
#[cfg(not(target_os = "wasi"))]
pub(crate) fn adopt(owner: usize) {
    OWNER.with(|cell| cell.set(owner));
}

/// How many records are open; zero is the fast path of every read.
static OPEN: AtomicUsize = AtomicUsize::new(0);
static NEXT: AtomicUsize = AtomicUsize::new(1);
static RECORDS: Mutex<Vec<Open>> = Mutex::new(Vec::new());

fn records() -> std::sync::MutexGuard<'static, Vec<Open>> {
    RECORDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Closes its record when dropped, so a panic of the work leaves none open.
struct Closing(usize);

impl Drop for Closing {
    fn drop(&mut self) {
        let mut open = records();
        if let Some(at) = open.iter().position(|record| record.id == self.0) {
            open.remove(at);
            OPEN.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

/// Run `work` and return what it read beneath `root`.
/// Records on different directories do not see each other's reads.
pub(crate) fn record<T>(root: &Path, work: impl FnOnce() -> T) -> (T, Observed) {
    let recording = open(root);
    let result = work();
    (result, recording.finish())
}

/// A record open on a directory until it is finished or dropped: what
/// [`record`] keeps open around its work, for work that is not one call.
pub(crate) struct Recording(Closing);

/// Open a record on `root` under this thread's owner.
pub(crate) fn open(root: &Path) -> Recording {
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    records().push(Open {
        id,
        owner: owner(),
        root: root.to_path_buf(),
        observed: Observed::default(),
    });
    OPEN.fetch_add(1, Ordering::SeqCst);
    Recording(Closing(id))
}

impl Recording {
    /// Close the record and return what was read beneath its directory.
    pub(crate) fn finish(self) -> Observed {
        let id = (self.0).0;
        let observed = records()
            .iter_mut()
            .find(|record| record.id == id)
            .map(|record| std::mem::take(&mut record.observed))
            .unwrap_or_default();
        drop(self);
        observed
    }
}

/// `path` as the record on `root` names it: its `/`-separated path beneath
/// `root`. A path that is not beneath `root` is not this record's.
fn relative(root: &Path, path: &Path) -> Option<String> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    // The project names its files beneath its canonical root (§25.1); a path
    // given another way is named by the canonical form of its directory.
    let absolute = if absolute.starts_with(root) {
        absolute
    } else {
        match (absolute.parent(), absolute.file_name()) {
            (Some(parent), Some(name)) => {
                std::fs::canonicalize(parent).map_or(absolute.clone(), |parent| parent.join(name))
            }
            _ => absolute,
        }
    };
    let beneath = absolute.strip_prefix(root).ok()?;
    let parts: Vec<String> = beneath
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(parts.join("/"))
}

fn note(path: &Path, what: impl Fn(&mut Observed, String)) {
    // A record notes the reads made under the owner that opened it: the
    // thread of one `serve` request and the compile thread it spawns, never
    // work on other threads (§23.4).
    let owner = owner();
    for record in records().iter_mut().filter(|record| record.owner == owner) {
        if let Some(name) = relative(&record.root, path) {
            what(&mut record.observed, name);
        }
    }
}

/// `std::fs::symlink_metadata`, noted in every open record: the path was
/// looked for, and it was there or it was not.
pub(crate) fn symlink_metadata(path: impl AsRef<Path>) -> std::io::Result<std::fs::Metadata> {
    let result = std::fs::symlink_metadata(path.as_ref());
    if OPEN.load(Ordering::SeqCst) != 0 {
        let found = match &result {
            Ok(_) => Some(true),
            Err(io_error) if io_error.kind() == std::io::ErrorKind::NotFound => Some(false),
            Err(_) => None,
        };
        if let Some(found) = found {
            note(path.as_ref(), |observed, name| {
                observed.probed.insert(name, found);
            });
        }
    }
    result
}

/// `std::fs::read`, noted in every open record.
pub(crate) fn read(path: impl AsRef<Path>) -> std::io::Result<Vec<u8>> {
    let bytes = match std::fs::read(path.as_ref()) {
        Ok(bytes) => bytes,
        Err(io_error) => {
            if io_error.kind() == std::io::ErrorKind::NotFound && OPEN.load(Ordering::SeqCst) != 0 {
                note(path.as_ref(), |observed, name| {
                    observed.probed.insert(name, false);
                });
            }
            return Err(io_error);
        }
    };
    if OPEN.load(Ordering::SeqCst) != 0 {
        let kappa = Kappa::of(&bytes);
        note(path.as_ref(), |observed, name| {
            observed.read.insert(name, kappa);
        });
    }
    Ok(bytes)
}

/// The file at `path` was read as the module `module`.
pub(crate) fn module(module: &str, path: &Path) {
    if OPEN.load(Ordering::SeqCst) != 0 {
        note(path, |observed, name| {
            observed.modules.insert(name, module.to_owned());
        });
    }
}

/// The walk of the source roots found a module file at `path`.
pub(crate) fn listed(path: &Path) {
    if OPEN.load(Ordering::SeqCst) != 0 {
        note(path, |observed, name| {
            observed.listed.insert(name);
        });
    }
}

/// Every entry beneath `dir`, as a walk that follows no link finds it: its
/// path relative to `dir`, `/`-separated, a directory's ending in `/`.
fn entries_of(dir: &Path) -> BTreeSet<String> {
    walkdir::WalkDir::new(dir)
        .follow_links(false)
        .min_depth(1)
        .into_iter()
        .flatten()
        .map(|entry| {
            let beneath = entry.path().strip_prefix(dir).unwrap_or(entry.path());
            let mut name = beneath
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            if entry.file_type().is_dir() {
                name.push('/');
            }
            name
        })
        .collect()
}

/// The directory `dir` is walked whole: what is beneath it, noted in every
/// open record that `dir` is beneath, is part of the answer.
pub(crate) fn enumerating(dir: &Path) {
    if OPEN.load(Ordering::SeqCst) != 0 {
        let found = entries_of(dir);
        note(dir, |observed, name| {
            observed.enumerated.insert(name, found.clone());
        });
    }
}

/// The source roots of the project at `root` are being walked: noted in
/// every open record that `root` is beneath, whatever the walk finds.
pub(crate) fn walking(root: &Path) {
    if OPEN.load(Ordering::SeqCst) != 0 {
        note(root, |observed, _| observed.walked = true);
    }
}

/// Whether every file `observed` read beneath `root` still holds the bytes
/// of the label it was read with, and every path it looked for is still
/// there or still absent. Nothing is recorded: the caller replays the
/// record when it holds.
pub(crate) fn still_holds(root: &Path, observed: &Observed) -> bool {
    observed.read.iter().all(|(name, kappa)| {
        std::fs::read(root.join(name)).is_ok_and(|bytes| Kappa::of(&bytes) == *kappa)
    }) && observed
        .probed
        .iter()
        .all(|(name, found)| std::fs::symlink_metadata(root.join(name)).is_ok() == *found)
        && observed
            .enumerated
            .iter()
            .all(|(name, found)| entries_of(&root.join(name)) == *found)
}

/// Note in every open record what `observed` read beneath `root`, as if it
/// had been read again: a kept result is reported with the reads it was
/// computed from (§23.4). The module listing is not replayed: the caller
/// walks the source roots again, which notes it afresh.
pub(crate) fn replay(root: &Path, observed: &Observed) {
    if OPEN.load(Ordering::SeqCst) == 0 {
        return;
    }
    for (name, kappa) in &observed.read {
        note(&root.join(name), |record, path| {
            record.read.insert(path, *kappa);
        });
    }
    for (name, found) in &observed.probed {
        note(&root.join(name), |record, path| {
            record.probed.insert(path, *found);
        });
    }
    for (name, module) in &observed.modules {
        note(&root.join(name), |record, path| {
            record.modules.insert(path, module.clone());
        });
    }
    for (name, found) in &observed.enumerated {
        note(&root.join(name), |record, path| {
            record.enumerated.insert(path, found.clone());
        });
    }
}
