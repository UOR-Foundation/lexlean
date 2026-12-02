"""provenance-probe.yml, the bounded provider probe of #583, checked offline.

The probe is dispatched only by the owner, so what is checked here is what
must hold before anyone may run it: that it can do nothing but attest a
throwaway file and verify it (no trigger but a dispatch, no tag ref, no write
to contents, packages, releases or a registry, no secret, one bounded job,
every action pinned to the commit release.yml uses), and that its verification
step, run in bash against a stub `gh` and a synthetic bundle, passes when the
provider behaves and fails when the provider accepts any one of the swaps it
must refuse. What one authorized run would establish beyond this is recorded
in VERIFICATION.md.
"""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import textwrap
import unittest

ROOT = Path(__file__).resolve().parents[2]
PROBE = ROOT / ".github/workflows/provenance-probe.yml"
RELEASE = ROOT / ".github/workflows/release.yml"
sys.path.insert(0, str(Path(__file__).resolve().parent))
import release_provenance as provenance  # noqa: E402
import test_release_provenance as fixture  # noqa: E402

REPO = "UOR-Foundation/lexlean"
WORKFLOW = ".github/workflows/provenance-probe.yml"
REF = "refs/heads/probe"
COMMIT = "2" * 40
ATTEST = "actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2"
CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"
VERIFY_STEP = "Verify as a consumer would and refuse every swap"


def text():
    return PROBE.read_text(encoding="utf-8")


def probe_job(source=None):
    return fixture.job(source if source is not None else text(), "probe")


class Bounds(unittest.TestCase):
    def test_only_a_dispatch_with_the_disclosure_typed_starts_it(self):
        source = text()
        top = source.split("\njobs:\n")[0]
        self.assertIn("\non:\n  workflow_dispatch:\n", top)
        triggers = re.findall(r"^  ([a-z_]+):$", top.split("\non:\n")[1].split("\n\n")[0], re.M)
        self.assertEqual(triggers, ["workflow_dispatch"])
        self.assertIn("        required: true\n", top)
        self.assertIn(
            "    if: github.ref_type == 'branch' && inputs.disclosure == 'public-and-permanent'\n",
            probe_job(),
        )

    def test_it_holds_exactly_the_permissions_an_attestation_needs(self):
        source = text()
        self.assertIn("\npermissions: {}\n", source)
        self.assertEqual(source.count("permissions:"), 2)
        job = probe_job()
        block = job.split("    permissions:\n")[1].split("\n    steps:\n")[0]
        self.assertEqual(
            block.split("\n"),
            ["      contents: read", "      id-token: write", "      attestations: write"],
        )

    def test_it_is_one_bounded_hosted_job_that_never_overlaps_itself(self):
        source = text()
        self.assertEqual(re.findall(r"^  ([a-z-]+):$", source.split("\njobs:\n")[1], re.M), ["probe"])
        self.assertIn("\nconcurrency:\n  group: provenance-probe\n  cancel-in-progress: false\n", source)
        job = probe_job()
        self.assertIn("    runs-on: ubuntu-24.04\n", job)
        timeout = int(re.search(r"^    timeout-minutes: ([0-9]+)$", job, re.M).group(1))
        self.assertGreater(timeout, 0)
        self.assertLessEqual(timeout, 10)
        self.assertNotIn("strategy:", job)
        self.assertNotIn("continue-on-error", job)

    def test_it_publishes_nothing_and_reads_no_secret(self):
        source = text()
        for forbidden in (
            "gh release", "git tag", "git push", "cargo publish", "docker push",
            "docker login", "upload-artifact", "secrets.", "contents: write",
            "packages: write", "environment:", "push-to-registry", "gh api",
            "gh workflow", "workflow_call", "pull_request", "schedule",
        ):
            self.assertNotIn(forbidden, source, forbidden)
        self.assertIn("persist-credentials: false", source)

    def test_its_actions_are_the_commits_release_yml_pins(self):
        source = text()
        release = RELEASE.read_text(encoding="utf-8")
        uses = re.findall(r"uses: (\S+ # \S+)", source)
        # The file subject and the explicit-digest index each have their own attestation.
        self.assertEqual(uses, [CHECKOUT, ATTEST, ATTEST])
        for pin in uses:
            self.assertIn(pin, release)

    def test_it_verifies_under_the_release_policy_and_names_every_swap(self):
        step = fixture.by_name(fixture.steps(probe_job()), VERIFY_STEP)
        run = step["run"]
        for flag in ("--repo", "--signer-workflow", "--source-ref", "--source-digest",
                     "--deny-self-hosted-runners", "--bundle \"$BUNDLE\""):
            self.assertIn(flag, run)
        for swap in ("a tampered file", "another signer workflow", "another source ref",
                     "another source commit", "another repository"):
            self.assertIn(f'refuse "{swap}"', run)
        self.assertIn("provenance.judge(", run)
        self.assertNotIn("subject-path: release", text())


