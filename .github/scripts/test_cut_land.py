"""cut.yml's `land` step, run for real (the `release-lines` ruleset).

The step is read out of cut.yml and run against a local bare remote. A stub
`gh` stands in for GitHub:
- it lists the pull request;
- it answers the `repro` check run;
- it merges the pull request the way GitHub does: a merge commit of the head
  on the line, refused unless `sha` names the head.

Each test exercises one rule of the step with the step's own code.

`ReusableOutputs` checks the hand-off into those jobs: every output a caller
reads from a job that calls a local reusable workflow is declared by that
workflow, mapped by one of its jobs, and taken from a step that exists and
writes it (#673).
"""
from pathlib import Path
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import textwrap
import unittest

ROOT = Path(__file__).resolve().parents[2]
CUT = ROOT / ".github/workflows/cut.yml"
WORKFLOWS = ROOT / ".github/workflows"


def land_script():
    """The `run: |` block of the one step named "Merge the pull request at the
    verified head", dedented: read as text, since the honesty job has no YAML
    library."""
    lines = CUT.read_text(encoding="utf-8").split("\n")
    starts = [i for i, line in enumerate(lines)
              if line == "      - name: Merge the pull request at the verified head"]
    assert len(starts) == 1, "one merge step"
    run = next(i for i in range(starts[0], len(lines)) if lines[i] == "        run: |")
    body = []
    for line in lines[run + 1:]:
        if line and not line.startswith("          "):
            break
        body.append(line[10:])
    return "\n".join(body).rstrip("\n") + "\n"


