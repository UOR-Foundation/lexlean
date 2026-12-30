import unittest
from unittest.mock import patch
import architecture_gate as m

class GateTests(unittest.TestCase):
    def test_unknown_stops_before_provider(self):
        with patch.object(m,"classify",return_value="unknown"),patch.object(m,"evidence") as e:
            self.assertFalse(m.evaluate({},"o/r",1,"a"*40,"b"*40)[0])
            e.assert_not_called()
    def test_missing_decision(self):
        with patch.object(m,"classify",return_value="governance"):
            self.assertFalse(m.evaluate({},"o/r",1,"a"*40,"b"*40)[0])
    def test_stale_decision(self):
        p={"decisions":{"1":{"status":"accepted","revision":"c"*40,"path":"docs/adr/ADR-1.md"}}}
        with patch.object(m,"classify",return_value="governance"),patch.object(m.subprocess,"check_output",return_value="d"*40):
            self.assertFalse(m.evaluate(p,"o/r",1,"a"*40,"b"*40)[0])
