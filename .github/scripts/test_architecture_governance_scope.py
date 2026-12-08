import unittest
from unittest.mock import patch
import architecture_governance_scope as m

class GovernanceScopeTests(unittest.TestCase):
    def test_unreadable_diff_refuses(self):
        with patch.object(m.subprocess, "check_output", side_effect=OSError("unreadable")):
            with self.assertRaises(OSError):
                m.verify("a"*40, "b"*40)