@unittest.skipUnless(shutil.which("bash") and shutil.which("git"), "needs bash and git")
class Land(unittest.TestCase):
    def setUp(self):
        self.script = land_script()
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.remote = self.tmp / "remote.git"
        self.work = self.tmp / "work"
        self.git(self.tmp, "init", "-q", "--bare", str(self.remote))
        self.git(self.tmp, "clone", "-q", str(self.remote), str(self.work))
        for key, value in (("user.email", "cut@example.invalid"), ("user.name", "cut"),
                           ("core.autocrlf", "false")):
            self.git(self.work, "config", key, value)
        (self.work / "f").write_text("base\n", newline="\n")
        self.git(self.work, "add", "f")
        self.git(self.work, "commit", "-qm", "base")
        self.git(self.work, "push", "-q", "origin", "HEAD:refs/heads/release/v0.4")
        self.base = self.git(self.work, "rev-parse", "HEAD")
        (self.work / "f").write_text("cut\n", newline="\n")
        self.git(self.work, "commit", "-qam", "version")
        self.git(self.work, "push", "-q", "origin", "HEAD:refs/heads/cut/v0.4.9")
        self.head = self.git(self.work, "rev-parse", "HEAD")
        self.state = self.tmp / "state"
        self.state.mkdir()
        self.answer(pr=f"7 release/v0.4 {self.head}", repro="completed success")
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        remote = self.remote.as_posix()
        state = self.state.as_posix()
        # The merge GitHub makes: refused unless `sha` is the pull request's
        # head; a merge commit of the head on the line's tip, pushed there.
        gh = self.bin / "gh"
        gh.write_text(textwrap.dedent(f"""\
            #!/usr/bin/env bash
            set -euo pipefail
            printf '%s\\n' "$*" >> "{state}/calls"
            case "$1 $2" in
              "pr list") cat "{state}/pr" ;;
              "api repos/owner/name/commits/"*) cat "{state}/repro" ;;
              "api -X")
                sha=""; for a in "$@"; do case "$a" in sha=*) sha=${{a#sha=}} ;; esac; done
                head=$(cut -d' ' -f3 "{state}/pr")
                [ "$sha" = "$head" ] || {{ echo "Head branch was modified" >&2; exit 1; }}
                [ ! -e "{state}/refuse" ] || {{ echo "Repository rule violations found" >&2; exit 1; }}
                tmp=$(mktemp -d); git clone -q -b release/v0.4 "{remote}" "$tmp/m"; cd "$tmp/m"
                git -c user.name=gh -c user.email=gh@example.invalid merge -q --no-ff -m merge "origin/cut/v0.4.9" >/dev/null
                if [ -e "{state}/wrong-tree" ]; then echo other > f; git -c user.name=gh -c user.email=gh@example.invalid commit -qam other --amend; fi
                git push -q origin "HEAD:refs/heads/release/v0.4"
                git rev-parse HEAD ;;
              *) echo "gh stand-in: $*" >&2; exit 2 ;;
            esac
            """), newline="\n")
        gh.chmod(gh.stat().st_mode | stat.S_IXUSR)

    def git(self, cwd, *args):
        return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True,
                              text=True).stdout.strip()

    def answer(self, pr=None, repro=None):
        if pr is not None:
            (self.state / "pr").write_text(pr + "\n", newline="\n")
        if repro is not None:
            (self.state / "repro").write_text(repro + "\n", newline="\n")

    def run_land(self, minutes="1"):
        out = self.tmp / "out"
        out.write_text("")
        env = dict(os.environ, PATH=self.bin.as_posix() + os.pathsep + os.environ["PATH"],
                   GH_TOKEN="t", REPO="owner/name", BRANCH="cut/v0.4.9", HEAD_SHA=self.head,
                   REPO_OWNER="owner", REPRO_MINUTES=minutes,
                   GITHUB_OUTPUT=out.as_posix(), GITHUB_STEP_SUMMARY=os.devnull)
        script = self.tmp / "land.sh"
        script.write_text(self.script, newline="\n")
        done = subprocess.run(["bash", script.as_posix()], cwd=self.work, env=env,
                              capture_output=True, text=True)
        return done, out.read_text()

    def line(self):
        return self.git(self.work, "ls-remote", "origin", "refs/heads/release/v0.4").split()[0]

    def calls(self):
        path = self.state / "calls"
        return path.read_text() if path.exists() else ""

    def test_a_verified_head_is_merged_through_the_api_with_its_sha(self):
        done, out = self.run_land()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        merge = self.line()
        self.assertIn(f"merge={merge}", out)
        self.assertIn("line=release/v0.4", out)
        self.assertEqual(self.git(self.work, "rev-parse", f"{merge}^1"), self.base)
        self.assertEqual(self.git(self.work, "rev-parse", f"{merge}^2"), self.head)
        self.assertIn(f"sha={self.head}", self.calls())
        self.assertIn("merge_method=merge", self.calls())
        self.assertNotIn("git push", self.script, "the protected line is merged, never pushed")

    def test_a_head_that_moved_is_not_merged(self):
        self.answer(pr=f"7 release/v0.4 {'0' * 40}")
        done, _ = self.run_land()
        self.assertEqual(done.returncode, 1)
        self.assertIn("where the gate passed", done.stdout)
        self.assertEqual(self.line(), self.base)

    def test_a_line_that_moved_since_the_cut_is_not_merged(self):
        self.git(self.work, "checkout", "-q", self.base)
        (self.work / "g").write_text("other\n", newline="\n")
        self.git(self.work, "add", "g")
        self.git(self.work, "commit", "-qm", "moved")
        self.git(self.work, "push", "-q", "origin", "HEAD:refs/heads/release/v0.4")
        moved = self.line()
        done, _ = self.run_land()
        self.assertEqual(done.returncode, 1)
        self.assertIn("would land a tree the gate did not verify", done.stdout)
        self.assertEqual(self.line(), moved)
        self.assertNotIn("api -X PUT", self.calls())

    def test_a_failed_repro_is_not_merged(self):
        self.answer(repro="completed failure")
        done, _ = self.run_land()
        self.assertEqual(done.returncode, 1)
        self.assertIn("repro on", done.stdout)
        self.assertEqual(self.line(), self.base)
        self.assertNotIn("api -X PUT", self.calls())

    def test_a_repro_with_no_verdict_is_waited_for_and_then_refused(self):
        self.answer(repro="in_progress null")
        done, _ = self.run_land(minutes="0")
        self.assertEqual(done.returncode, 1)
        self.assertIn("has no verdict after 0 minutes", done.stdout)
        self.assertEqual(self.line(), self.base)

    def test_a_merge_the_ruleset_refuses_fails_the_step(self):
        (self.state / "refuse").write_text("")
        done, _ = self.run_land()
        self.assertEqual(done.returncode, 1)
        self.assertEqual(self.line(), self.base)

    def test_a_merge_whose_tree_is_not_the_heads_fails_the_step(self):
        (self.state / "wrong-tree").write_text("")
        done, out = self.run_land()
        self.assertEqual(done.returncode, 1)
        self.assertIn("is not of", done.stdout)
        self.assertNotIn("merge=", out, "tag is not called on it")


