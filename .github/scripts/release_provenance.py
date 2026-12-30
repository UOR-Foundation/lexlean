#!/usr/bin/env python3
"""The release's provenance subjects and the reading of its attestations (#583).

release.yml attests the final release assembly with GitHub's OIDC-backed
SLSA provenance (`actions/attest`) after the release criterion has been read
and before anything is published. This script holds the two decisions of that
step that can be run against planted inputs without GitHub or Sigstore:

    release_provenance.py subjects RELEASE_DIR VERSION
        Print every provenance subject, one path per line: each file the
        GitHub Release attaches and each host binary inside the binaries
        archive. Refused, naming the path, when a subject is missing, is not a
        regular file (a symbolic link included) or is empty, when RELEASE_DIR
        holds a file the list does not name (an asset nobody attests), or
        when a host directory holds anything but its one binary.

    release_provenance.py image IMAGE DIGEST
        Refused unless IMAGE is `ghcr.io/<owner>/lexlean` and DIGEST is a
        SHA-256 image digest: the subject of the container image attestation.

    release_provenance.py check BUNDLE (--file PATH | --sha256 HEX)
            --repo OWNER/REPO --workflow PATH --ref REF --commit SHA
        Read every attestation in BUNDLE (a Sigstore bundle, JSON Lines of
        them as `gh attestation download` writes, or records carrying a
        `bundle`) and pass when one is SLSA provenance from a GitHub-hosted
        run of WORKFLOW in REPO at REF and COMMIT whose subjects include the
        artifact's SHA-256. Otherwise each attestation's refusal is named:
        the digest it lacks, or the repository, workflow, ref, commit,
        builder, or runner it names instead.

`check` reads the in-toto statement and does not verify its signature: that
is `gh attestation verify`, which checks the Sigstore certificate against the
same repository, workflow, ref and commit. The standalone check gives a
diagnostic only; release.yml uses check-verified on the direct successful
cryptographic verifier output, rather than trusting a separately read bundle.

    release_provenance.py check-verified (--file PATH | --sha256 HEX)
            --repo OWNER/REPO --workflow PATH --ref REF --commit SHA
            --run ID --attempt N
        Consume the direct JSON output of successful gh attestation verify.
        Require the signing certificate's runInvocationURI and that same
        verified statement's invocationId to equal the expected invocation.
        This is additional policy enforcement, not signature verification.
        Untrusted bundle contents are not an accepted input to this command.

Standard library only; no network access and no shell interpolation.
"""
import argparse
import base64
import hashlib
import json
import re
import stat
import sys
from pathlib import Path

HOST_TARGETS = (
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
)
# What `gh release create` attaches, in its order. A file of the release
# directory that is not here is refused rather than published unattested.
ATTACHED = (
    "checksums.txt",
    "release-identity.json",
    "MANIFEST.sha256",
    "lexlean.crate",
    "sbom.json",
    "vv-evidence.txt",
    "release-check.txt",
    "version-output.txt",
    "compiler-semantics-id.txt",
    "CONFORMANCE.md",
    "ERRORS.md",
    "SPEC.md",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "lexlean-{version}-binaries.tar.gz",
    "lexlean-{version}-lean-wasm.tar.gz",
    "lexlean-{version}.wasm.gz",
    "lean-wasm.json",
)
VERSION = re.compile(r"\A[0-9]+\.[0-9]+\.[0-9]+\Z")
IMAGE = re.compile(r"\Aghcr\.io/[a-z0-9](?:[a-z0-9._-]*[a-z0-9])?/lexlean\Z")
SHA256 = re.compile(r"\A[0-9a-f]{64}\Z")
COMMIT = re.compile(r"\A[0-9a-f]{40}\Z")
REPO = re.compile(r"\A[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\Z")
TAG_REF = re.compile(r"\Arefs/tags/v[0-9]+\.[0-9]+\.[0-9]+\Z")
DSSE_IN_TOTO = "application/vnd.in-toto+json"
STATEMENT_V1 = "https://in-toto.io/Statement/v1"
SLSA_V1 = "https://slsa.dev/provenance/v1"
GITHUB_BUILD_TYPE = "https://actions.github.io/buildtypes/workflow/v1"
SERVER = "https://github.com"


