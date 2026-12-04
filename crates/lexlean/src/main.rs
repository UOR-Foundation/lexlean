//! The `lexlean` executable (SPEC.md §23).

#![forbid(unsafe_code)]

#[cfg(not(target_os = "wasi"))]
fn main() {
    // Not a plain `std::process::exit`: an interrupt that is ending the
    // children ends the process by the signal, and this exit waits for it
    // (§17.17).
    lexlean::verify::lifeline::exit_at_end(lexlean::cli::main_entry());
}

/// On WASI `main` returns its exit code instead of calling `proc_exit`: a
/// host that keeps the instance calls the export `__main_void` once for each
/// request of `serve`, and a call that returns leaves the instance's stack
/// as it found it (SPEC.md §8.3, §23.4). `_start` still ends a run with the
/// code, as WASI defines.
#[cfg(target_os = "wasi")]
fn main() -> std::process::ExitCode {
    let code = lexlean::cli::main_entry();
    std::process::ExitCode::from(u8::try_from(code).unwrap_or(1))
}