def block(lines, at):
    """The lines nested under line `at`: those after it indented deeper, blank
    and comment lines included, up to the first that is not."""
    indent = len(lines[at]) - len(lines[at].lstrip())
    out = []
    for line in lines[at + 1:]:
        bare = line.strip()
        if bare and not bare.startswith("#") and len(line) - len(line.lstrip()) <= indent:
            break
        out.append(line)
    return out


def child(lines, key, indent):
    """The block of the one `key:` at `indent` among `lines`, or None."""
    starts = [i for i, line in enumerate(lines) if line == " " * indent + key + ":"]
    if len(starts) != 1:
        return None
    return block(lines, starts[0])


def mapping(lines, indent):
    """The `name: value` entries at `indent` among `lines`."""
    found = {}
    for line in lines:
        match = re.match(r"^" + " " * indent + r"([A-Za-z0-9_-]+):\s*(.*?)\s*$", line)
        if match:
            found[match.group(1)] = match.group(2)
    return found


EXPR = r"^\$\{\{\s*%s\.([A-Za-z0-9_-]+)\.outputs\.([A-Za-z0-9_-]+)\s*\}\}$"


def wiring_faults(workflows, scripts):
    """Each `needs.<job>.outputs.<key>` a workflow reads, where `<job>` calls a
    local reusable workflow, traced through that workflow; returns the
    references traced and the faults found. Read as text, since the honesty
    job has no YAML library. A called workflow passes on only what its
    `on.workflow_call.outputs` declares, a job only what its `outputs` maps,
    and a step only what it writes under its `id`; a missing link reads as an
    empty string in the caller, which no run reports (#673)."""
    traced, faults = [], []
    for name, text in sorted(workflows.items()):
        lines = text.split("\n")
        jobs = child(lines, "jobs", 0) or []
        calls = {}
        for job in mapping(jobs, 2):
            uses = mapping(child(jobs, job, 2) or [], 4).get("uses", "")
            if uses.startswith("./.github/workflows/"):
                calls[job] = uses[len("./.github/workflows/"):]
        for job, key in sorted(set(re.findall(
                r"needs\.([A-Za-z0-9_-]+)\.outputs\.([A-Za-z0-9_-]+)", text))):
            if job not in calls:
                continue
            where = f"{name}: needs.{job}.outputs.{key} ({calls[job]})"
            traced.append((name, job, key))
            callee = workflows.get(calls[job])
            if callee is None:
                faults.append(f"{where}: no such workflow")
                continue
            clines = callee.split("\n")
            declared = child(child(child(clines, "on", 0) or [], "workflow_call", 2) or [],
                             "outputs", 4)
            entry = child(declared or [], key, 6)
            value = mapping(entry or [], 8).get("value", "")
            link = re.match(EXPR % "jobs", value)
            if not link:
                faults.append(f"{where}: on.workflow_call.outputs.{key} does not name "
                              "jobs.<job>.outputs.<key>")
                continue
            inner, inner_key = link.groups()
            cjobs = child(clines, "jobs", 0) or []
            body = child(cjobs, inner, 2)
            if body is None:
                faults.append(f"{where}: no job {inner}")
                continue
            mapped = mapping(child(body, "outputs", 4) or [], 6).get(inner_key, "")
            step = re.match(EXPR % "steps", mapped)
            if not step:
                faults.append(f"{where}: job {inner} maps no {inner_key} to "
                              "steps.<id>.outputs.<key>")
                continue
            step_id, step_key = step.groups()
            steps = child(body, "steps", 4) or []
            starts = [i for i, line in enumerate(steps) if line.startswith("      - ")]
            found = None
            for n, start in enumerate(starts):
                text_ = "\n".join(steps[start:starts[n + 1] if n + 1 < len(starts) else None])
                if re.search(r"(?m)^(      - |        )id: " + re.escape(step_id) + r"\s*$", text_):
                    found = text_
            if found is None:
                faults.append(f"{where}: job {inner} has no step with id {step_id}")
                continue
            written = found + "".join(scripts.get(path, "") for path in
                                      re.findall(r"\.github/scripts/[A-Za-z0-9_.-]+", found))
            # An `echo "<key>=..." >> <destination>`, not a shell variable of
            # that name, and the destination must be GITHUB_OUTPUT itself or a
            # variable assigned from it in the same text (`out=${GITHUB_OUTPUT...}`
            # or `out="$GITHUB_OUTPUT"`): a write redirected anywhere else leaves
            # the output empty. This reads the supported syntax only; it is not
            # proof of delivery at run time.
            aliases = {"GITHUB_OUTPUT"} | set(re.findall(
                r"(?m)^\s*([A-Za-z_][A-Za-z0-9_]*)=[\"']?\$\{?GITHUB_OUTPUT[}:\"'\s-]", written))
            destinations = re.findall(
                r"(?m)^\s*echo\s+[\"']?" + re.escape(step_key) + r"=.*>>\s*\"?\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?\"?\s*$",
                written)
            if not any(d in aliases for d in destinations):
                faults.append(f"{where}: step {step_id} never writes {step_key}")
    return traced, faults


