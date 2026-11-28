"""Profile one conformance case without changing its code.

Runs `<test binary> --exact <case> --nocapture --test-threads=1` and, every
INTERVAL seconds, walks /proc for every descendant of that process. It records:
  - the process tree's total CPU seconds and RSS, and the host's available
    memory, swap use and root-filesystem free space;
  - per process: command, crate name (for rustc), first/last seen, CPU seconds
    and peak RSS;
  - the size of the case's temporary build directories (/tmp/lexlean-*);
  - every line the case prints, with a monotonic timestamp (its own phase
    markers carry `started.elapsed()` too).
Everything is STREAMED to disk as it is observed (samples.jsonl, output.log,
processes.jsonl), so an interrupted run keeps its data; SIGINT/SIGTERM stop
the case's whole process group and still write summary.json.
Lock waits: run alone, the case's HEAVY mutex and memory semaphore are
uncontended; the wait it would see in a lane is the sum of the cases before
it, which comes from the lane's log, not from here.

Usage: python3 -I profile_case.py <test-binary> <case> <outdir> [interval]
Environment is inherited; set the hosted lane's (CARGO_INCREMENTAL=0) first.
"""
import json
import os
import pathlib
import signal
import subprocess
import sys
import threading
import time

TICK = os.sysconf("SC_CLK_TCK")
PAGE = os.sysconf("SC_PAGE_SIZE")


def children_map():
    kids = {}
    for entry in os.listdir("/proc"):
        if not entry.isdigit():
            continue
        try:
            with open(f"/proc/{entry}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
            kids.setdefault(int(fields[1]), []).append(int(entry))
        except OSError:
            pass
    return kids


def proc_info(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            raw = f.read()
        comm = raw[raw.index("(") + 1: raw.rindex(")")]
        fields = raw.rsplit(")", 1)[1].split()
        cpu = (int(fields[11]) + int(fields[12])) / TICK
        rss = int(fields[21]) * PAGE
        with open(f"/proc/{pid}/cmdline", "rb") as f:
            argv = f.read().split(b"\0")
        crate = None
        if b"--crate-name" in argv:
            i = argv.index(b"--crate-name")
            crate = argv[i + 1].decode(errors="replace") if i + 1 < len(argv) else None
        return comm, cpu, rss, crate
    except (OSError, ValueError, IndexError):
        return None


def tree(root):
    kids, out, stack = children_map(), [], [root]
    while stack:
        pid = stack.pop()
        out.append(pid)
        stack.extend(kids.get(pid, []))
    return out


def host():
    info = {}
    with open("/proc/meminfo") as f:
        for line in f:
            k, v = line.split(":", 1)
            info[k] = int(v.split()[0])
    st = os.statvfs("/")
    return {"mem_avail_kib": info.get("MemAvailable"), "swap_used_kib": info.get("SwapTotal", 0) - info.get("SwapFree", 0),
            "disk_free_bytes": st.f_bavail * st.f_frsize}


def tmp_bytes():
    total = 0
    for d in pathlib.Path("/tmp").glob("lexlean-*"):
        for root, _, files in os.walk(d):
            for name in files:
                try:
                    total += os.lstat(os.path.join(root, name)).st_blocks * 512
                except OSError:
                    pass
    return total


def main():
    binary, case, out = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
    interval = float(sys.argv[4]) if len(sys.argv) > 4 else 0.5
    out.mkdir(parents=True, exist_ok=True)
    (out / "env.json").write_text(json.dumps({k: v for k, v in os.environ.items()
                                              if k.startswith(("CARGO", "RUST", "LEXLEAN")) or k == "HOME"}, indent=1))
    t0 = time.monotonic()
    wall0 = time.time()
    proc = subprocess.Popen([binary, "--exact", case, "--nocapture", "--test-threads=1"],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1,
                            start_new_session=True)
    stop = {"signal": None}

    def on_signal(signum, _frame):
        stop["signal"] = signum
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass

    signal.signal(signal.SIGINT, on_signal)
    signal.signal(signal.SIGTERM, on_signal)
    log = open(out / "output.log", "w", buffering=1)

    def reader():
        for line in proc.stdout:
            log.write(f"{time.monotonic() - t0:10.3f} {line.rstrip(chr(10))}\n")

    th = threading.Thread(target=reader, daemon=True)
    th.start()
    samples = open(out / "samples.jsonl", "w", buffering=1)
    finished = open(out / "processes.jsonl", "w", buffering=1)
    procs, last_tmp, tick = {}, 0, 0
    peak = {"rss": 0, "tmp": 0, "min_avail_kib": None, "max_swap_kib": 0, "min_disk_free": None}
    while proc.poll() is None:
        now = round(time.monotonic() - t0, 3)
        cpu_total = rss_total = 0
        live, seen = {}, set()
        for pid in tree(proc.pid):
            info = proc_info(pid)
            if not info:
                continue
            comm, cpu, rss, crate = info
            cpu_total += cpu
            rss_total += rss
            key = (pid, comm)
            seen.add(key)
            p = procs.setdefault(key, {"pid": pid, "comm": comm, "crate": crate, "first": now, "cpu": 0.0, "peak_rss": 0})
            p["last"], p["cpu"], p["peak_rss"] = now, cpu, max(p["peak_rss"], rss)
            p["crate"] = p["crate"] or crate
            live[comm] = live.get(comm, 0) + 1
        for key in [k for k in procs if k not in seen]:
            finished.write(json.dumps(procs.pop(key)) + "\n")
        if tick % max(1, int(10 / interval)) == 0:
            last_tmp = tmp_bytes()
        h = host()
        samples.write(json.dumps({"t": now, "cpu": round(cpu_total, 2), "rss": rss_total, "live": live,
                                  "tmp": last_tmp, **h}) + "\n")
        peak["rss"] = max(peak["rss"], rss_total)
        peak["tmp"] = max(peak["tmp"], last_tmp)
        peak["max_swap_kib"] = max(peak["max_swap_kib"], h["swap_used_kib"])
        peak["min_avail_kib"] = h["mem_avail_kib"] if peak["min_avail_kib"] is None else min(peak["min_avail_kib"], h["mem_avail_kib"])
        peak["min_disk_free"] = h["disk_free_bytes"] if peak["min_disk_free"] is None else min(peak["min_disk_free"], h["disk_free_bytes"])
        tick += 1
        time.sleep(interval)
    th.join(timeout=10)
    for p in procs.values():
        finished.write(json.dumps(p) + "\n")
    summary = {"case": case, "exit": proc.returncode, "stopped_by_signal": stop["signal"],
               "wall": round(time.monotonic() - t0, 3), "started_unix": round(wall0, 3),
               "peak_tree_rss": peak["rss"], "peak_tmp_bytes": peak["tmp"], "min_mem_avail_kib": peak["min_avail_kib"],
               "max_swap_used_kib": peak["max_swap_kib"], "min_disk_free_bytes": peak["min_disk_free"], "samples": tick}
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
