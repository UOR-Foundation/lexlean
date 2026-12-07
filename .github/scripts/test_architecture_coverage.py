import importlib.util
import pathlib
import unittest

spec = importlib.util.spec_from_file_location(
    "coverage", pathlib.Path(__file__).with_name("architecture_coverage.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
TABLE = m.HEADER + "\n" + m.SEPARATOR + "\n" + (
    "| core | NOT_ESTABLISHED | proposed | crates/, spec/ | proposal |\n"
    "| proof | maintainer | accepted | crates/proof/ | decision |\n")

class Tests(unittest.TestCase):
    def setUp(self):
        self.rows = m.parse(TABLE)

    def test_proposed_owner(self):
        self.assertIn("authority_not_established",
                      m.classify("crates/a", "100644", "100644", self.rows)["reasons"])

    def test_overlap(self):
        r = m.classify("crates/proof/a", "100644", "100644", self.rows)
        self.assertEqual(r["domains"], ["core", "proof"])
        self.assertIn("overlapping_domains", r["reasons"])

    def test_unknown(self):
        self.assertIn("unmapped", m.classify("new", "000000", "100644", self.rows)["reasons"])

    def test_protected_delete(self):
        r = m.classify("docs/adr/a.md", "100644", "000000", self.rows)
        self.assertIn("protected_policy", r["reasons"])
        self.assertIn("mode_or_presence_changed", r["reasons"])

    def test_architecture_record_case_alias(self):
        r = m.classify("docs/Architecture/core.md", "100644", "100644", self.rows)
        self.assertIn("protected_policy", r["reasons"])

    def test_root_governance_contracts(self):
        for name in ("MAINTAINERS.md", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md",
                     "LICENSE", "LICENSE-APACHE", "LICENSE-MIT"):
            self.assertIn("protected_policy",
                          m.classify(name, "100644", "100644", self.rows)["reasons"])

    def test_symlink(self):
        self.assertIn("nonregular_file", m.classify("spec/a", "100644", "120000", self.rows)["reasons"])

    def test_duplicate(self):
        with self.assertRaises(ValueError):
            m.parse(TABLE + TABLE.splitlines()[2] + "\n")

    def test_unsafe_scope(self):
        with self.assertRaises(ValueError):
            m.parse(TABLE.replace("crates/, spec/", "../spec/"))

    def test_missing_table(self):
        with self.assertRaises(ValueError):
            m.parse("no table")

    def test_self_asserted_acceptance(self):
        self.assertIn("owner_decision_review_required",
                      m.classify("crates/proof/a", "100644", "100644", self.rows)["reasons"])

if __name__ == "__main__":
    unittest.main()