class Refused(Exception):
    pass


def binary_name(target):
    return "lexlean.exe" if "windows" in target else "lexlean"


def subject_names(version):
    if not VERSION.match(version):
        raise Refused(f"subjects: {version!r} is not a release version")
    attached = [name.format(version=version) for name in ATTACHED]
    binaries = [f"bin/{target}/{binary_name(target)}" for target in HOST_TARGETS]
    return attached, binaries


def regular_nonempty(path, shown):
    try:
        mode = path.lstat()
    except FileNotFoundError:
        raise Refused(f"subjects: {shown} is missing") from None
    if stat.S_ISLNK(mode.st_mode):
        raise Refused(f"subjects: {shown} is a symbolic link, not a regular file")
    if not stat.S_ISREG(mode.st_mode):
        raise Refused(f"subjects: {shown} is not a regular file")
    if mode.st_size == 0:
        raise Refused(f"subjects: {shown} is empty")


def subjects(release, version):
    release = Path(release)
    attached, binaries = subject_names(version)
    if not release.is_dir() or release.is_symlink():
        raise Refused(f"subjects: {release} is not a directory")
    for name in attached + binaries:
        regular_nonempty(release / name, f"{release.name}/{name}")
    # Everything assembled is published, so everything assembled is attested:
    # an extra file here is an asset someone added without a subject.
    for entry in sorted(release.iterdir()):
        if entry.name == "bin":
            continue
        if entry.name not in attached:
            raise Refused(f"subjects: {release.name}/{entry.name} is assembled but is not a subject")
    bin_dir = release / "bin"
    if bin_dir.is_symlink() or not bin_dir.is_dir():
        raise Refused(f"subjects: {release.name}/bin is not a directory")
    for entry in sorted(bin_dir.iterdir()):
        if entry.name not in HOST_TARGETS or entry.is_symlink() or not entry.is_dir():
            raise Refused(f"subjects: {release.name}/bin/{entry.name} is not a host directory")
        inside = sorted(child.name for child in entry.iterdir())
        if inside != [binary_name(entry.name)]:
            raise Refused(f"subjects: {release.name}/bin/{entry.name} holds {inside}, not its one binary")
    return [f"{release.as_posix()}/{name}" for name in attached + binaries]


def image(name, digest):
    if not IMAGE.match(name):
        raise Refused(f"image: {name!r} is not ghcr.io/<owner>/lexlean")
    if not (digest.startswith("sha256:") and SHA256.match(digest[len("sha256:"):])):
        raise Refused(f"image: {digest!r} is not a sha256 image digest")


def records(text):
    """Every bundle in BUNDLE: one JSON document, or JSON Lines of them."""
    text = text.strip()
    if not text:
        raise Refused("check: the bundle file is empty")
    try:
        documents = [json.loads(text)]
    except json.JSONDecodeError:
        documents = []
        for number, line in enumerate(text.splitlines(), 1):
            if not line.strip():
                continue
            try:
                documents.append(json.loads(line))
            except json.JSONDecodeError as error:
                raise Refused(f"check: line {number} of the bundle is not JSON: {error.msg}") from None
    bundles = []
    for document in documents:
        for item in document if isinstance(document, list) else [document]:
            if isinstance(item, dict) and isinstance(item.get("bundle"), dict):
                item = item["bundle"]
            bundles.append(item)
    return bundles


