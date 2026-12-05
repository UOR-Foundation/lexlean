//! What a kept process keeps of `production run` (§23.4, §24.7): the
//! lowered program of a root, and the bytes a program returned for its
//! arguments.
//!
//! Both are kept under names that determine them. A lowered program is a
//! function of the checked project's semantic identity, the root, and the
//! limits it was lowered under. The bytes a run returns, and the steps it
//! charges, are a function of the lowered program and the arguments: the
//! reference interpreter reads nothing else (§17.14). So a kept value is
//! the value a new process computes, and an answer does not depend on what
//! was asked before it. A refused run is never kept.
//!
//! The bytes are kept under the label of the lowered program, not of the
//! project: an edit that leaves the root's program as it was keeps every
//! run of it.

use std::rc::Rc;

use crate::artifact::content_id::Kappa;
use crate::config::Limits;
use crate::error::LexLeanError;
use crate::production::lower::Lowered;

/// How many lowered programs are kept: the most recent ones.
pub const KEPT_PROGRAMS: usize = 2;

/// The most bytes of runs kept, counting each run's arguments, its result
/// and [`RUN_OVERHEAD`]: the least recently used runs are dropped first, and
/// a run that alone exceeds the bound is not kept.
pub const KEPT_RUN_BYTES: usize = 16 << 20;

/// What a kept run is counted as costing beside its arguments and result.
pub const RUN_OVERHEAD: usize = 96;

/// A lowered root with the label of its program.
pub(crate) struct KeptProgram {
    pub(crate) lowered: Lowered,
    /// The κ-label of the program's canonical bytes.
    pub(crate) kappa: Kappa,
}

struct ProgramEntry {
    semantic_id: Kappa,
    root: String,
    limits: Limits,
    program: Rc<KeptProgram>,
}

struct RunEntry {
    program: Kappa,
    arguments: Vec<Vec<u8>>,
    bytes: Vec<u8>,
    steps: u64,
}

impl RunEntry {
    fn weight(&self) -> usize {
        weight(&self.arguments, &self.bytes)
    }
}

fn weight(arguments: &[Vec<u8>], bytes: &[u8]) -> usize {
    RUN_OVERHEAD + bytes.len() + arguments.iter().map(Vec::len).sum::<usize>()
}

#[derive(Default)]
struct Kept {
    /// The most recently used last.
    programs: Vec<ProgramEntry>,
    /// The most recently used last.
    runs: Vec<RunEntry>,
    run_bytes: usize,
}

/// What this thread has done since it started: for `timing` and for tests,
/// never for an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Roots lowered.
    pub lowered: u64,
    /// Programs interpreted.
    pub interpreted: u64,
}

std::thread_local! {
    static KEPT: std::cell::RefCell<Kept> = std::cell::RefCell::new(Kept::default());
    static COUNTS: std::cell::Cell<Counts> = const {
        std::cell::Cell::new(Counts { lowered: 0, interpreted: 0 })
    };
}

/// What this thread has lowered and interpreted so far.
#[must_use]
pub fn counts() -> Counts {
    COUNTS.with(std::cell::Cell::get)
}

/// Forget everything kept on this thread.
pub fn forget() {
    KEPT.with(|kept| *kept.borrow_mut() = Kept::default());
}

/// The lowered program of `root` in the project whose semantic identity is
/// `semantic_id`: the kept one, or the one `lower` makes, which is then kept.
pub(crate) fn program(
    semantic_id: Kappa,
    root: &str,
    limits: &Limits,
    lower: impl FnOnce() -> Result<Lowered, LexLeanError>,
) -> Result<Rc<KeptProgram>, LexLeanError> {
    let found = KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        let at = kept.programs.iter().position(|entry| {
            entry.semantic_id == semantic_id && entry.root == root && entry.limits == *limits
        })?;
        let entry = kept.programs.remove(at);
        let program = Rc::clone(&entry.program);
        kept.programs.push(entry);
        Some(program)
    });
    if let Some(program) = found {
        return Ok(program);
    }
    let lowered = lower()?;
    COUNTS.with(|counts| {
        let mut now = counts.get();
        now.lowered += 1;
        counts.set(now);
    });
    let kappa = Kappa::of(&lowered.program.to_file_bytes());
    let program = Rc::new(KeptProgram { lowered, kappa });
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        kept.programs.push(ProgramEntry {
            semantic_id,
            root: root.to_owned(),
            limits: *limits,
            program: Rc::clone(&program),
        });
        if kept.programs.len() > KEPT_PROGRAMS {
            kept.programs.remove(0);
        }
    });
    Ok(program)
}

