# Run one command under a time limit and a free-memory floor, printing free memory as it goes.
# Usage: watched.py <seconds> <floor GB> <start GB> <folder> <out> <err> <command...>
# Exit: 0 the command ended by itself; 3 stopped for memory; 4 stopped at the time limit; 5 not started for lack of memory.
import ctypes, subprocess, sys, time
class M(ctypes.Structure): _fields_ = [("n", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [(k, ctypes.c_ulonglong) for k in ("tp", "ap", "tpf", "apf", "tv", "av", "ae")]
def free():
    m = M(); m.n = ctypes.sizeof(M); ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m)); return m.ap / 2**30, m.apf / 2**30
# Measuring only: a Windows job object with no limit set adds up the memory of the program and everything it starts.
K = ctypes.WinDLL("kernel32", use_last_error=True); K.CreateJobObjectW.restype = ctypes.c_void_p
K.AssignProcessToJobObject.argtypes = [ctypes.c_void_p, ctypes.c_void_p]; K.QueryInformationJobObject.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p, ctypes.c_ulong, ctypes.c_void_p]
def peak(job):
    b = (ctypes.c_ulonglong * 18)()   # JOBOBJECT_EXTENDED_LIMIT_INFORMATION on 64-bit Windows, 144 bytes; PeakJobMemoryUsed is the last field
    return f"{b[17] / 2**30:.1f} GB" if K.QueryInformationJobObject(job, 9, b, 144, None) else "not measured"
limit, floor, start = map(float, sys.argv[1:4]); cwd, out, err, cmd = sys.argv[4], sys.argv[5], sys.argv[6], sys.argv[7:]
f = free()
if f[0] < start: print(f"NOT STARTED: {f[0]:.1f} GB free, {start:.0f} needed"); sys.exit(5)
t0 = time.time(); low = f[0]; said = t0; code = 0
print(f"start: {f[0]:.1f} GB free, {f[1]:.1f} GB commit left, limit {limit:.0f} s, floor {floor:.0f} GB", flush=True)
with open(out, "wb") as o, open(err, "wb") as e:
    p = subprocess.Popen(cmd, cwd=cwd, stdout=o, stderr=e, stdin=subprocess.DEVNULL)
    job = K.CreateJobObjectW(None, None); joined = bool(job) and bool(K.AssignProcessToJobObject(job, int(p._handle)))
    while p.poll() is None:
        time.sleep(1); f = free(); low = min(low, f[0]); now = time.time()
        if now - said >= 30: print(f"  {now - t0:.0f} s: {f[0]:.1f} GB free", flush=True); said = now
        if f[0] < floor: code = 3
        elif now - t0 > limit: code = 4
        if code:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True); p.wait()   # only the program started here and its children
            print("STOPPED: " + (f"free memory fell to {f[0]:.1f} GB" if code == 3 else f"still running after {limit:.0f} s")); break
print(f"end: {time.time() - t0:.0f} s, lowest free memory {low:.1f} GB, peak memory reserved by the program and all it started {peak(job) if joined else 'not measured'}, exit {p.returncode}"); sys.exit(code)
