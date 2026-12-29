"""release.yml's provenance of the release assembly (#583), run for real.

The steps are read out of release.yml as text (the honesty job has no YAML
library) and run in bash against a fixture release directory. A stub `gh`
stands in for GitHub: Sigstore signing and the attestation API cannot run
offline, so what is tested is everything around them that this repository
owns:
- the subject preflight refuses a missing, empty, non-regular or unlisted
  subject before anything is attested;
- the statement check refuses a tampered artifact and an attestation of
  another repository, workflow, ref, commit or runner, naming which;
- the verification step refuses when `gh attestation verify` fails, when the
  bundle was swapped, and when the artifact changed after attestation;
- no publication step can run once a provenance step has failed, and the
  provenance steps come after the release criterion and before publication;
- the published assets are exactly the attested ones, and the release notes'
  commands verify each of them against the repository, workflow, tag and
  commit.

What only a real tagged release shows is recorded in VERIFICATION.md: that
`actions/attest` signs and stores the attestation, that `gh attestation
verify` accepts its certificate, and that a consumer can fetch it.
"""
from pathlib import Path
import base64
import hashlib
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
RELEASE = ROOT / ".github/workflows/release.yml"
SCRIPT = ROOT / ".github/scripts/release_provenance.py"
sys.path.insert(0, str(SCRIPT.parent))
import release_provenance as provenance  # noqa: E402

VERSION = "0.4.9"
REPO = "UOR-Foundation/lexlean"
WORKFLOW = ".github/workflows/release.yml"
REF = f"refs/tags/v{VERSION}"
COMMIT = "1" * 40
RUN_ID = "42"
ATTEMPT = "2"
INVOCATION = f"https://github.com/{REPO}/actions/runs/{RUN_ID}/attempts/{ATTEMPT}"
IMAGE = "ghcr.io/uor-foundation/lexlean"
IMAGE_INDEX = b'{"schemaVersion":2,"manifests":[]}'
DIGEST = "sha256:" + hashlib.sha256(IMAGE_INDEX).hexdigest()
PIN = "actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2"
PROVENANCE_STEPS = (
    "Require every provenance subject",
    "Attest release assembly and qualification evidence",
    "Attest the container image",
    "Verify the attestations as a consumer would",
)
PUBLICATION_STEPS = (
    "Acquire crates.io trusted-publisher token",
    "Publish the exact verified crate to crates.io",
    "Publish",
)


def job(text, name):
    lines = text.split("\n")
    start = lines.index(f"  {name}:")
    end = next((i for i in range(start + 1, len(lines))
                if re.match(r"^  [a-z][a-z-]*:$", lines[i])), len(lines))
    return "\n".join(lines[start:end])


def steps(job_text):
    """Each step of a job: its keys and its `run` script, dedented."""
    blocks = job_text.split("\n      - ")[1:]
    parsed = []
    for block in blocks:
        lines = ("        " + block).split("\n")
        step = {"text": block}
        run = None
        for i, line in enumerate(lines):
            match = re.match(r"^        ([a-z-]+):(?: (.*))?$", line)
            if not match:
                continue
            key, value = match.group(1), match.group(2) or ""
            if key == "run" and value == "|":
                body = []
                for inner in lines[i + 1:]:
                    if inner and not inner.startswith("          "):
                        break
                    body.append(inner[10:])
                run = "\n".join(body).rstrip("\n") + "\n"
            elif key == "run":
                run = value + "\n"
            elif key not in step:
                step[key] = value
        step["run"] = run
        parsed.append(step)
    return parsed


def publish_steps(text=None):
    return steps(job(text if text is not None else RELEASE.read_text(encoding="utf-8"), "publish"))


