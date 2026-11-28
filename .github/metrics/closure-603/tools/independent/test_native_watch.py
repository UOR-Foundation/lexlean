import unittest
from native_watch import evaluate, GIB


def row(run=1, **changes):
    return dict(dict(run_id=run, attempt=1, job_id=run, lane='intel/lower',
                     comparison_key='v05-native-v1', outcome='success', elapsed_s=79,
                     timeout_s=100, min_available_bytes=GIB+1, peak_swap_bytes=3*GIB-1),
                **changes)


class WatchTests(unittest.TestCase):
    def test_below(self):
        self.assertEqual(evaluate([row()])['status'], 'NO_WARNING_IN_SUPPLIED_RECEIPTS')

    def test_inclusive_boundaries(self):
        for change, signal in [({'elapsed_s': 80}, 'timeout_budget'),
                               ({'min_available_bytes': GIB}, 'memory_available'),
                               ({'peak_swap_bytes': 3*GIB}, 'swap')]:
            with self.subTest(signal=signal):
                result = evaluate([row(**change)])
                self.assertEqual(result['status'], 'WARN')
                self.assertEqual(result['warnings'][0]['signals'], [signal])

    def test_distinct_comparable_runs(self):
        self.assertEqual(evaluate([row(elapsed_s=80), row(2, peak_swap_bytes=3*GIB)])['status'], 'REOPEN')

    def test_attempt_is_not_new_run(self):
        self.assertEqual(evaluate([row(elapsed_s=80), row(attempt=2, job_id=2, elapsed_s=90)])['status'], 'WARN')

    def test_other_lane_or_class(self):
        for change in ({'lane':'arm/moves'}, {'comparison_key':'other'}):
            self.assertEqual(evaluate([row(elapsed_s=80), row(2, elapsed_s=90, **change)])['status'], 'WARN')

    def test_immediate_reopen(self):
        for outcome in ('correctness_failure', 'timeout', 'oom'):
            self.assertEqual(evaluate([row(outcome=outcome, elapsed_s=None)])['status'], 'REOPEN')

    def test_missing_and_known_warning(self):
        result = evaluate([row(min_available_bytes=None, elapsed_s=80)])
        self.assertEqual(result['status'], 'WARN')
        self.assertEqual(len(result['incomplete']), 1)

    def test_known_warning_with_missing_metric_counts(self):
        result = evaluate([row(elapsed_s=80, min_available_bytes=None), row(2, elapsed_s=80)])
        self.assertEqual(result['status'], 'REOPEN')
        self.assertEqual(len(result['incomplete']), 1)

    def test_incomplete_no_warning(self):
        self.assertEqual(evaluate([row(min_available_bytes=None)])['status'], 'INCOMPLETE')

    def test_infrastructure_not_recurrence(self):
        self.assertEqual(evaluate([row(elapsed_s=80), row(2, elapsed_s=90, outcome='infrastructure_failure')])['status'], 'WARN')

    def test_invalid(self):
        for rows in ([], [row(), row()], [row(attempt=True)], [row(timeout_s=0)],
                     [row(peak_swap_bytes=-1)], [row(elapsed_s=float('nan'))],
                     [row(comparison_key='')], [row(outcome='pass')]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                evaluate(rows)
