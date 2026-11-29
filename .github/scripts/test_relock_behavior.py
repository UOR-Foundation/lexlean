"""What relock-identity.sh does to a tree (#629).

The ID parser has its own tests (test_relock_identity.py). These run the real
relocker in a disposable repository. Stand-ins replace only the two things it
builds: `cargo` (metadata, build, `xtask semantics-records`) and the
compiler's `production targets` and `lock`. Each lock's relock is scripted
beside it, so every rule is exercised with the relocker's own code:
- a lock whose only change is its ID moves;
- any other lock is put back;
- an ID it cannot read stops the run.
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

SCRIPTS = Path(__file__).resolve().parent
OLD = "blake3:" + "7" * 64
NEW = "blake3:" + "8" * 64
BARE_OLD = "1" * 64
BARE_NEW = "2" * 64
STALE = "blake3:" + "5" * 64


def lock(language, semantics, extra="a"):
    return (f'spec = "lexlean/lock/4"\nlanguage = "{language}"\n'
            f'compiler_semantics = "{semantics}"\nother = "{extra}"\n')


def executable(path, body):
    path.write_text("#!/usr/bin/env bash\nset -euo pipefail\n" + textwrap.dedent(body), newline="\n")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


@unittest.skipUnless(shutil.which("bash") and shutil.which("git"), "needs bash and git")
class Relocker(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.repo = self.tmp / "repo"
        (self.repo / ".github/scripts").mkdir(parents=True)
        for name in ("relock-identity.sh", "semantics-id.sh"):
            shutil.copy(SCRIPTS / name, self.repo / ".github/scripts" / name)
        (self.repo / "crates/lexlean/src").mkdir(parents=True)
        (self.repo / "crates/lexlean/src/lib.rs").write_text(
            f'pub const LANGUAGE_1_2_SEMANTICS_ID: &str =\n    "{OLD}";\n', newline="\n")
        (self.repo / "language").mkdir()
        (self.repo / "language/semantics-1.2.toml").write_text("records = 1\n", newline="\n")
        (self.repo / "README.md").write_text("tracked\n", newline="\n")
        (self.repo / ".gitignore").write_text(".lexlean/\n*.relock\ntarget/\n", newline="\n")
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        target = (self.repo / "target").as_posix()
        # `xtask semantics-records --write` writes its file and touches an
        # unrelated tracked one, which the relocker must put back.
        executable(self.bin / "cargo", f"""\
            case "$1" in
              metadata) printf '{{"target_directory": "{target}"}}\\n' ;;
              build) ;;
              xtask) echo "records = 2" > language/semantics-1.2.toml; echo touched >> README.md ;;
              *) echo "cargo stand-in: $*" >&2; exit 2 ;;
            esac
            """)
        python = Path(sys.executable).as_posix()
        executable(self.bin / "python3", f'exec "{python}" "$@"\n')
        (self.repo / "target/debug").mkdir(parents=True)
        # `lock` applies the scripted relock beside it: `<lock>.relock` is the
        # new content, `fail` refuses to resolve, `root-lock` fails on the
        # build root's mutation lock.
        executable(self.repo / "target/debug/lexlean", """\
            case "$1" in
              production) echo '{"targets": []}' ;;
              lock)
                mkdir -p .lexlean
                script=lexlean.lock.relock
                [ -f "$script" ] || exit 0
                case "$(head -n1 "$script")" in
                  fail) echo "unresolved" >&2; exit 1 ;;
                  root-lock) echo "$PWD/.lexlean/.lock: busy" >&2; exit 1 ;;
                esac
                cp "$script" lexlean.lock ;;
              *) exit 2 ;;
            esac
            """)
        self.git("init", "-q")
        self.git("config", "user.email", "relock@example.invalid")
        self.git("config", "user.name", "relock")
        self.git("config", "core.autocrlf", "false")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, check=True,
                              capture_output=True, text=True).stdout

    def locks(self, entries):
        """entries: {dir: (content at HEAD, scripted relock or None)}."""
        for name, (content, relock) in entries.items():
            directory = self.repo / name
            directory.mkdir(parents=True, exist_ok=True)
            (directory / "lexlean.lock").write_text(content, newline="\n")
            if relock is not None:
                (directory / "lexlean.lock.relock").write_text(relock, newline="\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "head")

    def run_relocker(self):
        env = dict(os.environ, PATH=self.bin.as_posix() + os.pathsep + os.environ["PATH"])
        return subprocess.run(["bash", ".github/scripts/relock-identity.sh"], cwd=self.repo,
                              env=env, capture_output=True, text=True)

    def read(self, path):
        return (self.repo / path).read_text()

    def test_only_a_lock_whose_one_change_is_its_id_moves(self):
        self.locks({
            "a": (lock("1.2", OLD), lock("1.2", NEW)),
            "b": (lock("1.2", OLD), lock("1.2", NEW)),
            # Its relock moves more than the ID: put back.
            "mixed": (lock("1.2", OLD), lock("1.2", NEW, extra="b")),
            # A deliberately stale fixture: its old ID is not its language's.
            "stale": (lock("1.2", STALE), lock("1.2", NEW)),
            # Bare IDs of another language move by the same rule.
            "bare": (lock("1.1", BARE_OLD), lock("1.1", BARE_NEW)),
            # A lock that does not resolve is left as it was.
            "unresolved": (lock("1.2", OLD), "fail\n"),
        })
        done = self.run_relocker()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("relocked 3 lock(s), kept 2", done.stdout)
        self.assertIn(f"language 1.2 ID {OLD} -> {NEW}", done.stdout)
        self.assertEqual(self.read("a/lexlean.lock"), lock("1.2", NEW))
        self.assertEqual(self.read("bare/lexlean.lock"), lock("1.1", BARE_NEW))
        for kept, content in (("mixed", lock("1.2", OLD)), ("stale", lock("1.2", STALE)),
                              ("unresolved", lock("1.2", OLD))):
            self.assertEqual(self.read(f"{kept}/lexlean.lock"), content, kept)
        self.assertIn(f'"{NEW}"', self.read("crates/lexlean/src/lib.rs"))
        self.assertNotIn(OLD, self.read("crates/lexlean/src/lib.rs"))
        self.assertEqual(self.read("language/semantics-1.2.toml"), "records = 2\n")
        self.assertEqual(self.read("README.md"), "tracked\n", "a touched tracked file is put back")
        self.assertFalse(list(self.repo.rglob(".lexlean")), "the build roots it created are removed")
        changed = set(self.git("diff", "--name-only").split())
        self.assertEqual(changed, {"a/lexlean.lock", "b/lexlean.lock", "bare/lexlean.lock",
                                   "crates/lexlean/src/lib.rs", "language/semantics-1.2.toml"})

    def test_the_most_common_id_is_the_languages_and_a_minority_one_is_kept(self):
        self.locks({
            "a": (lock("1.2", OLD), lock("1.2", NEW)),
            "b": (lock("1.2", OLD), lock("1.2", NEW)),
            "c": (lock("1.2", "7" * 64), lock("1.2", NEW)),
        })
        done = self.run_relocker()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("relocked 2 lock(s), kept 1", done.stdout)
        self.assertEqual(self.read("c/lexlean.lock"), lock("1.2", "7" * 64))

    def test_a_moved_id_it_cannot_read_stops_the_run(self):
        for malformed in ("blake3:" + "8" * 63, "BLAKE3:" + "8" * 64, "sha256:" + "8" * 64, ""):
            with self.subTest(malformed=malformed):
                self.setUp()
                self.locks({"a": (lock("1.2", OLD), lock("1.2", malformed)),
                            "b": (lock("1.2", OLD), None)})
                done = self.run_relocker()
                self.assertEqual(done.returncode, 1)
                self.assertIn("moves a compiler-semantics ID this step does not read", done.stderr)

    def test_a_language_whose_locks_carry_no_readable_id_stops_the_run(self):
        self.locks({"a": (lock("1.2", "not-an-id"), None)})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 1)
        self.assertIn("no language-1.2 lock carries a compiler-semantics ID", done.stderr)

    def test_a_lock_with_two_id_records_is_kept(self):
        two = lock("1.2", OLD) + f'compiler_semantics = "{OLD}"\n'
        self.locks({"a": (lock("1.2", OLD), lock("1.2", NEW)),
                    "two": (two, lock("1.2", NEW) + f'compiler_semantics = "{NEW}"\n')})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("relocked 1 lock(s), kept 1", done.stdout)
        self.assertEqual(self.read("two/lexlean.lock"), two)

    def test_a_tree_with_tracked_changes_is_refused_before_anything_is_written(self):
        self.locks({"a": (lock("1.2", OLD), lock("1.2", NEW))})
        (self.repo / "README.md").write_text("edited\n", newline="\n")
        done = self.run_relocker()
        self.assertEqual(done.returncode, 1)
        self.assertIn("the tree has tracked changes", done.stderr)
        self.assertEqual(self.read("a/lexlean.lock"), lock("1.2", OLD))
        self.assertEqual(self.read("language/semantics-1.2.toml"), "records = 1\n")

    def test_a_failed_build_root_lock_stops_the_run_and_leaves_a_tree_a_rerun_refuses(self):
        self.locks({"a": (lock("1.2", OLD), "root-lock\n")})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 1)
        self.assertIn("the build root lock failed; nothing cleaned up", done.stderr)
        # The partial write (semantics records) stays visible, so the next run
        # refuses it instead of writing over it.
        self.assertEqual(self.run_relocker().returncode, 1)

    def test_a_lib_that_names_no_language_id_stops_the_run(self):
        (self.repo / "crates/lexlean/src/lib.rs").write_text("pub const X: &str = \"\";\n", newline="\n")
        self.locks({"a": (lock("1.2", OLD), lock("1.2", NEW))})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 1)
        self.assertIn("names no language-1.2 ID", done.stderr)


if __name__ == "__main__":
    unittest.main()
