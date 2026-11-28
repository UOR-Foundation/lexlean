import copy
import unittest
from attempt_inventory import Hold, reconcile

HEAD = 'a' * 40


def fixture():
    job = dict(id=8, run_id=42, head_sha=HEAD, run_attempt=2,
               status='completed', conclusion='success', name='repro')
    attempts = {a: {'meta': dict(id=42, head_sha=HEAD, run_attempt=a,
                                status='completed', conclusion=c),
                    'jobs': [copy.deepcopy(job)] if a == 2 else []}
                for a, c in [(1, 'action_required'), (2, 'success')]}
    return [job], attempts


class AttemptTests(unittest.TestCase):
    def test_explicit_empty_attempt(self):
        rows, attempts = fixture()
        result = reconcile(42, HEAD, 2, rows, attempts)
        self.assertEqual(result['attempts'][0], dict(attempt=1, conclusion='action_required', receipts=0))
        self.assertEqual(result['job_receipts'], 1)
        self.assertEqual(result['qualification'], 'NOT_ASSESSED')

    def test_missing_attempt(self):
        rows, attempts = fixture()
        del attempts[1]
        with self.assertRaises(Hold):
            reconcile(42, HEAD, 2, rows, attempts)

    def test_extra_attempt(self):
        rows, attempts = fixture()
        attempts[3] = attempts[2]
        with self.assertRaises(Hold):
            reconcile(42, HEAD, 2, rows, attempts)

    def test_wrong_metadata(self):
        for k, v in [('id', 43), ('head_sha', 'b'*40), ('run_attempt', True),
                     ('status', 'in_progress'), ('conclusion', None)]:
            rows, attempts = fixture()
            attempts[1]['meta'][k] = v
            with self.subTest(k=k), self.assertRaises(Hold):
                reconcile(42, HEAD, 2, rows, attempts)

    def test_wrong_job(self):
        for k, v in [('run_id', 43), ('head_sha', 'b'*40), ('run_attempt', 1),
                     ('id', True), ('status', 'queued'), ('conclusion', '')]:
            rows, attempts = fixture()
            attempts[2]['jobs'][0][k] = v
            with self.subTest(k=k), self.assertRaises(Hold):
                reconcile(42, HEAD, 2, rows, attempts)

    def test_missing_job(self):
        rows, attempts = fixture()
        with self.assertRaises(Hold):
            reconcile(42, HEAD, 2, [], attempts)

    def test_changed_receipt(self):
        rows, attempts = fixture()
        rows[0]['started_at'] = '2026-11-28T00:00:00Z'
        with self.assertRaises(Hold):
            reconcile(42, HEAD, 2, rows, attempts)

    def test_duplicate_job(self):
        rows, attempts = fixture()
        with self.assertRaises(Hold):
            reconcile(42, HEAD, 2, rows + rows, attempts)

    def test_carried_receipts_remain_distinct(self):
        rows, attempts = fixture()
        prior = dict(rows[0], id=7, run_attempt=1)
        attempts[1]['jobs'].append(prior)
        attempts[1]['meta']['conclusion'] = 'failure'
        result = reconcile(42, HEAD, 2, rows + [prior], attempts)
        self.assertEqual(result['job_receipts'], 2)


if __name__ == '__main__':
    unittest.main()
