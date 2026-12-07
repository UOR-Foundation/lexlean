import unittest
from unittest.mock import patch
import architecture_governance_scope as m

class GovernanceScopeTests(unittest.TestCase):
    def test_scope(self):
        for impact,delta,expected in [("governance",b"",True),("governance",b".github/ci-plan.sh",False),("mixed",b"",False),("unknown",b"",False),("functional",b"",False)]:
            with self.subTest(impact=impact,delta=delta),patch.object(m,"classify",return_value=impact),patch.object(m.subprocess,"check_output",return_value=delta):
                self.assertEqual(m.verify("a"*40,"b"*40),expected)
