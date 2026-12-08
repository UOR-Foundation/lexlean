import unittest
from unittest.mock import patch
import architecture_impact as m

class ImpactTests(unittest.TestCase):
    def check(self,paths,expected):
        raw=b"".join(b":100644 100644 abc def M\0"+p.encode()+b"\0" for p in paths)
        with patch.object(m,"git",side_effect=[b"commit",b"commit",raw or b""]):
            self.assertEqual(m.classify("a"*40,"b"*40),expected)
    def test_routes(self):
        for paths,expected in [(["README.md"],"docs"),(["docs/adr/ADR-0001.md"],"governance"),(["crates/compiler/src/lib.rs"],"functional"),(["README.md","SPEC.md"],"mixed"),([".github/workflows/ci.yml"],"unknown"),(["docs/ADR/evil.md"],"unknown"),([],"unknown")]:
            with self.subTest(paths=paths):
                self.check(paths,expected)
