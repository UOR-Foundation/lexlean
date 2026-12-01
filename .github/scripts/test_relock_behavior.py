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
import json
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
            # Another language moves by the same rule.
            "other": (lock("1.1", STALE), lock("1.1", NEW)),
            # A legacy bare pin is read but is never its language's ID: kept,
            # though its relock moves only the ID.
            "bare": (lock("1.2", BARE_OLD), lock("1.2", NEW)),
            # A lock that does not resolve is left as it was.
            "unresolved": (lock("1.2", OLD), "fail\n"),
        })
        done = self.run_relocker()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("relocked 3 lock(s), kept 3", done.stdout)
        self.assertIn(f"language 1.2 ID {OLD} -> {NEW}", done.stdout)
        self.assertEqual(self.read("a/lexlean.lock"), lock("1.2", NEW))
        self.assertEqual(self.read("other/lexlean.lock"), lock("1.1", NEW))
        for kept, content in (("mixed", lock("1.2", OLD)), ("stale", lock("1.2", STALE)),
                              ("bare", lock("1.2", BARE_OLD)),
                              ("unresolved", lock("1.2", OLD))):
            self.assertEqual(self.read(f"{kept}/lexlean.lock"), content, kept)
        self.assertIn(f'"{NEW}"', self.read("crates/lexlean/src/lib.rs"))
        self.assertNotIn(OLD, self.read("crates/lexlean/src/lib.rs"))
        self.assertEqual(self.read("language/semantics-1.2.toml"), "records = 2\n")
        self.assertEqual(self.read("README.md"), "tracked\n", "a touched tracked file is put back")
        self.assertFalse(list(self.repo.rglob(".lexlean")), "the build roots it created are removed")
        changed = set(self.git("diff", "--name-only").split())
        self.assertEqual(changed, {"a/lexlean.lock", "b/lexlean.lock", "other/lexlean.lock",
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
        for malformed in ("blake3:" + "8" * 63, "blake3:" + "8" * 65, "BLAKE3:" + "8" * 64,
                          "sha256:" + "8" * 64, "sha512:" + "8" * 64, "b3:" + "8" * 64, "8" * 63, ""):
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

    def test_a_language_whose_locks_carry_only_legacy_pins_stops_before_anything_is_built(self):
        # However many locks carry a bare pin, it is no census ID.
        self.locks({"a": (lock("1.2", OLD), lock("1.2", NEW)),
                    "l1": (lock("1.0", BARE_OLD), lock("1.0", NEW)),
                    "l2": (lock("1.0", BARE_OLD), lock("1.0", NEW))})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 1)
        self.assertIn("no language-1.0 lock carries a compiler-semantics ID of the form blake3:<64 hex>; nothing written",
                      done.stderr)
        self.assertEqual(self.read("language/semantics-1.2.toml"), "records = 1\n", "nothing written")
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_legacy_pins_in_the_majority_do_not_become_the_languages_id(self):
        self.locks({"k": (lock("1.0", OLD), lock("1.0", NEW)),
                    "l1": (lock("1.0", BARE_OLD), lock("1.0", NEW)),
                    "l2": (lock("1.0", BARE_OLD), lock("1.0", NEW)),
                    "l3": (lock("1.0", BARE_OLD), lock("1.0", NEW))})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("relocked 1 lock(s), kept 3", done.stdout)
        self.assertEqual(self.read("k/lexlean.lock"), lock("1.0", NEW))
        for pin in ("l1", "l2", "l3"):
            self.assertEqual(self.read(f"{pin}/lexlean.lock"), lock("1.0", BARE_OLD), pin)

    def test_an_id_the_compiler_writes_bare_stops_the_run(self):
        self.locks({"a": (lock("1.2", OLD), lock("1.2", BARE_NEW)),
                    "b": (lock("1.2", OLD), None)})
        done = self.run_relocker()
        self.assertEqual(done.returncode, 1)
        self.assertIn(f"the compiler wrote {BARE_NEW}, which is not of the form blake3:<64 hex>", done.stderr)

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


# The suite #648 (claude/inspiring-gates-btnc29, 1d51854d) wrote for the same
# defect, reconciled with the stricter census: a stand-in compiler that maps
# each lock's ID, and a log of what cargo was asked to do, so a run shows
# which locks are kept, what lib.rs says, and whether anything was built
# before the census refused.
SCRIPT = SCRIPTS / "relock-identity.sh"

OLD_1_2 = "blake3:" + "a" * 64
NEW_1_2 = "blake3:" + "b" * 64
OLD_1_0 = "blake3:" + "c" * 64
NEW_1_0 = "blake3:" + "d" * 64
FIXTURE_PIN = "blake3:" + "e" * 64
LEGACY_PIN = "f" * 64

# The stand-in compiler. `lock` rewrites the lock of the working directory:
# its ID through the map (any ID the map does not name moves to the new 1.2
# ID, as a fixture's deliberate pin does under the real compiler), and a lock
# marked `drift` moves a second line too.
FAKE_LEXLEAN = textwrap.dedent("""\
    #!/usr/bin/env python3
    import json, os, re, sys
    args = sys.argv[1:]
    if args == ["production", "targets"]:
        print(json.dumps({"targets": []}))
        sys.exit(0)
    if args != ["lock"]:
        sys.exit("unexpected lexlean " + " ".join(args))
    ids = json.loads(os.environ["FAKE_ID_MAP"])
    text = open("lexlean.lock").read()
    def move(match):
        written = ids.get(match.group(1), ids["*"])
        return 'compiler_semantics = "%s"' % written
    text = re.sub(r'compiler_semantics = "([^"]*)"', move, text)
    if "drift = true" in text:
        text = text.replace("drift = true", "drift = false")
    open("lexlean.lock", "w").write(text)
    """)

FAKE_CARGO = textwrap.dedent("""\
    #!/usr/bin/env python3
    import json, os, sys
    with open(os.environ["FAKE_CARGO_LOG"], "a") as log:
        log.write(" ".join(sys.argv[1:]) + "\\n")
    if sys.argv[1:2] == ["metadata"]:
        print(json.dumps({"target_directory": os.environ["FAKE_TARGET_DIR"]}))
    """)


def mapped_lock(language, semantics, drift=False):
    return ('version = 1\nlanguage = "%s"\ncompiler_semantics = "%s"\n%s'
            % (language, semantics, "drift = true\n" if drift else ""))


@unittest.skipUnless(shutil.which("git"), "requires a local Git executable")
class MappedCompilerRelocker(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        root = Path(self.tmp.name)
        self.repo = root / "repo"
        self.repo.mkdir()
        tools = root / "bin"
        tools.mkdir()
        target = root / "target"
        (target / "debug").mkdir(parents=True)
        self.write_tool(tools / "cargo", FAKE_CARGO)
        self.write_tool(target / "debug" / "lexlean", FAKE_LEXLEAN)
        self.cargo_log = root / "cargo.log"
        self.env = dict(os.environ,
                        PATH="%s:%s" % (tools, os.environ["PATH"]),
                        FAKE_TARGET_DIR=str(target),
                        FAKE_CARGO_LOG=str(self.cargo_log),
                        FAKE_ID_MAP=json.dumps({OLD_1_2: NEW_1_2, OLD_1_0: NEW_1_0,
                                                "*": NEW_1_2}))
        self.git("init", "-q")
        self.git("config", "user.name", "Local Test")
        self.git("config", "user.email", "test@example.invalid")

    @staticmethod
    def write_tool(path, text):
        path.write_text(text)
        path.chmod(path.stat().st_mode | stat.S_IXUSR)

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, check=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              timeout=60).stdout.decode()

    def tree(self, locks, lib_id=OLD_1_2):
        (self.repo / ".github/scripts").mkdir(parents=True)
        shutil.copy(SCRIPTS / "semantics-id.sh", self.repo / ".github/scripts/semantics-id.sh")
        lib = self.repo / "crates" / "lexlean" / "src" / "lib.rs"
        lib.parent.mkdir(parents=True)
        lib.write_text('pub const LANGUAGE_1_2_SEMANTICS_ID: &str =\n    "%s";\n' % lib_id)
        for path, text in locks.items():
            (self.repo / path).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / path).write_text(text)
        self.git("add", "-A")
        self.git("commit", "-qm", "base")

    def run_script(self, script=SCRIPT):
        return subprocess.run(["bash", str(script)], cwd=self.repo, env=self.env,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              text=True, timeout=120)

    def read(self, path):
        return (self.repo / path).read_text()

    def standard_tree(self):
        self.tree({
            "lexlean.lock": mapped_lock("1.2", OLD_1_2),
            "examples/a/lexlean.lock": mapped_lock("1.2", OLD_1_2),
            "examples/b/lexlean.lock": mapped_lock("1.0", OLD_1_0),
            "tests/pin/lexlean.lock": mapped_lock("1.2", FIXTURE_PIN),
            "tests/legacy/lexlean.lock": mapped_lock("1.0", LEGACY_PIN),
            "tests/drift/lexlean.lock": mapped_lock("1.2", OLD_1_2, drift=True),
        })

    def test_a_moved_kappa_id_relocks_and_moves_lib_rs(self):
        self.standard_tree()
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("relocked 3 lock(s), kept 3", result.stdout)
        self.assertEqual(self.read("lexlean.lock"), mapped_lock("1.2", NEW_1_2))
        self.assertEqual(self.read("examples/a/lexlean.lock"), mapped_lock("1.2", NEW_1_2))
        self.assertEqual(self.read("examples/b/lexlean.lock"), mapped_lock("1.0", NEW_1_0))
        lib = self.read("crates/lexlean/src/lib.rs")
        self.assertIn('"%s"' % NEW_1_2, lib)
        self.assertNotIn(OLD_1_2, lib)
        self.assertIn("language 1.2 ID %s -> %s" % (OLD_1_2, NEW_1_2), result.stdout)

    def test_deliberate_pins_and_drifting_locks_are_put_back(self):
        self.standard_tree()
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        for path, text in [("tests/pin/lexlean.lock", mapped_lock("1.2", FIXTURE_PIN)),
                           ("tests/legacy/lexlean.lock", mapped_lock("1.0", LEGACY_PIN)),
                           ("tests/drift/lexlean.lock", mapped_lock("1.2", OLD_1_2, drift=True))]:
            self.assertEqual(self.read(path), text, path)
            self.assertIn("kept %s" % path, result.stdout)

    def test_an_id_that_did_not_move_writes_nothing(self):
        self.standard_tree()
        self.env["FAKE_ID_MAP"] = json.dumps({"*": FIXTURE_PIN, OLD_1_2: OLD_1_2,
                                              OLD_1_0: OLD_1_0, LEGACY_PIN: LEGACY_PIN,
                                              FIXTURE_PIN: FIXTURE_PIN})
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("relocked 0 lock(s), kept 1", result.stdout)
        self.assertEqual(self.git("status", "--porcelain"), "")

    def test_a_language_whose_locks_carry_no_readable_id_stops_before_writing(self):
        self.tree({
            "lexlean.lock": mapped_lock("1.2", OLD_1_2),
            "examples/b/lexlean.lock": mapped_lock("1.0", LEGACY_PIN),
        })
        result = self.run_script()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("no language-1.0 lock carries a compiler-semantics ID of the form blake3:<64 hex>", result.stderr)
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.assertFalse(self.cargo_log.exists(), "nothing is built before the census")

    def test_an_id_the_compiler_writes_in_another_form_stops_the_run(self):
        # Malformed labels and lengths are no ID; a bare digest is read but
        # not admitted. Either stops the run.
        for written, message in (("B" * 64, "moves a compiler-semantics ID this step does not read"),
                                 ("sha512:" + "b" * 64, "moves a compiler-semantics ID this step does not read"),
                                 ("BLAKE3:" + "b" * 64, "moves a compiler-semantics ID this step does not read"),
                                 ("blake3:" + "b" * 63, "moves a compiler-semantics ID this step does not read"),
                                 ("blake3:" + "b" * 65, "moves a compiler-semantics ID this step does not read"),
                                 ("b" * 64, "which is not of the form blake3:<64 hex>")):
            with self.subTest(written=written):
                self.setUp()
                self.standard_tree()
                self.env["FAKE_ID_MAP"] = json.dumps({"*": written})
                result = self.run_script()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(message, result.stderr)

    def plant(self, old, new):
        script = SCRIPT.read_text()
        self.assertEqual(script.count(old), 1, "the plant must change the script")
        planted = Path(self.tmp.name) / "planted.sh"
        planted.write_text(script.replace(old, new))
        return planted

    def test_the_bare_hex_pattern_of_before_is_refused_not_silently_kept(self):
        # The defect #629 and #648 exist for: the census reading only bare
        # hex, against locks that carry `blake3:<hex>`. It relocked nothing
        # and left lib.rs unmoved; it must stop instead.
        helper = (SCRIPTS / "semantics-id.sh").read_text()
        self.standard_tree()
        (self.repo / ".github/scripts/semantics-id.sh").write_text(
            helper.replace("CENSUS_ID='blake3:[0-9a-f]\\{64\\}'", "CENSUS_ID='[0-9a-f]*'"))
        self.assertNotEqual((self.repo / ".github/scripts/semantics-id.sh").read_text(), helper)
        self.git("commit", "-qam", "planted census pattern")
        result = self.run_script()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("carries a compiler-semantics ID", result.stderr)
        self.assertIn(OLD_1_2, self.read("crates/lexlean/src/lib.rs"))

    def test_a_census_of_recognised_ids_would_take_a_legacy_majority(self):
        # Plant: the census reads with the recognising grammar. Legacy pins
        # in the majority then become the language's ID, and the run moves
        # them; the admitted census keeps them.
        self.tree({"examples/k/lexlean.lock": mapped_lock("1.0", OLD_1_0),
                   "tests/l1/lexlean.lock": mapped_lock("1.0", LEGACY_PIN),
                   "tests/l2/lexlean.lock": mapped_lock("1.0", LEGACY_PIN),
                   "lexlean.lock": mapped_lock("1.2", OLD_1_2)})
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.read("tests/l1/lexlean.lock"), mapped_lock("1.0", LEGACY_PIN))
        self.assertEqual(self.read("examples/k/lexlean.lock"), mapped_lock("1.0", NEW_1_0))
        self.git("checkout", "--", ".")
        planted = self.run_script(self.plant('census_ids < "$lock"', 'semantics_ids < "$lock"'))
        self.assertEqual(planted.returncode, 0, planted.stderr)
        self.assertNotEqual(self.read("examples/k/lexlean.lock"), mapped_lock("1.0", NEW_1_0),
                            "the planted census chose the legacy pin")

    def test_a_census_read_after_the_first_build_is_caught(self):
        # Plant: build before the census. A legacy-only language then stops
        # only after cargo has run.
        self.tree({"lexlean.lock": mapped_lock("1.2", OLD_1_2),
                   "examples/b/lexlean.lock": mapped_lock("1.0", LEGACY_PIN)})
        build = "cargo build --quiet -p lexlean --bin lexlean\n"
        planted = self.plant("declare -A head_id\n", build + "declare -A head_id\n")
        result = self.run_script(planted)
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue(self.cargo_log.exists(), "the plant builds before the census")


if __name__ == "__main__":
    unittest.main()
