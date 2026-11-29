import json
from pathlib import Path
import tempfile
import unittest
from acquire_attempts import capture, REPO

HEAD = 'a'*40
ROOT = f'repos/{REPO}/actions/runs/42'


def fixture(fault=None):
    calls = []
    def read(path):
        calls.append(path)
        attempt = 1 if '/attempts/1' in path else 2
        conclusion = 'action_required' if attempt == 1 else 'success'
        if '/jobs?' not in path:
            obj = dict(id=42, head_sha=HEAD, run_attempt=attempt, status='completed',
                       conclusion=conclusion, updated_at='t', event='pull_request',
                       workflow_id=7, repository={'full_name': REPO})
            if fault == 'drift' and path == ROOT and calls.count(ROOT) == 2:
                obj['updated_at'] = 'later'
            if fault == 'missing_attempt' and attempt == 1:
                obj['run_attempt'] = 2
        else:
            rows = [] if attempt == 1 else [dict(id=99, run_id=42, run_attempt=2,
                    head_sha=HEAD, name='test', status='completed', conclusion='success',
                    started_at='a', completed_at='b', runner_id=1, labels=['linux'])]
            if '/attempts/2' in path and fault == 'label':
                rows[0]['labels'] = ['windows']
            if '/attempts/2' in path and fault == 'missing_job':
                rows = []
            if fault == 'foreign' and rows:
                rows[0]['run_id'] = 43
            obj = {'total_count': len(rows), 'jobs': rows}
            if fault == 'page' and rows:
                obj['total_count'] = 51
        return json.dumps(obj).encode()
    return read


class CaptureTests(unittest.TestCase):
    def test_zero_job_attempt_preserved(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)/'capture'
            m = capture(42, HEAD, out, fixture())
            self.assertEqual([a['receipts'] for a in m['attempts']], [0, 1])
            self.assertEqual(m['attempts'][0]['conclusion'], 'action_required')
            self.assertEqual(m['qualification'], 'NOT_ASSESSED')
            self.assertEqual(len(m['sha256']), 7)
            self.assertTrue((out/'manifest.json').exists())

    def test_refusals_publish_no_manifest(self):
        for fault in ['drift', 'missing_attempt', 'label', 'missing_job', 'foreign', 'page']:
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as tmp:
                out = Path(tmp)/'capture'
                with self.assertRaises(ValueError):
                    capture(42, HEAD, out, fixture(fault))
                self.assertFalse(out.exists())

    def test_existing_destination_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError):
                capture(42, HEAD, tmp, fixture())
