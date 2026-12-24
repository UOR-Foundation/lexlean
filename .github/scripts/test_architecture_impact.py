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

    def test_artwork_and_inventory_owners_require_governance(self):
        for path in [p for p in m.GOVERNANCE_ARTWORK if p != ".github/ci-impact.sh"]:
            with self.subTest(path=path):
                self.check([path], "governance")
        regular = [p for p in m.GOVERNANCE_ARTWORK if p != ".github/ci-impact.sh"]
        self.check(["README.md", *regular], "governance")
        self.check(["README.md", *regular, "SPEC.md"], "mixed")
        for path in ["assets/other.png", "assets/readme-banner.svg",
                     ".github/workflows/ci.yml", ".github/scripts/architecture_impact.py",
                     ".github/scripts/check_documentation_inventory.py.bak"]:
            with self.subTest(path=path):
                self.check(["README.md", *regular, path], "unknown")

    def test_artwork_symlinks_and_executables_remain_unknown(self):
        for mode in ["120000", "100755", "160000"]:
            raw = f":000000 {mode} abc def A\\0assets/readme-banner.png\\0".replace("\\0", "\0").encode()
            with patch.object(m, "git", side_effect=[b"commit", b"commit", raw]):
                self.assertEqual(m.classify("a"*40, "b"*40), "unknown")

    def test_existing_executable_inventory_router_keeps_mode(self):
        for old, new, status, expected in [
            ("100755", "100755", "M", "governance"),
            ("100644", "100755", "M", "unknown"),
            ("100755", "100644", "M", "unknown"),
            ("000000", "100755", "A", "unknown"),
            ("100755", "000000", "D", "unknown"),
            ("120000", "120000", "M", "unknown"),
        ]:
            raw = f":{old} {new} abc def {status}\0.github/ci-impact.sh\0".encode()
            with patch.object(m, "git", side_effect=[b"commit", b"commit", raw]):
                self.assertEqual(m.classify("a"*40, "b"*40), expected)