def by_name(all_steps, name):
    found = [step for step in all_steps if step.get("name") == name]
    assert len(found) == 1, f"one step named {name!r}"
    return found[0]


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def statement(subjects, repo=REPO, workflow=WORKFLOW, ref=REF, commit=COMMIT,
              runner="github-hosted", predicate_type=provenance.SLSA_V1, builder=None,
              invocation=None):
    """The in-toto statement `actions/attest` writes (@actions/attest's
    buildSLSAProvenancePredicate), with the fields a swap would change."""
    return {
        "_type": provenance.STATEMENT_V1,
        "subject": [{"name": name, "digest": {"sha256": digest}} for name, digest in subjects],
        "predicateType": predicate_type,
        "predicate": {
            "buildDefinition": {
                "buildType": provenance.GITHUB_BUILD_TYPE,
                "externalParameters": {"workflow": {
                    "ref": ref, "repository": f"https://github.com/{repo}", "path": workflow}},
                "internalParameters": {"github": {
                    "event_name": "push", "repository_id": "1", "repository_owner_id": "2",
                    "runner_environment": runner}},
                "resolvedDependencies": [{
                    "uri": f"git+https://github.com/{repo}@{ref}",
                    "digest": {"gitCommit": commit}}],
            },
            "runDetails": {
                "builder": {"id": builder or f"https://github.com/{repo}/{workflow}@{ref}"},
                "metadata": {"invocationId": invocation or f"https://github.com/{repo}/actions/runs/{RUN_ID}/attempts/{ATTEMPT}"},
            },
        },
    }


def bundle(body):
    """A Sigstore bundle carrying BODY. Its signature is a placeholder: the
    statement check never reads it, and the stub `gh` stands in for the one
    that does."""
    return {
        "mediaType": "application/vnd.dev.sigstore.bundle.v0.3+json",
        "verificationMaterial": {},
        "dsseEnvelope": {
            "payload": base64.b64encode(json.dumps(body).encode()).decode(),
            "payloadType": provenance.DSSE_IN_TOTO,
            "signatures": [{"sig": "AA=="}],
        },
    }


