import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from acquire_jobs import capture, REPO
from job_pages import Hold

HEAD = 'a' * 40


def provider(plant=None):
    meta = dict(id=42, head_sha=HEAD, run_attempt=2, status='completed', conclusion='success',
                updated_at='2026-11-28T00:00:00Z', event='pull_request', workflow_id=5,
                repository={'full_name': REPO})
    rows = [dict(id=n, run_id=42, run_attempt=1 if n <= 30 else 2, head_sha=HEAD,
                 status='completed', conclusion='success', name=str(n)) for n in range(1, 65)]
    calls = []

    def read(path):
        calls.append(path)
        if '?' not in path:
            data = dict(meta)
            if plant == 'live':
                data['status'] = 'in_progress'
            if plant == 'metadata' and len(calls) > 1:
                data['run_attempt'] = 3
        else:
            size = int(path.split('per_page=')[1].split('&')[0])
            n = int(path.split('&page=')[1])
            jobs = [dict(j) for j in rows[(n-1)*size:n*size]]
            if plant == 'drift' and size == 30 and n == 1:
                jobs[0]['name'] = 'changed'
            if plant == 'foreign' and n == 1:
                jobs[0]['head_sha'] = 'b' * 40
            if plant == 'attempt' and n == 1:
                jobs[0]['run_attempt'] = 3
            if plant == 'empty' and n == 2:
                jobs = []
            data = dict(total_count=len(rows), jobs=jobs)
        return json.dumps(data).encode()
    return read, calls


class AcquisitionTests(unittest.TestCase):
    def test_complete(self):
        read, calls = provider()
        with TemporaryDirectory() as tmp:
            out = Path(tmp) / 'new'
            result = capture(42, HEAD, out, read)
            self.assertEqual(result['jobs'], 64)
            self.assertEqual(len(calls), 7)
            self.assertEqual(result['qualification'], 'NOT_ASSESSED')
            self.assertEqual(len(result['sha256']), 7)
            self.assertEqual(json.loads((out/'manifest.json').read_text()), result)

    def test_fail_closed(self):
        for plant in ('live', 'metadata', 'drift', 'foreign', 'attempt', 'empty'):
            with self.subTest(plant=plant), TemporaryDirectory() as tmp:
                out = Path(tmp) / 'new'
                with self.assertRaises(Hold):
                    capture(42, HEAD, out, provider(plant)[0])
                self.assertFalse(out.exists())

    def test_existing_output(self):
        read, calls = provider()
        with TemporaryDirectory() as tmp, self.assertRaises(Hold):
            capture(42, HEAD, tmp, read)
        self.assertFalse(calls)

    def test_wrong_head(self):
        with TemporaryDirectory() as tmp, self.assertRaises(Hold):
            capture(42, 'b'*40, Path(tmp)/'new', provider()[0])
