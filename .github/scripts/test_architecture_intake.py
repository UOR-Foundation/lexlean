import importlib.util
import pathlib
import unittest

spec = importlib.util.spec_from_file_location(
    "intake", pathlib.Path(__file__).with_name("architecture_intake.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

class IntakeTests(unittest.TestCase):
    def setUp(self):
        self.policy = dict(schema="lexlean/intake-baseline/1", repository="owner/repo",
                           pr_ceiling=2, issue_recovery_ceiling=1,
                           existing_prs=[1, 2], retired_prs=[3])
        self.snapshot = dict(schema="lexlean/intake-snapshot/1", repository="owner/repo",
                             complete=True, open_prs=[1, 2], open_issues=[5],
                             combined_open_count=3)

    def assess(self):
        return m.assess(self.policy, self.snapshot)

    def test_existing_delivery_not_blocked(self):
        r = self.assess()
        self.assertFalse(r["existing_delivery_blocked"])
        self.assertFalse(r["new_intake_requires_review"])
        self.assertFalse(r["admission"])

    def test_new_pr_not_allowed_by_spare_capacity(self):
        self.snapshot["open_prs"] = [1, 4]
        r = self.assess()
        self.assertTrue(r["new_intake_requires_review"])
        self.assertEqual(r["unreviewed_new_prs"], [4])

    def test_retired_reopening(self):
        self.snapshot["open_prs"] = [1, 3]
        self.assertEqual(self.assess()["reopened_retired_prs"], [3])

    def test_closure_does_not_silently_retire(self):
        self.snapshot.update(open_prs=[1], combined_open_count=2)
        r = self.assess()
        self.assertEqual(r["retirement_candidates"], [2])
        self.assertEqual(r["pr_ceiling"], 2)

    def test_new_defect_reporting_not_blocked(self):
        self.snapshot.update(open_issues=[5, 6], combined_open_count=4)
        r = self.assess()
        self.assertTrue(r["issue_recovery_required"])
        self.assertFalse(r["defect_reporting_blocked"])

    def test_incomplete_inventory(self):
        self.snapshot["complete"] = False
        with self.assertRaises(ValueError):
            self.assess()

    def test_provider_count_disagreement(self):
        self.snapshot["combined_open_count"] = 10
        with self.assertRaises(ValueError):
            self.assess()

    def test_duplicate_id(self):
        self.snapshot["open_prs"] = [1, 1]
        with self.assertRaises(ValueError):
            self.assess()

    def test_repository_mismatch(self):
        self.snapshot["repository"] = "other/repo"
        with self.assertRaises(ValueError):
            self.assess()

    def test_raised_ceiling_without_baseline(self):
        self.policy["pr_ceiling"] = 3
        with self.assertRaises(ValueError):
            self.assess()

    def test_issue_pr_overlap(self):
        self.snapshot["open_issues"] = [1]
        with self.assertRaises(ValueError):
            self.assess()

if __name__ == "__main__":
    unittest.main()
