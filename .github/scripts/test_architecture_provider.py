import unittest
from unittest.mock import patch
import architecture_provider as m

class ProviderTests(unittest.TestCase):
    def test_exact_review_and_dismissal(self):
        p=dict(base=dict(sha="a"*40),head=dict(sha="b"*40),state="open",draft=False,user=dict(login="author"),updated_at="now")
        review=dict(id=1,state="APPROVED",commit_id="b"*40,user=dict(login="owner"),body="Architecture-admission: base="+"a"*40+" decision="+"c"*40)
        with patch.object(m,"api",return_value=p),patch.object(m,"pages",return_value=[review]):
            self.assertEqual(len(m.evidence("o/r",1,"a"*40,"b"*40,"governance","c"*40)["approvals"]),1)
        with patch.object(m,"api",return_value=p),patch.object(m,"pages",return_value=[review,dict(review,id=2,state="DISMISSED")]):
            self.assertEqual(m.evidence("o/r",1,"a"*40,"b"*40,"governance","c"*40)["approvals"],[])
        with patch.object(m,"api",return_value=p):
            with self.assertRaises(ValueError):
                m.evidence("o/r",1,"d"*40,"b"*40,"governance","c"*40)
