"""Matched build/run experiments on a fixed subset of BS-36's generated harnesses.

Source: a byte-exact hardlinked snapshot of the workspace rustc_differential
wrote at c9e05139 (p/ packages unchanged; h/run_<pkg>_<n>/src/main.rs as
generated). One factor varies per variant; everything else is the case's
own cargo environment (RUST_MIN_STACK 64 MiB, RUSTFLAGS removed,
CARGO_INCREMENTAL=0 as in the hosted lane, --offline --workspace, --jobs J).

Variants:
  base        the generated harnesses, one binary per chunk (the case today)
  group:G     G consecutive chunks of one package per binary. Each original
              chunk is kept verbatim as its own module (`mod c<i>`) with its
              own harness functions; main() takes an explicit chunk selector
              (argv[1]) and runs ONLY that chunk, on the same 64 MiB thread
              (LEXLEAN_HARNESS_STACK honoured), printing the same outcome and
              `work` lines. Every original chunk is executed in its own fresh
              process. Unknown selectors exit 2; a panic exits 101.
  debug:none  base, with [profile.dev] debug = "none" instead of
              "line-tables-only"

Equivalence: every chunk's stdout (and exit status) under a variant must be
byte-identical to the same chunk's stdout under base, measured in this run;
the oracle comparison itself is the case's and is unchanged by construction
(identical bytes).

Usage: python3 -I exp_group.py <snapshot> <outdir> <variant> <rep> <jobs> <pkg>:<first>-<last> [...]
"""
import hashlib
import json
import os
import pathlib
import resource
import shutil
import subprocess
import sys
import threading
import time

HEAD = ["#![forbid(unsafe_code)]", "#[allow(unused_imports)]", "use core::cmp::Ordering;"]


def chunk_body(src, pkg):
    """The generated chunk source without its crate attributes, imports and main."""
    lines = src.split("\n")
    assert lines[:3] == HEAD and lines[3] == f"use {pkg}::*;", lines[:4]
    body = "\n".join(lines[4:])
    i = body.index("\nfn main() {")
    return body[:i]


def grouped_source(pkg, sources):
    out = [HEAD[0], f"use {pkg} as _;", ""]
    for n, src in enumerate(sources):
        out += [f"mod c{n} {{", "    #[allow(unused_imports)]", "    use core::cmp::Ordering;", f"    use {pkg}::*;",
                chunk_body(src, pkg), "    pub fn entry() {", "        harness_runs();", "    }", "}", ""]
    arms = "\n".join(f"        Some({n}) => c{n}::entry," for n in range(len(sources)))
    out.append(f"""fn main() {{
    let chunk: Option<usize> = std::env::args().nth(1).and_then(|a| a.parse().ok());
    let entry: fn() = match chunk {{
{arms}
        _ => {{
            eprintln!("no such chunk: {{:?}}", std::env::args().nth(1));
            std::process::exit(2);
        }}
    }};
    let stack = std::env::var("LEXLEAN_HARNESS_STACK").ok().and_then(|bytes| bytes.parse().ok()).unwrap_or(67108864);
    let runner = std::thread::Builder::new().stack_size(stack).spawn(entry).expect("the harness thread starts");
    if runner.join().is_err() {{
        std::process::exit(101);
    }}
}}
""")
    return "\n".join(out)


