"""Controlled build experiment on a fixed subset of BS-36's generated workspace.

The workspace (p/ packages, h/ harnesses, Cargo.toml) is a byte-exact
hardlinked snapshot of what rustc_differential wrote at c9e05139. This builds
a fixed, evenly spaced subset of harnesses (every k-th, plus both packages)
from a clean target directory, with the same environment cargo_in() gives
the case (RUST_MIN_STACK=64 MiB, RUSTFLAGS removed, CARGO_INCREMENTAL=0 as
in the hosted lane), and varies ONE factor per variant:
  jobs=N        cargo --jobs N (the case hard-codes 2)
Measured: wall (monotonic), children's user+sys CPU, peak RSS of the largest
child (getrusage), peak concurrent rustc, and the target directory's size.
Then it RUNS every built harness serially and checks each exits 0, so a
variant that builds but does not run is not counted as equivalent.

Usage: python3 -I exp_build.py <snapshot> <outdir> <every-k> <jobs> <rep>
"""
import json
import os
import pathlib
import resource
import shutil
import subprocess
import sys
import threading
import time


def main():
    snap, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    every, jobs, rep = int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
    harnesses = sorted((p.name for p in (snap / "h").iterdir()), key=lambda n: (n.rsplit("_", 1)[0], int(n.rsplit("_", 1)[1])))
    chosen = harnesses[::every]
    work = out / f"ws-k{every}-j{jobs}-r{rep}"
    if work.exists():
        shutil.rmtree(work)
    (work / "h").mkdir(parents=True)
    os.symlink(snap / "p", work / "p")
    for name in chosen:
        os.symlink(snap / "h" / name, work / "h" / name)
    members = [f'"p/{p.name}"' for p in sorted((snap / "p").iterdir())] + [f'"h/{n}"' for n in chosen]
    (work / "Cargo.toml").write_text('[workspace]\nresolver = "2"\nmembers = [' + ", ".join(members)
                                     + ']\n\n[profile.dev]\ndebug = "line-tables-only"\n')
    env = {k: v for k, v in os.environ.items() if k not in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS")}
    env.update(CARGO_TARGET_DIR=str(work / "target"), RUST_MIN_STACK="67108864", CARGO_INCREMENTAL="0")
    peak = {"rustc": 0}
    done = threading.Event()

    def watch():
        while not done.is_set():
            n = 0
            for pid in os.listdir("/proc"):
                if pid.isdigit():
                    try:
                        with open(f"/proc/{pid}/comm") as f:
                            n += f.read().strip() == "rustc"
                    except OSError:
                        pass
            peak["rustc"] = max(peak["rustc"], n)
            time.sleep(0.5)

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
    result = {"every": every, "harnesses": len(chosen), "jobs": jobs, "rep": rep, "build_exit": build.returncode,
              "build_wall_s": round(wall, 2),
              "build_cpu_s": round((after.ru_utime - before.ru_utime) + (after.ru_stime - before.ru_stime), 2),
              "peak_child_rss_mib": round(after.ru_maxrss / 1024, 1), "peak_rustc": peak["rustc"],
              "stderr_tail": build.stderr[-400:]}
    if build.returncode == 0:
        t1 = time.monotonic()
        failures = 0
        for name in chosen:
            ran = subprocess.run([str(work / "target" / "debug" / name)], capture_output=True)
            failures += ran.returncode != 0
        result["exec_wall_s"] = round(time.monotonic() - t1, 2)
        result["exec_failures"] = failures
        result["target_bytes"] = sum(f.stat().st_blocks * 512 for f in (work / "target").rglob("*") if f.is_file() and not f.is_symlink())
    shutil.rmtree(work / "target", ignore_errors=True)
    print(json.dumps(result))


if __name__ == "__main__":
    main()
