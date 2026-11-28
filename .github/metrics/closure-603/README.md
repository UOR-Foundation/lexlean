# closure-603: DOD-8/9/10 closure evidence (advisory)

Evidence package for #603's DOD-8, DOD-9 and DOD-10. It is advisory only: no workflow authority, no production change, no hosted run.

| Path | Contents |
| --- | --- |
| `CASE-STUDY.md` | The case study and the criterion-by-criterion closure table |
| `CI-GUARD-LESSONS.md` | Anonymized transferable lessons (draft, not posted) |
| `before/` | 128-run BEFORE reconstruction: fetch index, per-run ledger, compact per-job extract (4,389 rows) |
| `lifecycle-624/` | #624 full hosted lifecycle: 41 runs, ledger, compact per-job extract (556 rows) |
| `dod8/` | Batching replay at f = 0, 0.12, 0.36, and break-even failure rates |
| `dod9/` | External evidence challenge and its source register (see its scope disclosure) |
| `replay/` | Outputs of the six committed replay scripts run standalone |
| `tools/` | `fetch_before.py`, `analyze_before.py`, `batch_replay.py` |
| `raw-page-sha256.json` | SHA-256 of every raw provider page read (305), which are not committed |
