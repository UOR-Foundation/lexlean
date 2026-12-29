import unittest
from architecture_admission import admit

class AdmissionTests(unittest.TestCase):
    def setUp(self):
        self.p = dict(repository="o/r", existing_prs=[1], authorized_reviewers=["owner"])
        self.e = dict(repository="o/r", complete=True, base="a"*40, head="b"*40,
                      pr=1, draft=False, impact="governance", author="contributor", decision="c"*40)
        self.e["approvals"] = [dict(actor="owner", state="APPROVED", **{k:self.e[k] for k in ("base","head","pr","decision")})]
    def test_approved(self):
        self.assertEqual(admit(self.p,self.e),(True,"governance"))
    def test_refusals(self):
        for key,value in [("complete",False),("draft",True),("impact","unknown"),("head","d"*40),("base","d"*40),("decision","d"*40),("author","owner"),("repository","other/r"),("approvals",[])]:
            with self.subTest(key=key):
                self.assertFalse(admit(self.p,dict(self.e,**{key:value}))[0])
    def test_new_docs(self):
        self.assertFalse(admit(self.p,dict(self.e,pr=2,impact="docs"))[0])
    def test_existing_docs(self):
        self.assertTrue(admit(self.p,dict(self.e,impact="docs",approvals=[]))[0])

    def test_new_functional_requires_intake_exception(self):
        e = dict(self.e, pr=2, impact="functional")
        e["approvals"] = [dict(self.e["approvals"][0], pr=2)]
        self.assertFalse(admit(self.p,e)[0])
        self.p["intake_exceptions"] = {"2": dict(status="accepted", decision=e["decision"])}
        self.assertTrue(admit(self.p,e)[0])
        # The exact base and head stay bound by the independent approval.
        for key in ("base","head"):
            with self.subTest(moved=key):
                self.assertFalse(admit(self.p,dict(e,**{key:"d"*40}))[0])
        self.assertFalse(admit(self.p,dict(e,approvals=[]))[0])
        self.assertFalse(admit(self.p,dict(e,author="owner"))[0])
        for exception in (dict(status="accepted", decision="d"*40), dict(status="proposed", decision=e["decision"]),
                          dict(status="accepted"), dict(status="accepted", decision=e["decision"], base=e["base"]), "accepted", None):
            with self.subTest(exception=exception):
                self.p["intake_exceptions"]["2"] = exception
                self.assertFalse(admit(self.p,e)[0])

    def test_exception_needs_a_decision(self):
        e = dict(self.e, pr=2, impact="functional", decision=None)
        e["approvals"] = [dict(self.e["approvals"][0], pr=2, decision=None)]
        self.p["intake_exceptions"] = {"2": dict(status="accepted", decision=None)}
        self.assertFalse(admit(self.p,e)[0])

    def test_retired_pr_never_reopens_through_approval(self):
        self.p["retired_prs"] = [1]
        self.assertFalse(admit(self.p,self.e)[0])