class Run(unittest.TestCase):
    """The verification step in bash, with a stub `gh` that accepts exactly the
    policy of this run and, when planted, one swap more."""

    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.runner = self.tmp / "runner"
        (self.runner / "probe").mkdir(parents=True)
        self.subject = self.runner / "probe/subject.txt"
        self.subject.write_text("lexlean provenance probe\nrun 1 attempt 1\n", encoding="utf-8")
        body = fixture.statement([("subject.txt", fixture.sha256(self.subject))],
                                 repo=REPO, workflow=WORKFLOW, ref=REF, commit=COMMIT)
        self.bundle = self.tmp / "bundle.jsonl"
        self.bundle.write_text(json.dumps(fixture.bundle(body)) + "\n", encoding="utf-8")
        # The synthetic image index and its explicit name/digest attestation.
        self.index = self.runner / "probe/index.json"
        self.index.write_text('{"schemaVersion":2,"manifests":[]}\n', encoding="utf-8")
        index_body = fixture.statement([("ghcr.io/uor-foundation/lexlean-provenance-probe", fixture.sha256(self.index))],
                                       repo=REPO, workflow=WORKFLOW, ref=REF, commit=COMMIT)
        self.index_bundle = self.tmp / "index-bundle.jsonl"
        self.index_bundle.write_text(json.dumps(fixture.bundle(index_body)) + "\n", encoding="utf-8")
        self.bin = self.tmp / "bin"
        self.bin.mkdir()

    def stub(self, accept=""):
        """`gh attestation verify` that checks the file's digest against the
        bundle's subject and every policy flag against this run, unless
        ACCEPT names the swap it lets through."""
        script = textwrap.dedent(f"""\
            #!/usr/bin/env python3
            import base64, hashlib, json, sys
            args = sys.argv[1:]
            assert args[:2] == ["attestation", "verify"], args
            file = args[2]
            rest = [a for a in args[3:] if a != "--deny-self-hosted-runners"]
            flags = dict(zip(rest[0::2], rest[1::2]))
            if "--deny-self-hosted-runners" not in args:
                sys.exit("no --deny-self-hosted-runners")
            accept = {accept!r}
            digest = hashlib.sha256(open(file, "rb").read()).hexdigest()
            # Which bundle attests which digest: a file is accepted only
            # under its own attestation.
            attested = {{{fixture.sha256(self.subject)!r}: {str(self.bundle)!r},
                         {fixture.sha256(self.index)!r}: {str(self.index_bundle)!r}}}
            if digest not in attested and accept != "digest":
                sys.exit("digest")
            expected = {{"--repo": {REPO!r}, "--signer-workflow": {REPO + "/" + WORKFLOW!r},
                         "--source-ref": {REF!r}, "--source-digest": {COMMIT!r}}}
            for flag, value in expected.items():
                if flags.get(flag) != value and accept != flag:
                    sys.exit(flag)
            if "--bundle" in flags and digest in attested and flags["--bundle"] != attested[digest]:
                sys.exit("bundle")
            if flags.get("--format") == "json":
                with open(flags["--bundle"]) as stream:
                    body = json.loads(base64.b64decode(json.load(stream)["dsseEnvelope"]["payload"]))
                uri = {fixture.INVOCATION!r}
                print(json.dumps([{{"verificationResult": {{"statement": body,
                                   "signature": {{"certificate": {{"runInvocationURI": uri}}}}}}}}]))
            """)
        gh = self.bin / "gh"
        gh.write_text(script, encoding="utf-8")
        gh.chmod(0o755)

    def run_step(self, source=None):
        step = fixture.by_name(fixture.steps(probe_job(source)), VERIFY_STEP)
        summary = self.tmp / "summary.md"
        env = dict(os.environ)
        env.update({
            "PATH": f"{self.bin}{os.pathsep}{env['PATH']}",
            "RUNNER_TEMP": str(self.runner),
            "GITHUB_REPOSITORY": REPO,
            "GITHUB_REF": REF,
            "GITHUB_SHA": COMMIT,
            "GITHUB_RUN_ID": fixture.RUN_ID,
            "GITHUB_RUN_ATTEMPT": fixture.ATTEMPT,
            "GITHUB_STEP_SUMMARY": str(summary),
            "GH_TOKEN": "stub",
            "BUNDLE": str(self.bundle),
            "INDEX_BUNDLE": str(self.index_bundle),
            "INDEX_DIGEST": "sha256:" + fixture.sha256(self.index),
            "PYTHONDONTWRITEBYTECODE": "1",
        })
        return subprocess.run(["bash", "-c", step["run"]], cwd=ROOT, env=env,
                              capture_output=True, text=True)

    def test_a_provider_that_behaves_passes(self):
        self.stub()
        result = self.run_step()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        # Five swaps of the file subject, then tampered index bytes and the
        # file-path attestation offered for the index.
        self.assertEqual(result.stdout.count("refused, as it must be:"), 7)
        self.assertIn("release_provenance.py binds sha256", result.stdout)

    def test_a_provider_that_accepts_any_one_swap_fails_the_probe(self):
        for swap, says in (("digest", "a tampered file"),
                           ("--signer-workflow", "another signer workflow"),
                           ("--source-ref", "another source ref"),
                           ("--source-digest", "another source commit"),
                           ("--repo", "another repository")):
            with self.subTest(swap=swap):
                self.stub(accept=swap)
                result = self.run_step()
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn(f"accepted {says}", result.stdout + result.stderr)

    def test_a_bundle_of_another_run_fails_the_statement_reader(self):
        self.stub()
        body = fixture.statement([("subject.txt", fixture.sha256(self.subject))],
                                 repo=REPO, workflow=WORKFLOW, ref="refs/heads/other", commit=COMMIT)
        self.bundle.write_text(json.dumps(fixture.bundle(body)) + "\n", encoding="utf-8")
        result = self.run_step()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("its workflow ref", result.stderr)

    def test_a_verification_that_skips_the_policy_fails(self):
        self.stub()
        planted = text().replace(" \\\n              --deny-self-hosted-runners \"$@\"", " \"$@\"", 1)
        self.assertNotEqual(planted, text())
        result = self.run_step(planted)
        self.assertNotEqual(result.returncode, 0, result.stdout)


if __name__ == "__main__":
    unittest.main()
