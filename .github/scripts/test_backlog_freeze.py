import unittest
from unittest.mock import patch
import backlog_freeze as b


class Freeze(unittest.TestCase):
    def setUp(self):
        self.pr = dict(number=740, user=dict(login="author"),
                       head=dict(sha="h"), base=dict(sha="b"))
        self.note = dict(body="/backlog-admit #719 h b verified production tests and scope",
                         user=dict(login="owner", type="User"),
                         created_at=b.START, updated_at=b.START)
        self.api = patch.object(b, "api", return_value={"role_name": "maintain"})
        self.api.start()
        self.addCleanup(self.api.stop)

    def check(self, expected, retired=False):
        events = [dict(event="closed", created_at=b.START)] if retired else []
        with patch.object(b, "pages", side_effect=[[self.note], events]):
            self.assertEqual(b.authorize(self.pr, b.BASELINE), expected)

    def test_snapshot(self):
        self.assertEqual((len(b.ISSUES), len(b.PULLS), len(b.BASELINE)), (116, 51, 167))

    def test_scope(self):
        self.check(True)
        self.check(False, True)
        for value in ("#740", "#742", "#0", "elsewhere#719"):
            self.note["body"] = f"/backlog-admit {value} h b verified production tests and scope"
            self.check(False)

    def test_revision(self):
        self.pr["base"]["sha"] = "new"
        self.check(False)
        self.pr["base"]["sha"] = "b"
        self.pr["head"]["sha"] = "new"
        self.check(False)

    def test_identity(self):
        self.note["user"]["login"] = "author"
        self.check(False)
        self.note["user"]["login"] = "reviewer"
        with patch.object(b, "api", return_value={"role_name": "write"}):
            self.check(False)

    def test_exception(self):
        self.note["body"] = "/backlog-exception critical h b regression breaks production builds"
        self.check(True)
        self.note["updated_at"] = "changed"
        self.check(False)

    def test_pages(self):
        with patch.object(b, "api", side_effect=[list(range(100)), [100]]):
            self.assertEqual(len(list(b.pages("/issues"))), 101)

    def test_reconcile(self):
        rows = [dict(number=719), dict(number=742, created_at="2027")]
        with patch.object(b, "pages", side_effect=[rows, [], [], []]), \
                patch.object(b, "api") as api, patch.dict(b.os.environ, GITHUB_EVENT_PATH="/dev/null"), \
                patch.object(b.json, "load", return_value={}):
            b.main()
            api.assert_not_called()

    def test_metadata_signal_refreshes_live_inventory(self):
        run = dict(event="pull_request", name="Backlog inventory signal",
                   head_sha="no-longer-open")
        with patch.object(b, "pages", side_effect=[[dict(number=719)], [self.pr]]), \
                patch.object(b, "retired", return_value=False), \
                patch.object(b, "evaluate") as evaluate, \
                patch.dict(b.os.environ, GITHUB_EVENT_PATH="/dev/null"), \
                patch.object(b.json, "load", return_value=dict(workflow_run=run)):
            b.main()
            evaluate.assert_called_once_with(self.pr, {719})

    def test_ci_signal_remains_targeted(self):
        run = dict(event="pull_request", name="ci", head_sha="h")
        other = dict(number=741, head=dict(sha="other"))
        with patch.object(b, "pages", side_effect=[[], [self.pr, other]]), \
                patch.object(b, "evaluate") as evaluate, \
                patch.dict(b.os.environ, GITHUB_EVENT_PATH="/dev/null"), \
                patch.object(b.json, "load", return_value=dict(workflow_run=run)):
            b.main()
            evaluate.assert_called_once_with(self.pr, set())

    def test_non_pr_run_is_ignored(self):
        run = dict(event="push", name="ci")
        with patch.object(b, "pages") as pages, \
                patch.dict(b.os.environ, GITHUB_EVENT_PATH="/dev/null"), \
                patch.object(b.json, "load", return_value=dict(workflow_run=run)):
            b.main()
            pages.assert_not_called()
