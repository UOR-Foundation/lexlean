//! Matched micro-measurement of B1 (#603), ordinary mode only.
//! Builds BS-36's measured shape: 3,659 (package, binary) entries over its two
//! packages (3,225 print_at, then 434 print_semantic_module), and times, in
//! one process and interleaved, the qualified per-binary loop (observe for
//! every entry) against observe_all. The binary path is never read in
//! ordinary mode, so a placeholder path is exact.
use repo_conformance::stack_bounds;
use std::path::PathBuf;
use std::time::Instant;

fn main() {
    assert!(stack_bounds::measuring().is_none(), "ordinary mode only");
    let reps: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(5);
    let mut built: Vec<(String, PathBuf)> = Vec::new();
    for n in 0..3225 { built.push(("boot_print_at_std".into(), PathBuf::from(format!("run_{n}")))); }
    for n in 0..434 { built.push(("boot_print_semantic_module_std".into(), PathBuf::from(format!("run_s_{n}")))); }
    println!("{{\"entries\":{},\"reps\":{reps},\"rows\":[", built.len());
    for rep in 0..reps {
        let t = Instant::now();
        for (package, path) in &built {
            stack_bounds::observe(&stack_bounds::subject("bootstrap", package), path);
        }
        let per_binary = t.elapsed().as_secs_f64();
        let t = Instant::now();
        stack_bounds::observe_all("bootstrap", &built);
        let once = t.elapsed().as_secs_f64();
        println!("{}{{\"rep\":{rep},\"per_binary_s\":{per_binary:.4},\"observe_all_s\":{once:.6}}}", if rep > 0 { "," } else { "" });
    }
    println!("]}}");
}