class Fixture(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.work = self.tmp / "work"
        (self.work / ".github/scripts").mkdir(parents=True)
        shutil.copy(SCRIPT, self.work / ".github/scripts/release_provenance.py")
        (self.work / "lean-toolchain").write_text("leanprover/lean4:v4.32.2\n")
        self.release = self.work / "release"
        self.release.mkdir()
        attached, binaries = provenance.subject_names(VERSION)
        for name in attached + binaries:
            path = self.release / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(f"{name}\n".encode())
        (self.release / "lean-wasm.json").write_text(json.dumps({
            "lexlean_commit": COMMIT, "lean_version": "Lean (version 4.32.2)",
            "files": [{"kappa": "blake3:" + "0" * 64, "asset": f"lexlean-{VERSION}.wasm.gz",
                       "path": "lexlean.wasm"}]}))
        (self.release / "compiler-semantics-id.txt").write_text("blake3:" + "1" * 64 + "\n")
        self.attached = [f"release/{name}" for name in attached]
        self.binaries = [f"release/{name}" for name in binaries]
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        self.calls = self.tmp / "calls"

    def stub(self, name, body):
        path = self.bin / name
        path.write_text("#!/usr/bin/env bash\nset -euo pipefail\n"
                        f"printf '%s\\n' \"$*\" >> {self.calls.as_posix()}.{name}\n" + body)
        path.chmod(0o755)

    def calls_of(self, name):
        path = Path(f"{self.calls}.{name}")
        return path.read_text().splitlines() if path.exists() else []

    def run_step(self, name, env, text=None):
        step = by_name(publish_steps(text), name)
        script = self.tmp / "step.sh"
        script.write_text(step["run"])
        full = {
            "PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}",
            "HOME": str(self.tmp),
            "GITHUB_OUTPUT": str(self.tmp / "output"),
            "GITHUB_REPOSITORY": REPO,
            "GITHUB_REF": REF,
            "GITHUB_REF_NAME": f"v{VERSION}",
            "GITHUB_SHA": COMMIT,
            "GITHUB_RUN_ID": RUN_ID,
            "GITHUB_RUN_ATTEMPT": ATTEMPT,
            "PYTHONDONTWRITEBYTECODE": "1",
            **env,
        }
        return subprocess.run(["bash", "--noprofile", "--norc", "-eo", "pipefail", str(script)],
                              cwd=self.work, env=full, capture_output=True, text=True)

    def subjects_output(self):
        text = (self.tmp / "output").read_text()
        match = re.search(r"^paths<<(\S+)\n(.*?)\n\1$", text, re.S | re.M)
        self.assertIsNotNone(match, text)
        return match.group(2).split("\n")

    def require_subjects(self):
        return self.run_step("Require every provenance subject",
                             {"VERSION": VERSION, "IMAGE": IMAGE, "DIGEST": DIGEST})


class Subjects(Fixture):
    """The preflight: every subject exists, is regular and is not empty."""

    def refused(self, says):
        result = self.require_subjects()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn(says, result.stderr)
        self.assertFalse((self.tmp / "output").exists() and "paths<<" in (self.tmp / "output").read_text(),
                         "a refused preflight hands no subjects to the attestation")

    def test_every_published_file_and_host_binary_is_a_subject(self):
        result = self.require_subjects()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.subjects_output(), self.attached + self.binaries)
        self.assertEqual(len(self.attached + self.binaries), 23)

    def test_a_missing_subject_is_refused(self):
        for name in (f"lexlean-{VERSION}-binaries.tar.gz", "sbom.json", "lexlean.crate",
                     "bin/x86_64-pc-windows-msvc/lexlean.exe"):
            with self.subTest(name=name):
                data = (self.release / name).read_bytes()
                (self.release / name).unlink()
                self.refused(f"release/{name} is missing")
                (self.release / name).write_bytes(data)

    def test_an_empty_subject_is_refused(self):
        for name in ("checksums.txt", "vv-evidence.txt", "bin/aarch64-apple-darwin/lexlean"):
            with self.subTest(name=name):
                data = (self.release / name).read_bytes()
                (self.release / name).write_bytes(b"")
                self.refused(f"release/{name} is empty")
                (self.release / name).write_bytes(data)

    def test_a_symbolic_link_is_not_a_subject(self):
        target = self.tmp / "elsewhere"
        target.write_text("not the assembled bytes\n")
        (self.release / "release-check.txt").unlink()
        (self.release / "release-check.txt").symlink_to(target)
        self.refused("release/release-check.txt is a symbolic link")

    def test_a_directory_is_not_a_subject(self):
        (self.release / "sbom.json").unlink()
        (self.release / "sbom.json").mkdir()
        self.refused("release/sbom.json is not a regular file")

    def test_an_assembled_file_that_is_not_a_subject_is_refused(self):
        (self.release / "extra-asset.txt").write_text("unattested\n")
        self.refused("release/extra-asset.txt is assembled but is not a subject")

    def test_a_host_directory_holds_only_its_binary(self):
        (self.release / "bin/x86_64-apple-darwin/lexlean.dSYM").write_text("x\n")
        self.refused("release/bin/x86_64-apple-darwin holds")

    def test_the_image_subject_is_a_digest_of_the_lexlean_image(self):
        for image, digest, says in (
            (IMAGE, "sha256:" + "ab" * 31, "is not a sha256 image digest"),
            (IMAGE, "", "is not a sha256 image digest"),
            ("ghcr.io/uor-foundation/other", DIGEST, "is not ghcr.io/<owner>/lexlean"),
        ):
            with self.subTest(image=image, digest=digest):
                result = self.run_step("Require every provenance subject",
                                       {"VERSION": VERSION, "IMAGE": image, "DIGEST": digest})
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(says, result.stderr)