/// The bytes and steps kept for a run of `program` on `arguments`.
pub(crate) fn ran(program: &Kappa, arguments: &[Vec<u8>]) -> Option<(Vec<u8>, u64)> {
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        let at = kept
            .runs
            .iter()
            .position(|entry| entry.program == *program && entry.arguments == arguments)?;
        let entry = kept.runs.remove(at);
        let found = (entry.bytes.clone(), entry.steps);
        kept.runs.push(entry);
        Some(found)
    })
}

/// Count one interpretation.
pub(crate) fn interpreted() {
    COUNTS.with(|counts| {
        let mut now = counts.get();
        now.interpreted += 1;
        counts.set(now);
    });
}

/// Keep what a run of `program` on `arguments` returned.
pub(crate) fn keep(program: &Kappa, arguments: &[Vec<u8>], bytes: &[u8], steps: u64) {
    keep_within(program, arguments, bytes, steps, KEPT_RUN_BYTES);
}

fn keep_within(program: &Kappa, arguments: &[Vec<u8>], bytes: &[u8], steps: u64, bound: usize) {
    let cost = weight(arguments, bytes);
    if cost > bound {
        return;
    }
    KEPT.with(|kept| {
        let mut kept = kept.borrow_mut();
        if let Some(at) = kept
            .runs
            .iter()
            .position(|entry| entry.program == *program && entry.arguments == arguments)
        {
            let old = kept.runs.remove(at);
            kept.run_bytes -= old.weight();
        }
        while kept.run_bytes + cost > bound && !kept.runs.is_empty() {
            let old = kept.runs.remove(0);
            kept.run_bytes -= old.weight();
        }
        kept.run_bytes += cost;
        kept.runs.push(RunEntry {
            program: *program,
            arguments: arguments.to_vec(),
            bytes: bytes.to_vec(),
            steps,
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(text: &str) -> Kappa {
        Kappa::of(text.as_bytes())
    }

    #[test]
    fn a_kept_run_is_found_by_its_program_and_arguments_only() {
        forget();
        let arguments = vec![b"image/svg+xml".to_vec(), vec![1, 2, 3]];
        keep(&label("p"), &arguments, b"body", 7);
        assert_eq!(ran(&label("p"), &arguments), Some((b"body".to_vec(), 7)));
        assert_eq!(ran(&label("q"), &arguments), None);
        assert_eq!(ran(&label("p"), &arguments[..1]), None);
        assert_eq!(
            ran(&label("p"), &[arguments[1].clone(), arguments[0].clone()]),
            None
        );
        forget();
        assert_eq!(ran(&label("p"), &arguments), None);
    }

    #[test]
    fn the_least_recently_used_runs_leave_first_and_the_bound_holds() {
        forget();
        let bound = 3 * (RUN_OVERHEAD + 10);
        let run = |name: u8| vec![vec![name]];
        for name in 0..3u8 {
            keep_within(&label("p"), &run(name), &[name; 9], 1, bound);
        }
        // Use 0, so 1 is the least recently used.
        assert!(ran(&label("p"), &run(0)).is_some());
        keep_within(&label("p"), &run(3), &[3; 9], 1, bound);
        assert!(ran(&label("p"), &run(1)).is_none());
        for name in [0u8, 2, 3] {
            assert_eq!(ran(&label("p"), &run(name)), Some((vec![name; 9], 1)));
        }
        KEPT.with(|kept| {
            let kept = kept.borrow();
            assert_eq!(kept.run_bytes, bound);
            assert_eq!(
                kept.run_bytes,
                kept.runs.iter().map(RunEntry::weight).sum::<usize>()
            );
        });
        // A run that alone exceeds the bound is not kept and drops nothing.
        keep_within(&label("p"), &run(9), &vec![9; bound], 1, bound);
        assert!(ran(&label("p"), &run(9)).is_none());
        assert!(ran(&label("p"), &run(0)).is_some());
        // Keeping a run again replaces it and counts it once.
        keep_within(&label("p"), &run(0), &[0; 9], 1, bound);
        KEPT.with(|kept| assert_eq!(kept.borrow().run_bytes, bound));
        forget();
    }
}