def statement(bundle):
    if not isinstance(bundle, dict) or not isinstance(bundle.get("dsseEnvelope"), dict):
        raise Refused("it carries no DSSE envelope")
    envelope = bundle["dsseEnvelope"]
    if envelope.get("payloadType") != DSSE_IN_TOTO:
        raise Refused(f"its payload type is {envelope.get('payloadType')!r}, not {DSSE_IN_TOTO}")
    try:
        body = json.loads(base64.b64decode(envelope.get("payload", ""), validate=True))
    except (ValueError, TypeError):
        raise Refused("its payload is not base64-encoded JSON") from None
    if not isinstance(body, dict) or body.get("_type") != STATEMENT_V1:
        raise Refused(f"it is not an in-toto {STATEMENT_V1} statement")
    return body


def field(value, *keys):
    for key in keys:
        if isinstance(key, int):
            if not isinstance(value, list) or len(value) <= key:
                return None
        elif not isinstance(value, dict):
            return None
        value = value[key] if isinstance(key, int) else value.get(key)
    return value


def judge(body, sha256, repo, workflow, ref, commit):
    """None when the statement is the expected provenance of the artifact,
    otherwise the first reason it is not, in the order a reader asks."""
    digests = [field(subject, "digest", "sha256") for subject in body.get("subject") or []]
    if sha256 not in digests:
        names = ", ".join(str(field(s, "name")) for s in body.get("subject") or []) or "none"
        return f"no subject has sha256 {sha256} (its subjects: {names})"
    if body.get("predicateType") != SLSA_V1:
        return f"its predicate type is {body.get('predicateType')!r}, not {SLSA_V1}"
    predicate = body.get("predicate")
    if field(predicate, "buildDefinition", "buildType") != GITHUB_BUILD_TYPE:
        return f"its build type is {field(predicate, 'buildDefinition', 'buildType')!r}, not {GITHUB_BUILD_TYPE}"
    workflow_params = field(predicate, "buildDefinition", "externalParameters", "workflow")
    expected = {
        "repository": f"{SERVER}/{repo}",
        "path": workflow,
        "ref": ref,
    }
    for key, wanted in expected.items():
        found = field(workflow_params, key)
        if found != wanted:
            return f"its workflow {key} is {found!r}, not {wanted!r}"
    found_commit = field(predicate, "buildDefinition", "resolvedDependencies", 0, "digest", "gitCommit")
    if found_commit != commit:
        return f"its source commit is {found_commit!r}, not {commit!r}"
    found_uri = field(predicate, "buildDefinition", "resolvedDependencies", 0, "uri")
    if found_uri != f"git+{SERVER}/{repo}@{ref}":
        return f"its source is {found_uri!r}, not 'git+{SERVER}/{repo}@{ref}'"
    builder = field(predicate, "runDetails", "builder", "id")
    if builder != f"{SERVER}/{repo}/{workflow}@{ref}":
        return f"its builder is {builder!r}, not '{SERVER}/{repo}/{workflow}@{ref}'"
    runner = field(predicate, "buildDefinition", "internalParameters", "github", "runner_environment")
    if runner != "github-hosted":
        return f"its runner environment is {runner!r}, not 'github-hosted'"
    return None


def verified_invocation(results, expected, sha256, repo, workflow, ref, commit):
    """Admit only a verified statement and certificate from the same invocation.

    results must come directly from successful gh attestation verify --format json.
    This function does not perform cryptographic verification itself.
    """
    if not isinstance(results, list) or not results:
        raise Refused("no cryptographically verified attestation result")
    reasons = []
    for index, result in enumerate(results, 1):
        body = field(result, "verificationResult", "statement")
        cert_uri = field(result, "verificationResult", "signature", "certificate", "runInvocationURI")
        if not isinstance(body, dict):
            reason = "missing verified statement"
        elif cert_uri != expected:
            reason = f"certificate invocation is {cert_uri!r}, not {expected!r}"
        else:
            invocation = field(body, "predicate", "runDetails", "metadata", "invocationId")
            if invocation != expected:
                reason = f"statement invocation is {invocation!r}, not {expected!r}"
            else:
                reason = judge(body, sha256, repo, workflow, ref, commit)
                if reason is None:
                    return f"verified attestation {index} binds sha256 {sha256} to {expected}"
        reasons.append(f"attestation {index}: {reason}")
    raise Refused("no verified attestation binds the invocation:\n  " + "\n  ".join(reasons))