class Statement(Fixture):
    """The statement check: the artifact's digest, under this repository's
    release workflow, at this tag and commit, on a GitHub-hosted runner."""

    def setUp(self):
        super().setUp()
        self.asset = self.release / f"lexlean-{VERSION}-binaries.tar.gz"
        self.good = statement([(self.asset.name, sha256(self.asset)),
                               ("sbom.json", sha256(self.release / "sbom.json"))])

    def check(self, *bodies, raw=None, artifact=None):
        path = self.tmp / "bundle.jsonl"
        path.write_text(raw if raw is not None else
                        "".join(json.dumps(bundle(body)) + "\n" for body in bodies))
        return subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "check", str(path), "--file", str(artifact or self.asset),
             "--repo", REPO, "--workflow", WORKFLOW, "--ref", REF, "--commit", COMMIT],
            capture_output=True, text=True)

    def test_the_expected_provenance_binds_the_artifact(self):
        result = self.check(self.good)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f"binds sha256 {sha256(self.asset)}", result.stdout)

    def test_a_tampered_artifact_fails_on_its_digest(self):
        self.asset.write_bytes(b"tampered\n")
        result = self.check(self.good)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(f"no subject has sha256 {sha256(self.asset)}", result.stderr)

    def test_a_swapped_attestation_fails_naming_what_differs(self):
        digest = [(self.asset.name, sha256(self.asset))]
        for body, says in (
            (statement(digest, repo="someone/lexlean"),
             "its workflow repository is 'https://github.com/someone/lexlean'"),
            (statement(digest, workflow=".github/workflows/ci.yml"),
             "its workflow path is '.github/workflows/ci.yml'"),
            (statement(digest, ref="refs/tags/v0.4.8"), "its workflow ref is 'refs/tags/v0.4.8'"),
            (statement(digest, ref="refs/heads/release/v0.4"),
             "its workflow ref is 'refs/heads/release/v0.4'"),
            (statement(digest, commit="2" * 40), f"its source commit is '{'2' * 40}'"),
            (statement(digest, runner="self-hosted"), "its runner environment is 'self-hosted'"),
            (statement(digest, predicate_type="https://spdx.dev/Document/v2.3"),
             "its predicate type is 'https://spdx.dev/Document/v2.3'"),
            (statement(digest, builder=f"https://github.com/{REPO}/.github/workflows/other.yml@{REF}"),
             "its builder is"),
            (statement([("sbom.json", sha256(self.release / "sbom.json"))]),
             f"no subject has sha256 {sha256(self.asset)} (its subjects: sbom.json)"),
        ):
            with self.subTest(says=says):
                result = self.check(body)
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn("no attestation binds the artifact", result.stderr)
                self.assertIn(says, result.stderr)

    def test_one_matching_attestation_among_others_is_enough_and_each_refusal_is_named(self):
        other = statement([(self.asset.name, sha256(self.asset))], ref="refs/tags/v0.4.8")
        self.assertEqual(self.check(other, self.good).returncode, 0)
        result = self.check(other, statement([(self.asset.name, sha256(self.asset))], commit="3" * 40))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("attestation 1: its workflow ref is 'refs/tags/v0.4.8'", result.stderr)
        self.assertIn("attestation 2: its source commit is", result.stderr)

    def test_the_downloaded_and_the_action_bundle_forms_are_read(self):
        wrapped = json.dumps({"bundle": bundle(self.good), "repository_id": 1}) + "\n"
        self.assertEqual(self.check(raw=wrapped).returncode, 0)
        self.assertEqual(self.check(raw=json.dumps(bundle(self.good))).returncode, 0)

    def test_an_unreadable_bundle_is_refused(self):
        not_in_toto = bundle(self.good)
        not_in_toto["dsseEnvelope"]["payloadType"] = "text/plain"
        for raw, says in (
            ("", "the bundle file is empty"),
            ("{not json\n", "is not JSON"),
            (json.dumps({"messageSignature": {}}), "carries no DSSE envelope"),
            (json.dumps(not_in_toto), "its payload type is 'text/plain'"),
        ):
            with self.subTest(says=says):
                result = self.check(raw=raw)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(says, result.stderr)

    def test_a_symbolic_link_artifact_is_refused(self):
        link = self.tmp / "link.tar.gz"
        link.symlink_to(self.asset)
        result = self.check(self.good, artifact=link)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("is not a regular file", result.stderr)


