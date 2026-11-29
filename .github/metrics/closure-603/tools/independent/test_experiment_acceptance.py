import copy
import json
import unittest
from experiment_acceptance import validate, Refused, unique_object


class Acceptance(unittest.TestCase):
    def setUp(self):
        self.ids = ['a_0', 'a_1', 'b_0']
        self.b = dict(variant='base', jobs=2, rep=1, build_exit=0, exec_nonzero=0, chunks=3, build_wall_s=10, build_cpu_s=17, exec_wall_s=1, target_bytes=1000)
        self.t = dict(self.b, variant='group:4', build_wall_s=8)
        self.bo = {k: dict(exit=0, stdout_sha256=str(i)*64) for i,k in enumerate(self.ids)}
        self.to = copy.deepcopy(self.bo)

    def check(self):
        return validate(self.ids, self.b, self.t, self.bo, self.to)

    def test_positive(self):
        self.assertEqual(self.check()['build_wall_delta_pct'], -20)

    def test_debug(self):
        self.t['variant']='debug:none'; self.assertEqual(self.check()['chunks'],3)

    def test_missing_both(self):
        for o in (self.bo,self.to): del o['b_0']
        with self.assertRaises(Refused): self.check()

    def test_extra(self):
        self.to['extra']=self.to['a_0']
        with self.assertRaises(Refused): self.check()

    def test_wrong_digest(self):
        self.to['a_0']['stdout_sha256']='f'*64
        with self.assertRaises(Refused): self.check()

    def test_bad_digest(self):
        self.bo['a_0']['stdout_sha256']='x'*64
        with self.assertRaises(Refused): self.check()

    def test_build_failure(self):
        self.t['build_exit']=101
        with self.assertRaises(Refused): self.check()

    def test_execution_failure(self):
        self.to['a_1']['exit']=101
        with self.assertRaises(Refused): self.check()

    def test_nonzero_count(self):
        self.t['exec_nonzero']=1
        with self.assertRaises(Refused): self.check()

    def test_wrong_count(self):
        self.t['chunks']=2
        with self.assertRaises(Refused): self.check()

    def test_jobs(self):
        self.t['jobs']=4
        with self.assertRaises(Refused): self.check()

    def test_rep(self):
        self.t['rep']=2
        with self.assertRaises(Refused): self.check()

    def test_bool_exit(self):
        self.to['a_0']['exit']=False
        with self.assertRaises(Refused): self.check()

    def test_duplicate_expected(self):
        self.ids.append('a_0')
        with self.assertRaises(Refused): self.check()

    def test_duplicate_json(self):
        with self.assertRaises(Refused): json.loads('{"a":1,"a":2}',object_pairs_hook=unique_object)

    def test_invalid_metric(self):
        self.t['build_wall_s']=float('nan')
        with self.assertRaises(Refused): self.check()

    def test_empty(self):
        self.ids=[]
        with self.assertRaises(Refused): self.check()

if __name__ == '__main__': unittest.main()
