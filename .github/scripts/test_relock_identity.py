"""Falsifiers for `relock-identity.sh` (`just relock-identity`, the `identity`
job of regenerate.yml), on real Git repositories with a stand-in `cargo` and
`lexlean`: the stand-in compiler relocks each lock by mapping its
compiler-semantics ID, so a run shows which locks the script keeps, what it
writes into `lib.rs`, and when it refuses."""
import json
import os
import shutil
import stat
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().with_name("relock-identity.sh")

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


def lock(language, semantics, drift=False):
    return ('version = 1\nlanguage = "%s"\ncompiler_semantics = "%s"\n%s'
            % (language, semantics, "drift = true\n" if drift else ""))


@unittest.skipUnless(shutil.which("git"), "requires a local Git executable")
class RelockIdentityTests(unittest.TestCase):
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
            "lexlean.lock": lock("1.2", OLD_1_2),
            "examples/a/lexlean.lock": lock("1.2", OLD_1_2),
            "examples/b/lexlean.lock": lock("1.0", OLD_1_0),
            "tests/pin/lexlean.lock": lock("1.2", FIXTURE_PIN),
            "tests/legacy/lexlean.lock": lock("1.0", LEGACY_PIN),
            "tests/drift/lexlean.lock": lock("1.2", OLD_1_2, drift=True),
        })

    def test_a_moved_kappa_id_relocks_and_moves_lib_rs(self):
        self.standard_tree()
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("relocked 3 lock(s), kept 3", result.stdout)
        self.assertEqual(self.read("lexlean.lock"), lock("1.2", NEW_1_2))
        self.assertEqual(self.read("examples/a/lexlean.lock"), lock("1.2", NEW_1_2))
        self.assertEqual(self.read("examples/b/lexlean.lock"), lock("1.0", NEW_1_0))
        lib = self.read("crates/lexlean/src/lib.rs")
        self.assertIn('"%s"' % NEW_1_2, lib)
        self.assertNotIn(OLD_1_2, lib)
        self.assertIn("language 1.2 ID %s -> %s" % (OLD_1_2, NEW_1_2), result.stdout)

    def test_deliberate_pins_and_drifting_locks_are_put_back(self):
        self.standard_tree()
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        for path, text in [("tests/pin/lexlean.lock", lock("1.2", FIXTURE_PIN)),
                           ("tests/legacy/lexlean.lock", lock("1.0", LEGACY_PIN)),
                           ("tests/drift/lexlean.lock", lock("1.2", OLD_1_2, drift=True))]:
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
            "lexlean.lock": lock("1.2", OLD_1_2),
            "examples/b/lexlean.lock": lock("1.0", LEGACY_PIN),
        })
        result = self.run_script()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("lock(s) of language 1.0 carry no compiler-semantics ID", result.stderr)
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.assertFalse(self.cargo_log.exists(), "nothing is built before the census")

    def test_an_id_the_compiler_writes_in_another_form_stops_the_run(self):
        self.standard_tree()
        self.env["FAKE_ID_MAP"] = json.dumps({"*": "B" * 64})
        result = self.run_script()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("of a form this script does not read", result.stderr)

    def test_the_bare_hex_pattern_of_before_is_refused_not_silently_kept(self):
        # The defect this file exists for: every pattern reading only bare
        # hex, against locks that carry `blake3:<hex>`. It relocked nothing
        # and left lib.rs unmoved; it must now stop instead.
        script = SCRIPT.read_text()
        fixed = "kappa='[a-z0-9]\\{1,\\}:[0-9a-f]\\{1,\\}'"
        self.assertIn(fixed, script, "the plant must change the script")
        planted = Path(self.tmp.name) / "planted.sh"
        planted.write_text(script.replace(fixed, "kappa='[0-9a-f]*'"))
        self.standard_tree()
        result = self.run_script(planted)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("carry no compiler-semantics ID", result.stderr)
        self.assertIn(OLD_1_2, self.read("crates/lexlean/src/lib.rs"))


if __name__ == "__main__":
    unittest.main()
