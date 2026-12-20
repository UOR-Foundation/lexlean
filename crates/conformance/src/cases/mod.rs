//! The conformance case registry (SPEC.md §27.8, §31).
//!
//! Every generated test `conformance_<id>` calls [`run`] with its ID; the
//! dispatch panics for an unwired ID, so a registered capability cannot
//! pass before its case exists.

mod artifacts;
mod authoring;
mod authoring_core;
mod authoring_notation;
mod binder_arm;
mod bootstrap;
mod imperative_core;
mod js_std;
pub(crate) use bootstrap::check_bs07_certificate_budget;
/// The performance of the certified components against their oracles (#277).
pub use bootstrap::perf as bootstrap_perf;
mod calculus;
mod certification;
mod ci_impact;
mod claim_answers;
mod cli_api;
mod collections_model;
mod configuration_lock;
mod declarations;
mod examples;
mod extraction;
pub use extraction::{compare_with_oracle, counter_independence, ne_04_lean_half, oracle_records};
mod gnaf;
mod grammar;
mod helpdesk;
mod kappa_addressing;
mod language_models;
mod latex_pdf;
mod lean_backend;
mod lexical_closure;
mod lexicon;
mod migration;
mod models;
mod normative_source;
mod operational;
mod oracle;
mod packages;
mod performance_corpus;
mod preservation;
mod production;
mod production_export;
mod proofs;
mod reasoning;
mod recursive_argument;
mod repository;
mod runtime;
mod runtime_semantics;
mod rust_backend;
mod rust_heap_syntax;
mod rust_items;
mod rust_lists;
mod rust_loop_ends;
mod rust_loops;
mod rust_machine;
mod rust_memory;
mod rust_prims;
mod rust_refinement;
mod rust_runtime;
pub use rust_runtime::{
    check_golden as check_runtime_transcript, golden_text, parse_golden, GOLDEN_FILE,
};
mod kappa_identity;
mod rust_driver;
mod rust_runtime_text;
mod rust_scaffold;
mod rust_std;
mod rust_support;
mod security;
mod semantic_ir;
mod std_packages;
mod stdlib;
mod stdlib_buffer;
mod stdlib_digest;
mod stdlib_fixed_point;
mod stdlib_identity;
mod stdlib_json;
mod stdlib_json_read;
mod stdlib_map;
mod stdlib_numeral;
mod stdlib_order;
mod stdlib_ordmap;
mod stdlib_sha256;
mod target_machine;
mod tooling;
mod typed_diagnostics;
mod verification;
mod wasi;
mod wide_recursion;

/// The wall time of one case, written to the CI evidence directory when the
/// environment names one (SPEC.md §22.12) and nowhere else. It is written when
/// the case ends, by panic as well, and a failure to write it is dropped.
/// How many of the heaviest bootstrap cases run at once in one process.
/// Each checks its own copy of the whole bootstrap project and then works
/// over the committed corpus. Measured on a 4-processor host with 16 GiB
/// (`MemTotal` 16473776 KiB) under a 13.4 GiB memory limit: BS-07 alone
/// peaks at 4.4 GiB, BS-05 with BS-07 was OOM-killed past 10 GiB, and
/// BS-05..BS-08 together within a minute. The harness runs one thread per
/// processor, so without a bound the processors, not the memory, decide how
/// many overlap. A case waits here before it starts, so its recorded wall
/// time excludes the wait.
///
/// The bound is a planning figure for this process alone, not a guarantee:
/// it reads the host's total memory once per admission and ignores cgroup
/// limits, current pressure, other processes, and the other cases, and where
/// `/proc/meminfo` is unreadable (macOS, Windows, whose lanes already run
/// these cases apart) it admits every case.
///
/// `BS-36`..`BS-40` joined the bound on the same evidence: in #532's own gate,
/// on a 16 GiB runner, the parts' job peaks were `BS-37` 11.0 GiB, `BS-40` 9.5
/// GiB, `BS-36` 8.7 GiB, and `BS-38` and `BS-39` 7.0 GiB each, and the ARM leg,
/// which runs them together, lost its runner while `BS-35`..`BS-38` overlapped.
mod heavy {
    use std::sync::{Condvar, Mutex};

