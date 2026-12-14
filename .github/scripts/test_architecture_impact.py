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
    def test_product_source_is_functional(self):
        for path in ["language/js-1.2/JsLanguage.lex.tex","stdlib/expected/x.json","examples/production/a.lex.tex","tests/negative/n.lex.tex","bootstrap/expected/b.json","kappa/expected/k.json","compiler/rust/c.rs","std-models/expected/m.json","std-reasoning/expected/r.json","schemas/s.json","xtask/src/main.rs","CHANGELOG.md"]:
            with self.subTest(path=path):
                self.check([path],"functional")
    def test_policy_and_toolchain_stay_unknown(self):
        for path in [".github/architecture-intake-baseline.json",".github/scripts/architecture_impact.py","rust-toolchain.toml","lean-toolchain","Justfile","Dockerfile","deny.toml",".cargo/config.toml","Examples/a.lex.tex","examplesx/a.lex.tex"]:
            with self.subTest(path=path):
                self.check([path],"unknown")
    def test_one_unknown_path_refuses_the_whole_change(self):
        self.check(["examples/a.lex.tex",".github/workflows/ci.yml"],"unknown")
