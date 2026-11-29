# BS-39 end to end on the #644 candidate `7d07186a`

- **Run:** `profile_case.py`, with the same environment and gating as `bs39-run2`: `HOME` set to an empty directory, so Lean is hidden and the case stops at the same §8.3 gate. Test binary rebuilt from `7d07186a`; host has 4 cores.
- **Outputs:** the 62 printed lines equal `bs39-run2`'s line for line, after timings, PIDs and temporary paths are normalized. The only differences are backtrace path prefixes, which come from the working directory. The plants detected and the failure point are the same.

| Window | Baseline `bs39-run2` (`c9e05139`) | Candidate (`7d07186a`) |
| --- | --- | --- |
| Whole case | 1,550.2 s | **1,259.2 s** (−18.8%) |
| Harness build (first to last rustc) | 731.1 s | 776.7 s (noise; B4 does not touch the build) |
| Harness execution (first to last binary) | 488.6 s | **132.9 s** (−72.8%) |
| Minimum available memory / peak swap | 8.69 GiB / 0 | 7.72 GiB / 0 |

This is **diagnostic profiling, not qualification**. One repetition on one non-native host. Qualification remains `just vv` plus the owner-authorized Ready gate on every native host (#637 CI-11).