    /// The cases bounded: the four whose lanes split the macOS, Windows, and
    /// Intel hosts, and the five semantic/core print-and-read and math
    /// cases whose own job peaks forced them in too (see below).
    const HEAVY: [&str; 9] = [
        "BS-05", "BS-06", "BS-07", "BS-08", "BS-36", "BS-37", "BS-38", "BS-39", "BS-40",
    ];

    /// The memory one of them is planned for, chosen so a host with less
    /// than 20 GiB, the 16 GiB runners whatever their exact `MemTotal`, runs
    /// one at a time.
    const BUDGET_KIB: u64 = 10 * 1024 * 1024;

    static RUNNING: Mutex<usize> = Mutex::new(0);
    static FREED: Condvar = Condvar::new();

    /// One case per [`BUDGET_KIB`] of the host's memory, at least one;
    /// unbounded where the total is not readable.
    fn capacity() -> usize {
        std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|text| {
                let line = text.lines().find(|line| line.starts_with("MemTotal:"))?;
                line.split_whitespace().nth(1)?.parse::<u64>().ok()
            })
            .map_or(usize::MAX, |total| {
                usize::try_from(total / BUDGET_KIB)
                    .unwrap_or(usize::MAX)
                    .max(1)
            })
    }

    /// Admission of one heavy case, released when dropped, on a panic too.
    pub(super) struct Admitted;

    impl Drop for Admitted {
        fn drop(&mut self) {
            let mut running = RUNNING
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            *running -= 1;
            FREED.notify_one();
        }
    }

    /// Waits until a heavy case may start; other cases start at once.
    pub(super) fn admit(id: &str) -> Option<Admitted> {
        if !HEAVY.contains(&id) {
            return None;
        }
        let limit = capacity();
        let mut running = RUNNING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while *running >= limit {
            running = FREED
                .wait(running)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        *running += 1;
        Some(Admitted)
    }
}

struct Timed {
    id: String,
    started: std::time::Instant,
}

impl Timed {
    fn start(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            started: std::time::Instant::now(),
        }
    }
}

impl Drop for Timed {
    fn drop(&mut self) {
        if let Some(directory) = std::env::var_os(lexlean::verify::operational::TELEMETRY_VARIABLE)
            .filter(|value| !value.is_empty())
        {
            lexlean::verify::telemetry::append(
                std::path::Path::new(&directory),
                "cases-telemetry.jsonl",
                &serde_json::json!({
                    "event": "case",
                    "case": self.id,
                    "wall_ms": u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX),
                    "ok": !std::thread::panicking(),
                }),
            );
        }
    }
}

/// Run the case for one conformance ID.
///
/// # Panics
///
/// Panics when the case's assertion fails, and for an ID with no wired
/// case — an unimplemented registered capability must not pass silently.
pub fn run(id: &str) {
    let _admitted = heavy::admit(id);
    let _timed = Timed::start(id);
    let prefix = id.split('-').next().unwrap_or_default();
    match prefix {
        "RP" => repository::run(id),
        "CF" => configuration_lock::run(id),
        "LX" => lexical_closure::run(id),
        "GL" => lexicon::run(id),
        "GR" => grammar::run(id),
        "SM" => semantic_ir::run(id),
        "DF" => declarations::run(id),
        "PF" => proofs::run(id),
        "LM" => language_models::run(id),
        "LN" => lean_backend::run(id),
        "TX" => latex_pdf::run(id),
        "AR" => artifacts::run(id),
        "VR" => verification::run(id),
        "CL" => cli_api::run(id),
        "SE" => security::run(id),
        "EX" => examples::run(id),
        "PC" => performance_corpus::run(id),
        "PD" => production::run(id),
        "PX" => production_export::run(id),
        "NE" => extraction::run(id),
        "TC" => calculus::run(id),
        "RB" => rust_backend::run(id),
        "GN" => gnaf::run(id),
        "GC" => certification::run(id),
        "SP" => preservation::run(id),
        "OR" => oracle::run(id),
        "MD" => models::run(id),
        "RS" => reasoning::run(id),
        "RT" => runtime::run(id),
        "TL" => tooling::run(id),
        "AU" => authoring::run(id),
        "SL" => stdlib::run(id),
        "KA" => kappa_addressing::run(id),
        "BS" => bootstrap::run(id),
        "PK" => packages::run(id),
        "NS" => normative_source::run(id),
        "IC" => imperative_core::run(id),
        _ => panic!("no conformance case is wired for {id}"),
    }
}
