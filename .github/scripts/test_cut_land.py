"""cut.yml's `land` step, run for real (the `release-lines` ruleset).

The step is read out of cut.yml and run against a local bare remote. A stub
`gh` stands in for GitHub:
- it lists the pull request;
- it answers the `repro` check run;
- it merges the pull request the way GitHub does: a merge commit of the head
  on the line, refused unless `sha` names the head.

Each test exercises one rule of the step with the step's own code.
"""
from pathlib import Path
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import textwrap
import unittest

ROOT = Path(__file__).resolve().parents[2]
CUT = ROOT / ".github/workflows/cut.yml"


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


if __name__ == "__main__":
    unittest.main()