def check(bundle_path, sha256, repo, workflow, ref, commit):
    for value, pattern, what in ((sha256, SHA256, "sha256"), (repo, REPO, "repo"),
                                 (ref, TAG_REF, "ref"), (commit, COMMIT, "commit")):
        if not pattern.match(value):
            raise Refused(f"check: --{what} {value!r} is malformed")
    if not workflow.startswith(".github/workflows/") or not workflow.endswith(".yml"):
        raise Refused(f"check: --workflow {workflow!r} is not a workflow path")
    try:
        text = Path(bundle_path).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise Refused(f"check: {bundle_path}: {error}") from None
    reasons = []
    for index, bundle in enumerate(records(text), 1):
        try:
            reason = judge(statement(bundle), sha256, repo, workflow, ref, commit)
        except Refused as refused:
            reason = str(refused)
        if reason is None:
            return f"attestation {index} binds sha256 {sha256} to {repo} {workflow} at {ref} ({commit})"
        reasons.append(f"attestation {index}: {reason}")
    if not reasons:
        raise Refused("check: the bundle holds no attestation")
    raise Refused("check: no attestation binds the artifact:\n  " + "\n  ".join(reasons))


def file_sha256(path):
    target = Path(path)
    if target.is_symlink() or not target.is_file():
        raise Refused(f"check: {path} is not a regular file")
    digest = hashlib.sha256()
    with target.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    listing = commands.add_parser("subjects")
    listing.add_argument("release")
    listing.add_argument("version")
    oci = commands.add_parser("image")
    oci.add_argument("name")
    oci.add_argument("digest")
    reading = commands.add_parser("check")
    reading.add_argument("bundle")
    artifact = reading.add_mutually_exclusive_group(required=True)
    artifact.add_argument("--file")
    artifact.add_argument("--sha256")
    for name in ("--repo", "--workflow", "--ref", "--commit"):
        reading.add_argument(name, required=True)
    verified = commands.add_parser("check-verified")
    artifact = verified.add_mutually_exclusive_group(required=True)
    artifact.add_argument("--file")
    artifact.add_argument("--sha256")
    for name in ("--repo", "--workflow", "--ref", "--commit", "--run", "--attempt"):
        verified.add_argument(name, required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "subjects":
            print("\n".join(subjects(args.release, args.version)))
        elif args.command == "image":
            image(args.name, args.digest)
            print(f"{args.name}@{args.digest}")
        elif args.command == "check-verified":
            sha256 = file_sha256(args.file) if args.file else args.sha256
            if (not SHA256.fullmatch(sha256) or not REPO.fullmatch(args.repo)
                    or not COMMIT.fullmatch(args.commit)
                    or not re.fullmatch(r"[1-9][0-9]*", args.run)
                    or not re.fullmatch(r"[1-9][0-9]*", args.attempt)):
                raise Refused("check-verified: malformed expected identity")
            expected = f"{SERVER}/{args.repo}/actions/runs/{args.run}/attempts/{args.attempt}"
            # This input is the live output of the cryptographic verifier, not
            # an attestation bundle or an independently supplied JSON file.
            try:
                raw = sys.stdin.read(16 * 1024 * 1024 + 1)
                if len(raw) > 16 * 1024 * 1024:
                    raise Refused("check-verified: oversized verification output")
                results = json.loads(raw)
            except (ValueError, UnicodeError) as error:
                raise Refused(f"check-verified: invalid verification output: {error}") from None
            print(verified_invocation(results, expected, sha256, args.repo,
                                      args.workflow, args.ref, args.commit))
        else:
            sha256 = file_sha256(args.file) if args.file else args.sha256
            print(check(args.bundle, sha256, args.repo, args.workflow, args.ref, args.commit))
    except Refused as refused:
        print(f"::error::{refused}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