class Verification(Fixture):
    """The verification step, with a stub `gh` for the signature check."""

    def setUp(self):
        super().setUp()
        self.assertEqual(self.require_subjects().returncode, 0)
        self.subjects = self.subjects_output()
        self.index = self.work / "downloaded/image-index/index.json"
        self.index.parent.mkdir(parents=True)
        self.index.write_bytes(IMAGE_INDEX)
        self.stub("gh", """if [ "$3" = "downloaded/image-index/index.json" ]; then
  [ "${GH_IMAGE_STATUS:-0}" = 0 ] || exit "$GH_IMAGE_STATUS"
else
  [ "${GH_VERIFY_STATUS:-0}" = 0 ] || exit "$GH_VERIFY_STATUS"
fi
python3 - "$5" <<'PY_STUB'
import base64, json, os, sys
with open(sys.argv[1]) as handle:
    body = json.loads(base64.b64decode(json.load(handle)["dsseEnvelope"]["payload"]))
uri = f"https://github.com/{os.environ['GITHUB_REPOSITORY']}/actions/runs/{os.environ['GITHUB_RUN_ID']}/attempts/{os.environ['GITHUB_RUN_ATTEMPT']}"
uri = os.environ.get("GH_CERT_INVOCATION", uri)
print(json.dumps([{"verificationResult": {"statement": body,
                 "signature": {"certificate": {"runInvocationURI": uri}}}}]))
PY_STUB
exit "${GH_STATUS_AFTER_OUTPUT:-0}"
""")

    def write_bundle(self, name, body):
        path = self.tmp / name
        path.write_text(json.dumps(bundle(body)) + "\n")
        return path

    def verify(self, files_body=None, image_body=None, subjects=None, gh_status="0", image_status="0",
               cert_invocation=INVOCATION, status_after_output="0"):
        files = self.write_bundle("files.json", files_body or statement(
            [(Path(s).name, sha256(self.work / s)) for s in self.subjects]))
        image = self.write_bundle("image.json", image_body or statement(
            [(IMAGE, DIGEST.removeprefix("sha256:"))]))
        return self.run_step("Verify the attestations as a consumer would", {
            "GH_TOKEN": "stub",
            "SUBJECTS": "\n".join(self.subjects if subjects is None else subjects),
            "BUNDLE": str(files),
            "IMAGE_BUNDLE": str(image),
            "DIGEST": DIGEST,
            "GH_VERIFY_STATUS": gh_status,
            "GH_IMAGE_STATUS": image_status,
            "GH_CERT_INVOCATION": cert_invocation,
            "GH_STATUS_AFTER_OUTPUT": status_after_output,
        })

    def test_every_subject_is_verified_against_repository_workflow_tag_and_commit(self):
        result = self.verify()
        self.assertEqual(result.returncode, 0, result.stderr)
        calls = self.calls_of("gh")
        self.assertEqual(len(calls), 24)
        self.assertEqual(calls[-1], (
            f"attestation verify downloaded/image-index/index.json --bundle {self.tmp / 'image.json'} --repo {REPO} "
            f"--signer-workflow {REPO}/{WORKFLOW} --source-ref {REF} --source-digest {COMMIT} "
            "--deny-self-hosted-runners --format json"))
        for subject, call in zip(self.subjects, calls):
            self.assertEqual(call, (
                f"attestation verify {subject} --bundle {self.tmp / 'files.json'} --repo {REPO} "
                f"--signer-workflow {REPO}/{WORKFLOW} --source-ref {REF} --source-digest {COMMIT} "
                "--deny-self-hosted-runners --format json"))

    def test_a_failed_signature_verification_stops_the_release(self):
        result = self.verify(gh_status="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(len(self.calls_of("gh")), 1, "the first refusal ends the step")

    def test_failed_crypto_exit_after_matching_json_is_refused(self):
        result = self.verify(status_after_output="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(len(self.calls_of("gh")), 1, "pipefail stops after first signature failure")

    def test_image_signature_refusal_stops_the_release(self):
        result = self.verify(image_status="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(len(self.calls_of("gh")), 24)
        self.assertIn("downloaded/image-index/index.json", self.calls_of("gh")[-1])

    def test_image_index_transport_is_digest_bound(self):
        self.index.write_bytes(b"changed")
        result = self.verify()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("downloaded image index does not match its digest", result.stdout)
        self.assertEqual(len(self.calls_of("gh")), 23)

    def test_image_index_must_be_regular_and_nonempty(self):
        for kind in ("missing", "empty", "symlink"):
            with self.subTest(kind=kind):
                self.index.unlink(missing_ok=True)
                if kind == "empty":
                    self.index.touch()
                elif kind == "symlink":
                    target = self.tmp / "index.json"
                    target.write_bytes(IMAGE_INDEX)
                    self.index.symlink_to(target)
                result = self.verify()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("missing or unsafe image index", result.stdout)

    def test_a_swapped_bundle_stops_the_release_even_past_the_signature_check(self):
        all_subjects = [(Path(s).name, sha256(self.work / s)) for s in self.subjects]
        for body, says in (
            (statement(all_subjects, ref="refs/tags/v0.4.8"), "its workflow ref is"),
            # A statement of another repository whose invocation was left
            # pointing here reaches the repository check; one that names its
            # own invocation is refused before it, by the invocation binding.
            (statement(all_subjects, repo="someone/lexlean",
                       invocation=f"https://github.com/{REPO}/actions/runs/{RUN_ID}/attempts/{ATTEMPT}"),
             "its workflow repository is"),
            (statement(all_subjects, repo="someone/lexlean"), "statement invocation is"),
        ):
            with self.subTest(says=says):
                result = self.verify(files_body=body)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(says, result.stderr)
        result = self.verify(image_body=statement([(IMAGE, "cd" * 32)]))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(f"no subject has sha256 {DIGEST.removeprefix('sha256:')}", result.stderr)

    def test_same_source_and_digest_from_another_invocation_is_refused(self):
        subjects = [(Path(s).name, sha256(self.work / s)) for s in self.subjects]
        for invocation in (INVOCATION.replace("/42/", "/41/"), INVOCATION[:-1] + "1"):
            with self.subTest(invocation=invocation):
                result = self.verify(files_body=statement(subjects, invocation=invocation))
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("statement invocation", result.stderr)
                result = self.verify(cert_invocation=invocation)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("certificate invocation", result.stderr)
                result = self.verify(image_body=statement(
                    [(IMAGE, DIGEST.removeprefix("sha256:"))], invocation=invocation))
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("statement invocation", result.stderr)

    def test_unverified_and_cross_record_invocation_matches_are_refused(self):
        body = statement([(IMAGE, DIGEST.removeprefix("sha256:"))])
        wrong = INVOCATION[:-1] + "1"
        other = statement([(IMAGE, DIGEST.removeprefix("sha256:"))], invocation=wrong)
        def verified(s, uri):
            return {"verificationResult": {"statement": s,
                    "signature": {"certificate": {"runInvocationURI": uri}}}}
        check = lambda results: provenance.verified_invocation(
            results, INVOCATION, DIGEST.removeprefix("sha256:"), REPO, WORKFLOW, REF, COMMIT)
        self.assertIn(INVOCATION, check([verified(body, INVOCATION)]))
        for results in ([], [verified(body, wrong), {"attestation": bundle(body)}],
                        [verified(body, wrong), verified(other, INVOCATION)]):
            with self.subTest(results=results), self.assertRaises(provenance.Refused):
                check(results)

    def test_an_artifact_changed_after_attestation_stops_the_release(self):
        body = statement([(Path(s).name, sha256(self.work / s)) for s in self.subjects])
        (self.release / "sbom.json").write_text("swapped after attestation\n")
        result = self.verify(files_body=body)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(f"no subject has sha256 {sha256(self.release / 'sbom.json')}", result.stderr)

    def test_fewer_subjects_than_the_release_attests_stop_the_release(self):
        for subjects in ([], self.subjects[:-1]):
            with self.subTest(count=len(subjects)):
                result = self.verify(subjects=subjects)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(f"verified {len(subjects)} provenance subjects, not the 23", result.stdout)


class Workflow(unittest.TestCase):
    """The order, permissions and failure semantics of the publish job."""

    def setUp(self):
        self.text = RELEASE.read_text(encoding="utf-8")

    def test_the_publish_job_has_exactly_the_permissions_it_uses(self):
        self.assertIn("\npermissions:\n  contents: read\n", self.text)
        publish = job(self.text, "publish")
        self.assertIn("    permissions:\n      contents: write\n      id-token: write\n"
                      "      attestations: write\n    runs-on:", publish)
        for name in ("identity", "crate", "gate", "binaries", "lean-wasm", "image", "manifest"):
            self.assertNotIn("attestations:", job(self.text, name), name)

    def test_every_action_is_pinned_by_full_commit(self):
        uses = re.findall(r"^\s*(?:- )?uses: (\S+)", self.text, re.M)
        self.assertTrue(uses)
        for action in uses:
            if action.startswith("./"):
                continue
            self.assertRegex(action, r"@[0-9a-f]{40}$", action)
        attest = [step for step in publish_steps(self.text) if step.get("uses", "").startswith("actions/attest@")]
        self.assertEqual([step["uses"] for step in attest], [PIN, PIN])
        self.assertEqual(by_name(attest, PROVENANCE_STEPS[1])["text"].count(
            "subject-path: ${{ steps.subjects.outputs.paths }}"), 1)
        image = by_name(attest, PROVENANCE_STEPS[2])["text"]
        self.assertIn("subject-name: ${{ needs.identity.outputs.image }}", image)
        self.assertIn("subject-digest: ${{ needs.manifest.outputs.digest }}", image)
        self.assertNotIn("push-to-registry", image)

    def test_provenance_follows_acceptance_and_precedes_publication(self):
        names = [step.get("name") for step in publish_steps(self.text)]
        order = ["Read the release criterion over the assembled set",
                 "Collect the host binaries as one asset",
                 "Checksum every assembled file",
                 "The crate cargo would upload is the crate this release attaches",
                 *PROVENANCE_STEPS,
                 "Decide how the upload is authorised",
                 *PUBLICATION_STEPS]
        positions = [names.index(name) for name in order]
        self.assertEqual(positions, sorted(positions), names)
        self.assertEqual(names[-1], "Publish")
        needs = re.search(r"^    needs: \[(.*)\]$", job(self.text, "publish"), re.M).group(1)
        self.assertIn("gate", needs.split(", "))
        self.assertEqual(self.text.count("gh release create"), 1)
        self.assertEqual(self.text.count("cargo publish --locked --package lexlean"), 1)

    def test_a_failed_provenance_step_runs_no_publication_step(self):
        """GitHub runs a step after a failure only when its `if` calls a
        status function; nothing in the job may opt out of failing."""
        all_steps = publish_steps(self.text)
        self.assertNotIn("continue-on-error", job(self.text, "publish"))
        names = [step.get("name") for step in all_steps]
        for failed in PROVENANCE_STEPS:
            self.assertNotIn("if", by_name(all_steps, failed), failed)
            after = all_steps[names.index(failed) + 1:]
            running = [step["name"] for step in after
                       if re.search(r"\b(always|failure|cancelled)\(\)", step.get("if", ""))]
            self.assertEqual(running, [], f"{running} would run after {failed!r} failed")
            self.assertTrue(set(PUBLICATION_STEPS) <= {step.get("name") for step in after})

    def test_the_published_assets_are_exactly_the_attested_ones(self):
        publish = by_name(publish_steps(self.text), "Publish")["run"]
        create = publish[publish.index("gh release create"):]
        create = create[:create.index("\necho ")]
        assets = re.findall(r'"?(release/[^"\s\\]+)"?', create)
        self.assertEqual(assets, [f"release/{name.format(version='${VERSION}')}"
                                  for name in provenance.ATTACHED])
        verify = by_name(publish_steps(self.text), PROVENANCE_STEPS[3])["run"]
        count = len(provenance.ATTACHED) + len(provenance.HOST_TARGETS)
        self.assertIn(f'if [ "$verified" -ne {count} ]; then', verify)


class Notes(Fixture):
    """The Publish step, run with a stub `gh`, and the commands it prints."""

    def publish(self):
        self.stub("gh", 'if [ "$1 $2" = "release create" ]; then cp notes.md "$NOTES_COPY"; fi\n')
        return self.run_step("Publish", {
            "GH_TOKEN": "stub", "IMAGE": IMAGE, "VERSION": VERSION, "DIGEST": DIGEST,
            "NOTES_COPY": str(self.tmp / "notes.md")})

    def test_the_release_attaches_what_it_attested_and_says_how_to_verify_it(self):
        result = self.publish()
        self.assertEqual(result.returncode, 0, result.stderr)
        (call,) = self.calls_of("gh")
        attached = call.split(" --verify-tag ")[1].split()
        self.assertEqual(attached, self.attached)
        notes = (self.tmp / "notes.md").read_text()
        for needle in (
            "### Release-assembly provenance",
            f"Assembly invocation: {INVOCATION}",
            "independently confirm the assembly invocation",
            "They require the certificate and the verified statement",
            f"repo={REPO}", f"tag=v{VERSION}",
            'gh attestation verify "$1" --repo "$repo" \\',
            '--signer-workflow "$repo/.github/workflows/release.yml" \\',
            '--source-ref "refs/tags/$tag" --source-digest "$source_commit" \\',
            "--deny-self-hosted-runners",
            "for asset in " + " ".join(Path(a).name for a in self.attached) + '; do verify "$asset"; done',
            f"verify oci://{IMAGE}@{DIGEST}",
            "not\na signature from each native builder",
            "no Authenticode",
            "no Apple Developer ID signature or notarization: platform code\nsigning is not supported and not tracked",
            "Nor does it establish that any Lean\nproof is valid",
        ):
            self.assertIn(needle, notes)

    def test_the_printed_commands_verify_every_asset_against_the_pinned_commit(self):
        self.assertEqual(self.publish().returncode, 0)
        notes = (self.tmp / "notes.md").read_text()
        snippet = re.search(r"```bash\n(.*?)```", notes, re.S).group(1)
        consumer = self.tmp / "consumer"
        consumer.mkdir()
        for asset in self.attached:
            shutil.copy(self.work / asset, consumer)
        shutil.copytree(self.release / "bin", consumer / "bin")
        (consumer / "verify.sh").write_text(snippet)
        Path(f"{self.calls}.gh").unlink()
        self.stub("gh", "")
        self.stub("tar", "")
        tag = f"refs/tags/v{VERSION}"
        for lines, expected in (
            # An annotated tag lists the tag object, then the commit it peels to.
            (f"{'9' * 40}\\t{tag}\\n{COMMIT}\\t{tag}^{{}}\\n", COMMIT),
            (f"{COMMIT}\\t{tag}\\n", COMMIT),
            ("", None),
        ):
            with self.subTest(lines=lines):
                self.stub("git", f"printf '{lines}'\n")
                Path(f"{self.calls}.gh").unlink(missing_ok=True)
                result = subprocess.run(["bash", "verify.sh"], cwd=consumer, capture_output=True, text=True,
                                        env={"PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}"})
                if expected is None:
                    self.assertNotEqual(result.returncode, 0, "no tag, no unpinned verification")
                    self.assertEqual(self.calls_of("gh"), [])
                    continue
                self.assertEqual(result.returncode, 0, result.stderr)
                verified = [call.split()[2] for call in self.calls_of("gh")]
                self.assertEqual(verified, [Path(a).name for a in self.attached] + sorted(
                    a.removeprefix("release/") for a in self.binaries if a.endswith("/lexlean")) + [
                    "bin/x86_64-pc-windows-msvc/lexlean.exe", f"oci://{IMAGE}@{DIGEST}"])
                for call in self.calls_of("gh"):
                    self.assertTrue(call.endswith(
                        f"--repo {REPO} --signer-workflow {REPO}/{WORKFLOW} --source-ref {tag} "
                        f"--source-digest {expected} --deny-self-hosted-runners"), call)


if __name__ == "__main__":
    unittest.main()