def main():
    snap, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    variant, rep, jobs = sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
    ranges = []
    for spec in sys.argv[6:]:
        pkg, span = spec.split(":")
        a, b = (int(x) for x in span.split("-"))
        ranges.append((pkg, list(range(a, b + 1))))
    work = out / f"ws-{variant.replace(':', '')}-r{rep}"
    if work.exists():
        shutil.rmtree(work)
    (work / "h").mkdir(parents=True)
    os.symlink(snap / "p", work / "p")
    members = [f'"p/{p.name}"' for p in sorted((snap / "p").iterdir())]
    runs = []  # (chunk id, argv)
    group = int(variant.split(":")[1]) if variant.startswith("group:") else 1
    for pkg, numbers in ranges:
        if group == 1:
            for n in numbers:
                name = f"run_{pkg}_{n}"
                os.symlink(snap / "h" / name, work / "h" / name)
                members.append(f'"h/{name}"')
                runs.append((f"{pkg}_{n}", [name]))
        else:
            for g in range(0, len(numbers), group):
                part = numbers[g:g + group]
                name = f"grp_{pkg}_{part[0]}_{part[-1]}"
                d = work / "h" / name
                (d / "src").mkdir(parents=True)
                (d / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n'
                                              f'[dependencies]\n{pkg} = {{ path = "../../p/{pkg}" }}\n')
                sources = [(snap / "h" / f"run_{pkg}_{n}" / "src" / "main.rs").read_text() for n in part]
                (d / "src" / "main.rs").write_text(grouped_source(pkg, sources))
                members.append(f'"h/{name}"')
                for i, n in enumerate(part):
                    runs.append((f"{pkg}_{n}", [name, str(i)]))
    debug = "none" if variant == "debug:none" else '"line-tables-only"'
    debug = '"none"' if variant == "debug:none" else debug
    (work / "Cargo.toml").write_text('[workspace]\nresolver = "2"\nmembers = [' + ", ".join(members)
                                     + f']\n\n[profile.dev]\ndebug = {debug}\n')
    env = {k: v for k, v in os.environ.items() if k not in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS")}
    env.update(CARGO_TARGET_DIR=str(work / "target"), RUST_MIN_STACK="67108864", CARGO_INCREMENTAL="0")
    peak = {"rustc": 0, "rss": 0, "swap_kib": 0, "min_avail_kib": None}
    done = threading.Event()

    def watch():
        while not done.is_set():
            n, rss = 0, 0
            for pid in os.listdir("/proc"):
                if pid.isdigit():
                    try:
                        with open(f"/proc/{pid}/comm") as f:
                            if f.read().strip() == "rustc":
                                n += 1
                                with open(f"/proc/{pid}/statm") as g:
                                    rss = max(rss, int(g.read().split()[1]) * 4096)
                    except OSError:
                        pass
            mem = {}
            with open("/proc/meminfo") as f:
                for line in f:
                    k, v = line.split(":")
                    mem[k] = int(v.split()[0])
            peak["rustc"] = max(peak["rustc"], n)
            peak["rss"] = max(peak["rss"], rss)
            peak["swap_kib"] = max(peak["swap_kib"], mem["SwapTotal"] - mem["SwapFree"])
            a = mem["MemAvailable"]
            peak["min_avail_kib"] = a if peak["min_avail_kib"] is None else min(peak["min_avail_kib"], a)
            time.sleep(0.25)

    th = threading.Thread(target=watch, daemon=True)
    th.start()
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    t0 = time.monotonic()
    build = subprocess.run(["cargo", "build", "--offline", "--workspace", "--quiet", "--jobs", str(jobs)],
                           cwd=work, env=env, capture_output=True, text=True)
    wall = time.monotonic() - t0
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    done.set()
    th.join()
    res = {"variant": variant, "rep": rep, "jobs": jobs, "chunks": len(runs), "binaries": len(members) - 2,
           "build_exit": build.returncode, "build_wall_s": round(wall, 2),
           "build_cpu_s": round(after.ru_utime - before.ru_utime + after.ru_stime - before.ru_stime, 2),
           "peak_rustc_rss_mib": round(peak["rss"] / 2**20, 1), "peak_rustc": peak["rustc"],
           "max_swap_mib": round(peak["swap_kib"] / 1024, 1), "min_avail_gib": round(peak["min_avail_kib"] / 2**20, 2),
           "stderr_tail": build.stderr[-600:]}
    if build.returncode == 0:
        res["target_bytes"] = sum(f.stat().st_blocks * 512 for f in (work / "target").rglob("*") if f.is_file() and not f.is_symlink())
        outputs = {}
        t1 = time.monotonic()
        for chunk, argv in runs:
            ran = subprocess.run([str(work / "target" / "debug" / argv[0])] + argv[1:], capture_output=True)
            outputs[chunk] = {"exit": ran.returncode, "stdout_sha256": hashlib.sha256(ran.stdout).hexdigest()}
        res["exec_wall_s"] = round(time.monotonic() - t1, 2)
        res["exec_nonzero"] = sum(1 for o in outputs.values() if o["exit"] != 0)
        if group > 1:
            # Negative controls: a grouped binary must refuse a missing or
            # out-of-range selector (exit 2) rather than run some chunk.
            bad = 0
            for name in sorted({argv[0] for _, argv in runs}):
                path = str(work / "target" / "debug" / name)
                for args in ([], ["999999"], ["x"]):
                    ran = subprocess.run([path] + args, capture_output=True)
                    bad += ran.returncode != 2 or ran.stdout != b""
            res["selector_refusal_failures"] = bad
        (out / f"outputs-{variant.replace(':', '')}-r{rep}.json").write_text(json.dumps(outputs, indent=0, sort_keys=True))
    shutil.rmtree(work / "target", ignore_errors=True)
    print(json.dumps(res))


if __name__ == "__main__":
    main()
