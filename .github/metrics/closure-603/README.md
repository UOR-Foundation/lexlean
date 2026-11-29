# closure-603: DOD-8/9/10 closure evidence (advisory)

Evidence package for #603's DOD-8, DOD-9 and DOD-10. It is advisory only: no workflow authority, no production change, no hosted run. DOD-8, DOD-9 and DOD-10 stay open.

| Path | Contents |
| --- | --- |
| `CASE-STUDY.md` | The case study and the criterion-by-criterion closure table |
| `CI-GUARD-LESSONS.md` | Anonymized transferable lessons (draft, not posted) |
| `UPSTREAM-TRANSFER.md` | The consolidated, anonymized upstream transfer (lessons, requirements and scenarios), checked by `tools/check_anonymized.py` |
| `CI-GUARD-REQUIREMENTS.md` | Repository-agnostic functional requirements and acceptance scenarios (draft, not posted) |
| `before/` | 128-run BEFORE reconstruction: fetch index, per-run ledger, compact per-job extract (4,389 rows), pinned `expected.json`, and `baselines.json` (frozen beside corrected) |
| `lifecycle-624/` | #624 full hosted lifecycle: 41 runs, ledger, fetch index, compact per-job extract (556 rows), pinned `expected.json` |
| `dod8/` | Batching replay (f = 0, 0.12, 0.36, break-even), the matched model output `batch-model-v3.json` (its speculation withdrawn), `batch-model-v4.json` (speculation with elapsed-time overlap), `batch-model-v2.json` (kept, superseded), and `RESEARCH.md` |
| `dod9/` | External evidence challenge, its source register with admissibility, and `CLAIM-REGISTER.md` |
| `replay/` | Outputs of the six committed replay scripts run standalone, plus the fail-closed replay and self-test outputs |
| `tools/` | `fetch_before.py`, `analyze_before.py` (superseded), `batch_replay.py`, `batch_model_v2.py` (superseded), `batch_model_v3.py`, `batch_model_v4.py`, `replay_compact.py` |
| `dod9/concurrency.json` | Historical runner concurrency of the BEFORE executions (`tools/concurrency.py`) |
| `dod10/temporal-scope.json` | Premerge and post-merge split of the BEFORE exact-final-head allocation, and the four scopes (`tools/temporal_scope.py`) |
| `charts/` | The case study's six figures (SVG) and every plotted value (`data.json`) |
| `CLOSURE-PACKETS.md` | Recommended dispositions per criterion and the #637 handoff |
| `dod10/AFTER-COLLECTION.md` | DOD-10b cohort collection procedure, cadence and the latest preflight receipt |
| `profile/` | BS-36 local phase profile receipts (run 2), the profiling tools, and the overlap log |
| `raw-page-sha256.json` | SHA-256 of every raw provider page read (305), which are not committed |

## Fail-closed replay (offline, Python stdlib)

Run from `.github/metrics/closure-603`:

```
python3 -I tools/replay_compact.py replay before/jobs.jsonl before/fetch-index.json ../ci-before-pr50-runs.json --expect before/expected.json
python3 -I tools/replay_compact.py --self-test before/jobs.jsonl before/fetch-index.json ../ci-before-pr50-runs.json
python3 -I tools/replay_compact.py replay lifecycle-624/jobs.jsonl lifecycle-624/fetch-index.json lifecycle-624/runs.json --expect lifecycle-624/expected.json
python3 -I tools/replay_compact.py --self-test lifecycle-624/jobs.jsonl lifecycle-624/fetch-index.json lifecycle-624/runs.json
python3 -I tools/batch_model_v3.py ../ci-batching-sensitivity-dod8-20261124.json 400   # exits 1 if a control fails
python3 -I tools/batch_model_v4.py ../ci-batching-sensitivity-dod8-20261124.json before/jobs.jsonl 400   # pinned inputs; exits 1 if a control fails
python3 -I tools/temporal_scope.py ../ci-before-pr50-runs.json before/jobs.jsonl   # pinned inputs; 12 controls
python3 -I tools/concurrency.py before/jobs.jsonl   # pinned input
python3 -I tools/make_charts.py   # renders charts/*.svg and charts/data.json from the receipts above
```

Every command exits 0, and each output matches the committed file in `replay/` or `dod8/` (the replay outputs as JSON; the self-tests and model byte for byte). `--expect` also binds the SHA-256 of each input file.