def repository_workflows():
    workflows = {path.name: path.read_text(encoding="utf-8")
                 for path in WORKFLOWS.glob("*.yml")}
    scripts = {".github/scripts/" + path.name: path.read_text(encoding="utf-8")
               for path in (ROOT / ".github/scripts").iterdir() if path.is_file()}
    return workflows, scripts


class ReusableOutputs(unittest.TestCase):
    def test_every_output_read_from_a_called_workflow_is_wired(self):
        workflows, scripts = repository_workflows()
        traced, faults = wiring_faults(workflows, scripts)
        self.assertEqual(faults, [])
        # Armed on the reads that exist: the cut's landing hangs on `head`.
        self.assertIn(("cut.yml", "regenerate", "head"), traced)
        self.assertIn(("release.yml", "crate", "sha256"), traced)

    def test_each_missing_link_is_refused(self):
        """The defect of cut run 47109735950, and each link of the chain
        removed alone: every one leaves the cut's `head` empty."""
        workflows, scripts = repository_workflows()
        regenerate = workflows["regenerate.yml"]
        plants = {
            "declared output": ("      head:\n        description: The commit the gate was "
                                "dispatched on; empty when nothing was delivered\n        value: "
                                "${{ jobs.deliver.outputs.head }}\n", ""),
            "job mapping": ("    outputs:\n      head: ${{ steps.deliver.outputs.head }}\n", ""),
            "step id": ("        id: deliver\n", ""),
            "mapping to another job": ("${{ jobs.deliver.outputs.head }}",
                                       "${{ jobs.finish.outputs.head }}"),
            "mapping to another key": ("head: ${{ steps.deliver.outputs.head }}",
                                       "head: ${{ steps.deliver.outputs.commit }}"),
        }
        for label, (old, new) in plants.items():
            with self.subTest(plant=label):
                self.assertEqual(regenerate.count(old), 1, old)
                planted = dict(workflows, **{"regenerate.yml": regenerate.replace(old, new)})
                _, faults = wiring_faults(planted, scripts)
                self.assertTrue(any(f.startswith("cut.yml: needs.regenerate.outputs.head")
                                    for f in faults), faults)
        # All three removed: regenerate.yml as cut run 47109735950 ran it.
        planted = regenerate
        for label in ("declared output", "job mapping", "step id"):
            planted = planted.replace(*plants[label])
        _, faults = wiring_faults(dict(workflows, **{"regenerate.yml": planted}), scripts)
        self.assertIn("cut.yml: needs.regenerate.outputs.head (regenerate.yml): "
                      "on.workflow_call.outputs.head does not name jobs.<job>.outputs.<key>",
                      faults)
        # A delivery that never writes `head` is refused too.
        script = ".github/scripts/deliver-regenerated.sh"
        silent = dict(scripts, **{script: scripts[script].replace('echo "head=', 'echo "tip=')})
        _, faults = wiring_faults(workflows, silent)
        self.assertIn("cut.yml: needs.regenerate.outputs.head (regenerate.yml): "
                      "step deliver never writes head", faults)
        # So is one that writes `head` somewhere other than GITHUB_OUTPUT:
        # the redirect sent elsewhere, or the alias pointed elsewhere (#679 review).
        for label, (old, new) in {
            "redirect to /dev/null": ('>> "$output"', '>> /dev/null'),
            "redirect to another variable": ('>> "$output"', '>> "$elsewhere"'),
            "alias not from GITHUB_OUTPUT": ('output=${GITHUB_OUTPUT:-/dev/null}', 'output=/dev/null'),
        }.items():
            with self.subTest(plant=label):
                self.assertIn(old, scripts[script])
                planted = dict(scripts, **{script: scripts[script].replace(old, new)})
                _, faults = wiring_faults(workflows, planted)
                self.assertIn("cut.yml: needs.regenerate.outputs.head (regenerate.yml): "
                              "step deliver never writes head", faults)


if __name__ == "__main__":
    unittest.main()
