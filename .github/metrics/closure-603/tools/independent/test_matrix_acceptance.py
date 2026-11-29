import copy
import unittest
from matrix_acceptance import review
from experiment_acceptance import Refused


CHUNKS = ['p_0', 'p_1']
VARIANTS = ['debug:none', 'group:4']
REPS = [1, 2]
LIMITS = dict(peak_rustc_rss_mib=1000, max_swap_mib=0, min_avail_gib=2, target_bytes=1000)


def matrix():
    cells = []
    for variant in ['base', *VARIANTS]:
        for rep in REPS:
            cells.append({'receipt': dict(variant=variant, rep=rep, jobs=2, chunks=2,
                         build_exit=0, exec_nonzero=0, build_wall_s=100 if variant=='base' else 80,
                         build_cpu_s=100, exec_wall_s=20, target_bytes=800,
                         peak_rustc_rss_mib=800, max_swap_mib=0, min_avail_gib=3),
                          'outputs': {c: dict(exit=0, stdout_sha256='a'*64) for c in CHUNKS}})
    return cells


def check(cells, **kwargs):
    return review(CHUNKS, kwargs.get('variants', VARIANTS), kwargs.get('reps', REPS), cells, kwargs.get('limits', LIMITS))


class MatrixTests(unittest.TestCase):
    def test_complete(self):
        r = check(matrix())
        self.assertEqual(r['qualification'], 'NOT_ASSESSED')
        self.assertEqual(len(r['results']), 2)
        self.assertAlmostEqual(r['results'][0]['median_paired_delta_pct'], -100/6)
        self.assertTrue(r['results'][0]['all_pairs_faster'])

    def test_execution_regression(self):
        cells = matrix()
        cells[2]['receipt']['exec_wall_s'] = 50
        r = check(cells)
        self.assertFalse(r['results'][0]['all_pairs_faster'])

    def test_missing_or_duplicate(self):
        cells = matrix()
        for bad in (cells[:-1], cells + [copy.deepcopy(cells[0])]):
            with self.subTest(bad=len(bad)), self.assertRaises(Refused):
                check(bad)

    def test_unknown_variant(self):
        cells = matrix()
        cells[2]['receipt']['variant'] = 'group:16'
        with self.assertRaises(Refused):
            check(cells)

    def test_job_guard(self):
        cells = matrix()
        for cell in cells:
            cell['receipt']['jobs'] = 4
        with self.assertRaises(Refused):
            check(cells)

    def test_resource_bounds(self):
        for k, val in [('peak_rustc_rss_mib', 1001), ('max_swap_mib', 1), ('min_avail_gib', 1.9), ('target_bytes', 1001), ('target_bytes', None)]:
            cells = matrix()
            cells[2]['receipt'][k] = val
            with self.subTest(k=k), self.assertRaises(Refused):
                check(cells)

    def test_output_drift(self):
        cells = matrix()
        cells[2]['outputs']['p_0']['stdout_sha256'] = 'b'*64
        with self.assertRaises(Refused):
            check(cells)

    def test_shared_rep_drift(self):
        cells = matrix()
        for cell in cells:
            if cell['receipt']['rep'] == 2:
                cell['outputs']['p_0']['stdout_sha256'] = 'b'*64
        with self.assertRaises(Refused):
            check(cells)

    def test_failed_build(self):
        cells = matrix()
        cells[2]['receipt']['build_exit'] = 1
        with self.assertRaises(Refused):
            check(cells)

    def test_bad_plan(self):
        for kwargs in ({'reps':[1]}, {'reps':[1,1]}, {'variants':['group:4','group:4']}, {'limits':{}}):
            with self.subTest(kwargs=kwargs), self.assertRaises(Refused):
                check(matrix(), **kwargs)
