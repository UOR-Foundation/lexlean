import unittest
from after_cohort import select, Hold

A='2026-11-28T08:07:48Z'; E='2026-11-28T09:00:00Z'
def row(n, t='2026-11-28T08:10:00Z'):
    return dict(pr=n,merged_at=t,head='a'*40,merge_commit='b'*40,base='main')
def page(rows, cursor=None, next_cursor=None, complete=True):
    return dict(rows=rows,cursor=cursor,next_cursor=next_cursor,complete=complete)
def go(rows=(), *, pages=None, classes=None, previous=(), limit=50):
    return select(activation=A,activation_pr=624,cutoff=E,pages=pages if pages is not None else [page(list(rows))],classifications=classes if classes is not None else {r['pr']:dict(ordinary=True,reason='predeclared rule') for r in rows if r['pr']!=624},previous=previous,limit=limit)
class TestCohort(unittest.TestCase):
    def test_empty(self): self.assertEqual(go()['remaining'],50)
    def test_provisional(self): self.assertEqual(go([row(1)])['membership_status'],'PROVISIONAL')
    def test_sorted(self): self.assertEqual([r['pr'] for r in go([row(2),row(1)])['selected']],[1,2])
    def test_full(self): self.assertEqual(go([row(1)],limit=1)['membership_status'],'COMPLETE')
    def test_no_gate_claim(self): self.assertEqual(go([row(1)],limit=1)['qualification_status'],'NOT_ASSESSED')
    def test_activation(self): self.assertEqual(go([row(624,A)])['selected'],[])
    def test_boundary_tie(self):
        with self.assertRaises(Hold): go([row(2,A)])
    def test_offset_equivalence(self): self.assertEqual(go([row(624,'2026-11-28T03:07:48-05:00')])['selected'],[])
    def test_cutoff_tie(self):
        with self.assertRaises(Hold): go([row(1),row(2)],limit=1)
    def test_cutoff_distinct(self): self.assertEqual(go([row(2,'2026-11-28T08:11:00Z'),row(1)],limit=1)['selected'][0]['pr'],1)
    def test_duplicate(self):
        with self.assertRaises(Hold): go([row(1),row(1)])
    def test_no_pages(self):
        with self.assertRaises(Hold): go(pages=[])
    def test_incomplete_page(self):
        with self.assertRaises(Hold): go(pages=[page([],complete=False)])
    def test_truncated(self):
        with self.assertRaises(Hold): go(pages=[page([],next_cursor='p2')])
    def test_bad_chain(self):
        with self.assertRaises(Hold): go(pages=[page([],next_cursor='p2'),page([],cursor='p3')])
    def test_good_chain(self): self.assertEqual(go(pages=[page([],next_cursor='p2'),page([],cursor='p2')])['remaining'],50)
    def test_missing_classification(self):
        with self.assertRaises(Hold): go([row(1)],classes={})
    def test_exclusion_retained(self): self.assertEqual(go([row(1)],classes={1:dict(ordinary=False,reason='predeclared exclusion')})['excluded'][0]['pr'],1)
    def test_unknown_classification(self):
        with self.assertRaises(Hold): go([row(1)],classes={1:dict(ordinary=None,reason='unknown')})
    def test_prefix_drift(self):
        with self.assertRaises(Hold): go([row(1)],previous=[2])
    def test_prefix_extends(self): self.assertEqual(len(go([row(1),row(2)],previous=[1])['selected']),2)
    def test_foreign_window(self):
        with self.assertRaises(Hold): go([row(1,'2026-11-28T09:01:00Z')])
    def test_naive(self):
        with self.assertRaises(Hold): go([row(1,'2026-11-28T08:10:00')])
    def test_missing_head(self):
        r=row(1); del r['head']
        with self.assertRaises(Hold): go([r])
    def test_activation_drift(self):
        with self.assertRaises(Hold): go([row(624)])
if __name__=='__main__': unittest.main()
