"""The documentation classes of the route (SPEC.md §9.4, #598), against planted trees.

Each case builds a small Git repository whose inventory classes its paths as
the repository's does, commits a baseline and a candidate, and runs the real
`.github/ci-impact.sh classify` (and `classify-as`) and the real
`.github/scripts/check_documentation_inventory.py` on them. Every way a
change could take the documentation route without having earned it is
planted and must be refused (`full`); the changes the classes admit must be
`docs`. Nothing here reads the network.
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
CLASSIFIER = HERE.parent / "ci-impact.sh"
CHECKER = HERE / "check_documentation_inventory.py"
REPOSITORY = HERE.parent.parent
sys.path.insert(0, str(HERE))
import check_documentation_inventory as inventory_check  # noqa: E402

AUDIT_RS = """\
pub const LINKED_DOCUMENTS: [&str; 1] = ["README.md"];
pub const DOCUMENTATION_IMAGES: [(&str, &str); 2] = [
    ("assets/lexlean-logo.png", "png"),
    ("assets/lexlean-logo.svg", "svg"),
];
pub const LINKED_TREES: [&str; 1] = ["docs/"];
"""

ROWS = [
    ("readme", "README.md"),
    ("guide", "docs/guide.md"),
    ("guide", "docs/proposals/plan.md"),
    ("logo", "assets/lexlean-logo.png"),
    ("logo", "assets/lexlean-logo.svg"),
    ("generated", "SPEC.md"),
    ("generated", "CONFORMANCE.md"),
    ("release", "CHANGELOG.md"),
    ("contract", "AGENTS.md"),
    ("license", "LICENSE-MIT"),
    ("ci", ".github/CODEOWNERS"),
    ("compiled", "crates/conformance/src/cases/harness.txt"),
    ("fixture", "examples/demo/README.md"),
    ("fixture", "bootstrap/README.md"),
]


def inventory(rows=ROWS, header="# the inventory\n") -> str:
    return header + "".join(f"{klass}\t{path}\treaders of {path}\n" for klass, path in rows)


class Repo:
    def __init__(self, directory: str):
        self.root = Path(directory)
        self.git("init", "-q", "-b", "release/v0.5")

    def git(self, *args: str) -> str:
        return subprocess.run(
            ["git", "-c", "user.name=t", "-c", "user.email=t@t.invalid", "-c", "commit.gpgsign=false", *args],
            cwd=self.root, check=True, capture_output=True,
        ).stdout.decode().strip()

    def write(self, name: str, text: str | bytes, executable: bool = False) -> None:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(text, bytes):
            path.write_bytes(text)
        else:
            path.write_text(text)
        os.chmod(path, 0o755 if executable else 0o644)

    def remove(self, name: str) -> None:
        (self.root / name).unlink()

    def commit_on(self, parent: str | None, change) -> str:
        if parent:
            self.git("checkout", "-q", "--detach", parent)
        change(self)
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", "change")
        return self.git("rev-parse", "HEAD")

    def inventory_edit(self, add=(), drop=()) -> None:
        text = (self.root / ".github/documentation-inventory.tsv").read_text()
        lines = [line for line in text.splitlines(keepends=True)
                 if line.startswith("#") or line.split("\t")[1] not in drop]
        lines += [f"guide\t{path}\treaders of {path}\n" for path in add]
        self.write(".github/documentation-inventory.tsv", "".join(lines))

    def classify(self, baseline: str, candidate: str, verb: str = "classify") -> str:
        result = subprocess.run(["bash", str(CLASSIFIER), verb, baseline, candidate],
                                cwd=self.root, capture_output=True)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout.decode()

    def check(self, commit: str = "HEAD") -> subprocess.CompletedProcess:
        return subprocess.run([sys.executable, str(CHECKER), commit], cwd=self.root, capture_output=True, text=True)


def baseline(repo: Repo) -> None:
    repo.write("README.md", "# Sample\n\n[guide](docs/guide.md)\n")
    repo.write("docs/guide.md", "# Guide\n")
    repo.write("docs/proposals/plan.md", "# Plan\n")
    repo.write("assets/lexlean-logo.png", b"\x89PNG\r\n\x1a\n1")
    repo.write("assets/lexlean-logo.svg", "<svg/>\n")
    repo.write("SPEC.md", "# Spec\n")
    repo.write("CONFORMANCE.md", "# Conformance\n")
    repo.write("CHANGELOG.md", "# Changes\n\n## Unreleased\n")
    repo.write("AGENTS.md", "# Agents\n")
    repo.write("LICENSE-MIT", "MIT\n")
    repo.write(".github/CODEOWNERS", "* @owner\n")
    repo.write(".github/ci-plan.sh", "#!/bin/sh\n", executable=True)
    repo.write(".github/ci-impact.sh", CLASSIFIER.read_text(), executable=True)
    repo.write(".github/documentation-inventory.tsv", inventory())
    repo.write("crates/conformance/src/cases/harness.txt", "harness\n")
    repo.write("crates/conformance/src/cases/run.rs", 'const H: &str = include_str!("harness.txt");\n')
    repo.write("crates/lexlean/Cargo.toml", '[package]\nname = "lexlean"\nreadme = "../../README.md"\n')
    repo.write("examples/demo/README.md", "# Demo\n")
    repo.write("bootstrap/README.md", "# Bootstrap\n")
    repo.write("src/lib.rs", "pub fn f() {}\n")
    repo.write("tool.sh", "#!/bin/sh\necho tool\n", executable=True)
    repo.write("xtask/src/audit.rs", AUDIT_RS)


def add_banners(repo: Repo) -> None:
    repo.write("assets/readme-banner.png", b"\x89PNG\r\n\x1a\n")
    # A synthetic RIFF envelope, not a decoded image fixture.
    repo.write("assets/readme-banner.webp", b"RIFF\x0e\x00\x00\x00WEBPVP8L\x02\x00\x00\x00xx")
    repo.write(".github/documentation-inventory.tsv", inventory(ROWS + [
        ("banner", "assets/readme-banner.png"),
        ("banner", "assets/readme-banner.webp"),
    ]))


class Classes(unittest.TestCase):
    def setUp(self) -> None:
        self.directory = tempfile.TemporaryDirectory()
        self.repo = Repo(self.directory.name)
        self.base = self.repo.commit_on(None, baseline)

    def tearDown(self) -> None:
        self.directory.cleanup()

    def candidate(self, change) -> str:
        return self.repo.commit_on(self.base, change)

    def assert_docs(self, change, what: str) -> None:
        verdict = self.repo.classify(self.base, self.candidate(change))
        self.assertEqual(verdict, "docs\n", f"{what} is documentation: {verdict}")

    def assert_full(self, change, reason: str, what: str) -> None:
        verdict = self.repo.classify(self.base, self.candidate(change))
        self.assertTrue(verdict.startswith("full\t") and reason in verdict,
                        f"{what} is the full gate for `{reason}`: {verdict!r}")

    # The classes the route admits.
    def test_readme_only(self):
        self.assert_docs(lambda r: r.write("README.md", "# Sample\n\nMore.\n"), "README.md in place")

    def test_guide_prose_only(self):
        self.assert_docs(lambda r: r.write("docs/guide.md", "# Guide\n\nMore.\n"), "a guide in place")
        self.assert_docs(lambda r: r.write("docs/proposals/plan.md", "# Plan\n\nMore.\n"), "a deep guide in place")

    def test_logo_only(self):
        self.assert_docs(lambda r: r.write("assets/lexlean-logo.svg", "<svg>2</svg>\n"), "the SVG logo in place")
        self.assert_docs(lambda r: r.write("assets/lexlean-logo.png", b"\x89PNG\r\n\x1a\n2"), "the PNG logo in place")

    def test_banner_assets_always_take_full_gate(self):
        self.assert_full(add_banners, "status A", "new canonical artwork")
        parent = self.candidate(add_banners)
        edit = self.repo.commit_on(parent, lambda r: r.write("assets/readme-banner.png", b"\x89PNG\r\n\x1a\n2"))
        self.assertTrue(self.repo.classify(parent, edit).startswith("full\t"))

    def test_added_guide_with_its_row(self):
        def change(r: Repo) -> None:
            r.write("docs/new-guide.md", "# New\n")
            r.inventory_edit(add=["docs/new-guide.md"])
        self.assert_docs(change, "a guide added with its inventory row")

    def test_deleted_guide_named_by_nothing(self):
        def change(r: Repo) -> None:
            r.remove("docs/proposals/plan.md")
            r.inventory_edit(drop=["docs/proposals/plan.md"])
        self.assert_docs(change, "a guide nothing names, deleted with its row")

    def test_renamed_guide(self):
        def change(r: Repo) -> None:
            r.git("mv", "docs/proposals/plan.md", "docs/proposals/roadmap.md")
            r.inventory_edit(add=["docs/proposals/roadmap.md"], drop=["docs/proposals/plan.md"])
        self.assert_docs(change, "a guide nothing names, renamed with its rows")

    def test_architecture_records_cannot_take_docs_route(self):
        for name in ("docs/README.md", "docs/adr/ADR-1.md",
                     "docs/architecture/core.md", "docs/ADR/alias.md"):
            def added(r, name=name):
                r.write(name, "# Policy\n")
                r.inventory_edit(add=[name])
            self.assert_full(added, "status A", name)
            head = self.candidate(added)
            checked = self.repo.check(head)
            self.assertNotEqual(checked.returncode, 0)
            self.assertIn("architecture record requires contract class", checked.stderr)

    def test_architecture_record_modified_deleted_and_renamed(self):
        name = "docs/adr/ADR-1.md"
        def old_guide(r):
            r.write(name, "# Prior\n")
            r.inventory_edit(add=[name])
        parent = self.candidate(old_guide)
        for edit in (
            lambda r: r.write(name, "# Changed\n"),
            lambda r: (r.remove(name), r.inventory_edit(drop=[name])),
            lambda r: (r.git("mv", name, "docs/general.md"),
                       r.inventory_edit(add=["docs/general.md"], drop=[name])),
        ):
            head = self.repo.commit_on(parent, edit)
            self.assertTrue(self.repo.classify(parent, head).startswith("full\t"))

    def test_architecture_inventory_contract(self):
        def change(r):
            name = "docs/README.md"
            r.write(name, "# Owner register\n")
            path = ".github/documentation-inventory.tsv"
            r.write(path, (r.root / path).read_text() +
                    f"contract\t{name}\tarchitecture policy\n")
        head = self.candidate(change)
        checked = self.repo.check(head)
        self.assertEqual(checked.returncode, 0, checked.stderr)

    # Higher-impact classes and paths the inventory does not admit.
    def test_changelog_only(self):
        self.assert_full(lambda r: r.write("CHANGELOG.md", "# Changes\n\n## Unreleased\n\n- one\n"),
                         "CHANGELOG.md is not a documentation path (the inventory classes it `release`)",
                         "CHANGELOG.md, which the cut reads")

    def test_generated_documents(self):
        for name in ("SPEC.md", "CONFORMANCE.md"):
            self.assert_full(lambda r, name=name: r.write(name, "# edited by hand\n"),
                             f"{name} is not a documentation path (the inventory classes it `generated`)",
                             f"{name}, which is written from spec/src")

    def test_documentation_and_code(self):
        def change(r: Repo) -> None:
            r.write("README.md", "# Sample\n\nOther.\n")
            r.write("src/lib.rs", "pub fn g() {}\n")
        self.assert_full(change, "src/lib.rs is not a documentation path (the inventory does not name it)",
                         "documentation and code together")

    def test_fixture_markdown(self):
        self.assert_full(lambda r: r.write("examples/demo/README.md", "# Demo\n\nMore.\n"),
                         "the inventory classes it `fixture`", "an example's README")
        self.assert_full(lambda r: r.write("bootstrap/README.md", "# Bootstrap\n\nMore.\n"),
                         "the inventory classes it `fixture`", "the bootstrap README")

    def test_included_by_code(self):
        self.assert_full(lambda r: r.write("crates/conformance/src/cases/harness.txt", "changed\n"),
                         "the inventory classes it `compiled`", "a text include_str! compiles in")

    def test_cargo_readme_consumer(self):
        self.assert_full(
            lambda r: r.write("crates/lexlean/Cargo.toml", '[package]\nname = "lexlean"\nreadme = "../../docs/guide.md"\n'),
            "crates/lexlean/Cargo.toml is not a documentation path", "the manifest that reads the README")

    def test_ci_scripts(self):
        self.assert_full(lambda r: r.write(".github/ci-plan.sh", "#!/bin/sh\nexit 0\n", executable=True),
                         ".github/ci-plan.sh is not a regular file of mode 100644", "the plan")
        self.assert_full(lambda r: r.write(".github/ci-impact.sh", "#!/bin/sh\necho docs\n", executable=True),
                         ".github/ci-impact.sh is not a regular file of mode 100644", "the classifier")
        self.assert_full(lambda r: r.write(".github/ci-plan.sh", "#!/bin/sh\nexit 0\n"),
                         ".github/ci-plan.sh is not a regular file of mode 100644", "the plan, made a plain file")
        self.assert_full(lambda r: r.write(".github/workflows/ci.yml", "on: push\n"),
                         "is not modified in place (status A)", "a workflow added")
        self.assert_full(lambda r: r.write(".github/CODEOWNERS", "* @someone\n"),
                         "the inventory classes it `ci`", "CODEOWNERS")

    def test_inventory_alone(self):
        self.assert_full(lambda r: r.write(".github/documentation-inventory.tsv", inventory() + "# note\n"),
                         "changed, and no documentation path was added or deleted", "an edit of the inventory alone")

    def test_inventory_never_widens_itself(self):
        widened = [("guide" if path == "CHANGELOG.md" else klass, path) for klass, path in ROWS]
        def change(r: Repo) -> None:
            r.write(".github/documentation-inventory.tsv", inventory(widened))
            r.write("CHANGELOG.md", "# Changes\n\n- widened\n")
        candidate = self.candidate(change)
        for verb in ("classify", "classify-as"):
            verdict = self.repo.classify(self.base, candidate, verb)
            self.assertTrue(verdict.startswith("full\t"), f"{verb}: the baseline's inventory decides: {verdict!r}")
        # Once a baseline carried the widening, its class would still be
        # confined to the shape the class covers.
        widened_base = self.candidate(lambda r: r.write(".github/documentation-inventory.tsv", inventory(widened)))
        edit = self.repo.commit_on(widened_base, lambda r: r.write("CHANGELOG.md", "# Changes\n\n- more\n"))
        verdict = self.repo.classify(widened_base, edit)
        self.assertIn("CHANGELOG.md is not a documentation path (the inventory classes it `guide`)", verdict)

    def test_wrong_shape_row(self):
        rows = ROWS + [("guide", "src/lib.rs"), ("readme", "tool.sh")]
        planted = self.candidate(lambda r: r.write(".github/documentation-inventory.tsv", inventory(rows)))
        for name in ("src/lib.rs", "tool.sh"):
            edit = self.repo.commit_on(planted, lambda r, name=name: r.write(name, "changed\n"))
            verdict = self.repo.classify(planted, edit)
            self.assertTrue(verdict.startswith("full\t"), f"a row cannot make {name} documentation: {verdict!r}")

    def test_baseline_inventory_missing_or_malformed(self):
        bare = self.candidate(lambda r: r.remove(".github/documentation-inventory.tsv"))
        edit = self.repo.commit_on(bare, lambda r: r.write("README.md", "# Sample\n\nNew.\n"))
        self.assertIn("carries no readable documentation inventory", self.repo.classify(bare, edit))
        for bad in (
            inventory() + "guide\tdocs/guide.md\tagain\n",          # a path twice
            inventory() + "prose\tdocs/x.md\treaders\n",            # an unknown class
            inventory() + "guide\tdocs/a.md\treaders\textra\n",     # a fourth field
            inventory() + "guide\tdocs/a.md\n",                     # no readers
            inventory() + "guide\tdocs/a b.md\treaders\n",          # not plain
            "# only a comment\n",                                   # no row
        ):
            broken = self.candidate(lambda r, bad=bad: r.write(".github/documentation-inventory.tsv", bad))
            edit = self.repo.commit_on(broken, lambda r: r.write("README.md", "# Sample\n\nNew.\n"))
            self.assertIn("carries no readable documentation inventory", self.repo.classify(broken, edit), bad)

    # Renames, modes, types and names.
    def test_renamed_executable_disguised_as_markdown(self):
        def change(r: Repo) -> None:
            r.git("mv", "tool.sh", "docs/tool.md")
            r.inventory_edit(add=["docs/tool.md"])
        self.assert_full(change, "docs/tool.md is not modified in place (status A)", "an executable renamed to a guide")
        def over(r: Repo) -> None:
            r.git("mv", "-f", "tool.sh", "README.md")
        self.assert_full(over, "README.md is not a regular file of mode 100644", "an executable renamed over the README")

    def test_mode_and_type_changes(self):
        self.assert_full(lambda r: r.write("README.md", "# Sample\n", executable=True),
                         "not a regular file of mode 100644", "a README made executable")
        def linked(r: Repo) -> None:
            r.remove("docs/guide.md")
            os.symlink("../src/lib.rs", r.root / "docs/guide.md")
        self.assert_full(linked, "full\t", "a guide made a symbolic link")
        def added_link(r: Repo) -> None:
            os.symlink("../src/lib.rs", r.root / "docs/link.md")
            r.inventory_edit(add=["docs/link.md"])
        self.assert_full(added_link, "docs/link.md is not modified in place (status A)", "a link added as a guide")

    def test_malicious_names(self):
        for name in ("docs/a b.md", "docs/-rf.md", "docs/x\n.md", "docs/café.md", "docs/.hidden.md",
                     "docs/x.md\nsrc", "docs/x.MD", "docs/x.md.sh", "README.md ", "docs/a\tb.md", "docs/x\\y.md"):
            def change(r: Repo, name=name) -> None:
                r.write(name, "# Planted\n")
                text = (r.root / ".github/documentation-inventory.tsv").read_text()
                r.write(".github/documentation-inventory.tsv", text + f"guide\t{name}\treaders\n")
            verdict = self.repo.classify(self.base, self.candidate(change))
            self.assertTrue(verdict.startswith("full\t") and "status A" in verdict, f"{name!r}: {verdict!r}")

    def test_windows_reserved_names(self):
        # A device stem in any case and with any extension, or a component
        # ending in `.`, is no name a Windows checkout can hold.
        for name in ("docs/CON.md", "docs/con.md", "docs/Aux.md", "docs/nul.md", "docs/PRN.md",
                     "docs/COM1.md", "docs/lpt9.md", "docs/con.notes.md", "docs/aux/guide.md",
                     "docs/dir./guide.md", "docs/NUL.backup.md"):
            def change(r: Repo, name=name) -> None:
                r.write(name, "# Planted\n")
                r.inventory_edit(add=[name])
            verdict = self.repo.classify(self.base, self.candidate(change))
            self.assertTrue(verdict.startswith("full\t") and "status A" in verdict, f"{name!r}: {verdict!r}")
        # Names that only resemble a device stay admitted.
        for name in ("docs/console.md", "docs/com10.md", "docs/lpt.md", "docs/auxiliary.md",
                     "docs/connect.md", "docs/nul-handling.md"):
            def change(r: Repo, name=name) -> None:
                r.write(name, "# Fine\n")
                r.inventory_edit(add=[name])
            self.assert_docs(change, f"{name}, a portable guide added with its row")

    def test_added_guide_controls(self):
        self.assert_full(lambda r: r.write("docs/new.md", "# New\n"),
                         "does not record the documentation paths added or deleted", "a guide added without its row")
        def wrong_class(r: Repo) -> None:
            r.write("docs/new.md", "# New\n")
            text = (r.root / ".github/documentation-inventory.tsv").read_text()
            r.write(".github/documentation-inventory.tsv", text + "fixture\tdocs/new.md\treaders\n")
        self.assert_full(wrong_class, "without exactly one `guide` row", "a guide added as a fixture row")
        def extra(r: Repo) -> None:
            r.write("docs/new.md", "# New\n")
            r.inventory_edit(add=["docs/new.md"])
            text = (r.root / ".github/documentation-inventory.tsv").read_text()
            r.write(".github/documentation-inventory.tsv", text.replace("release\tCHANGELOG.md", "guide\tCHANGELOG.md"))
        self.assert_full(extra, "differs from the baseline's in more than", "an addition that also reclasses a row")
        def twice(r: Repo) -> None:
            r.write("docs/new.md", "# New\n")
            r.inventory_edit(add=["docs/new.md", "docs/new.md"])
        self.assert_full(twice, "without exactly one `guide` row", "a guide added with two rows")
        def outside(r: Repo) -> None:
            r.write("notes/new.md", "# New\n")
            r.inventory_edit(add=["notes/new.md"])
        self.assert_full(outside, "notes/new.md is not modified in place (status A)", "Markdown added outside docs/")
        def other_type(r: Repo) -> None:
            r.write("docs/new.txt", "new\n")
        self.assert_full(other_type, "docs/new.txt is not modified in place (status A)", "a text file added under docs/")
        def asset(r: Repo) -> None:
            r.write("assets/other.png", b"\x89PNG\r\n\x1a\n")
        self.assert_full(asset, "assets/other.png is not modified in place (status A)", "an asset added")
        def folded(r: Repo) -> None:
            r.write("docs/Guide.md", "# Guide again\n")
            r.inventory_edit(add=["docs/Guide.md"])
        self.assert_full(folded, "differ only in case", "a guide equal to another but for case")
        def folded_dir(r: Repo) -> None:
            r.write("docs/Proposals/other.md", "# Other\n")
            r.inventory_edit(add=["docs/Proposals/other.md"])
        self.assert_full(folded_dir, "differ only in case", "a guide in a directory equal to another but for case")

    def test_deleted_guide_controls(self):
        def named(r: Repo) -> None:
            r.remove("docs/guide.md")
            r.inventory_edit(drop=["docs/guide.md"])
        self.assert_full(named, "docs/guide.md is deleted, and a file of the candidate still names guide.md",
                         "a guide README.md still links")
        def kept_row(r: Repo) -> None:
            r.remove("docs/proposals/plan.md")
        self.assert_full(kept_row, "does not record the documentation paths added or deleted",
                         "a guide deleted with its row kept")
        self.assert_full(lambda r: r.remove("README.md"), "README.md is not modified in place (status D)", "the README deleted")
        self.assert_full(lambda r: r.remove("assets/lexlean-logo.svg"), "is not modified in place (status D)", "a logo deleted")
        self.assert_full(lambda r: r.remove("CHANGELOG.md"), "CHANGELOG.md is not modified in place (status D)", "the changelog deleted")
        def renamed_named(r: Repo) -> None:
            r.git("mv", "docs/guide.md", "docs/handbook.md")
            r.inventory_edit(add=["docs/handbook.md"], drop=["docs/guide.md"])
        self.assert_full(renamed_named, "still names guide.md", "a guide README.md links, renamed")

    def test_identical_tree(self):
        self.assert_full(lambda r: None, "the trees are identical", "an identical tree")


class Inventory(unittest.TestCase):
    def setUp(self) -> None:
        self.directory = tempfile.TemporaryDirectory()
        self.repo = Repo(self.directory.name)
        self.base = self.repo.commit_on(None, baseline)

    def tearDown(self) -> None:
        self.directory.cleanup()

    def refused(self, change, problem: str, what: str) -> None:
        self.repo.commit_on(self.base, change)
        result = self.repo.check()
        self.assertEqual(result.returncode, 1, f"{what} must be refused:\n{result.stdout}")
        self.assertIn(problem, result.stderr, f"{what}")

    def test_the_planted_baseline_is_complete(self):
        result = self.repo.check(self.base)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("14 paths classed", result.stdout)

    def test_the_repository_inventory_is_complete(self):
        result = subprocess.run([sys.executable, str(CHECKER), "HEAD"], cwd=REPOSITORY, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_a_new_document_must_be_classed(self):
        for name in ("tests/notes.md", "docs/new.md", "LICENSE-APACHE", "assets/banner.jpg", "mkdocs.yml",
                     "crates/x/CHANGELOG", "notes/guide.rst", "docs/data.json"):
            self.refused(lambda r, name=name: r.write(name, "text\n"), "the inventory does not class it", name)

    def test_canonical_banner_pair_and_type(self):
        complete = self.repo.commit_on(self.base, add_banners)
        result = self.repo.check(complete)
        self.assertEqual(result.returncode, 0, result.stderr)
        for path, data, problem in (
            ("assets/readme-banner.png", b"GIF89a", "PNG signature"),
            ("assets/readme-banner.webp", b"GIF89a", "WebP RIFF header"),
            ("assets/readme-banner.webp", b"RIFF\x0e\x00\x00\x00WEBPVP8L\xff\xff\xff\xffxx", "WebP first chunk length"),
        ):
            head = self.repo.commit_on(complete, lambda r, path=path, data=data: r.write(path, data))
            checked = self.repo.check(head)
            self.assertNotEqual(checked.returncode, 0)
            self.assertIn(problem, checked.stderr)
        missing = self.repo.commit_on(complete, lambda r: r.remove("assets/readme-banner.webp"))
        checked = self.repo.check(missing)
        self.assertNotEqual(checked.returncode, 0)
        self.assertIn("canonical banner requires regular mode 100644", checked.stderr)

    def test_canonical_banner_cannot_be_misclassified(self):
        def change(r: Repo) -> None:
            add_banners(r)
            p = ".github/documentation-inventory.tsv"
            r.write(p, (r.root / p).read_text().replace("banner\tassets/readme-banner.png", "fixture\tassets/readme-banner.png"))
        self.refused(change, "canonical banner requires full-gate banner class", "misclassified banner")

    def test_banner_class_rejects_other_paths(self):
        self.refused(lambda r: r.write(".github/documentation-inventory.tsv",
                     inventory(ROWS + [("banner", "src/lib.rs")])),
                     "does not fit the full-gate banner class", "code classed as a banner")

    def test_rows_name_tracked_paths(self):
        self.refused(lambda r: r.write(".github/documentation-inventory.tsv", inventory(ROWS + [("guide", "docs/gone.md")])),
                     "docs/gone.md: classed `guide`, and the commit does not track it", "a row of no path")

    def test_classes_fit_their_paths(self):
        rows = [("fixture" if path == "docs/guide.md" else klass, path) for klass, path in ROWS]
        self.refused(lambda r: r.write(".github/documentation-inventory.tsv", inventory(rows)),
                     "SPEC.md §9.4 makes it the documentation class `guide`", "a guide classed as a fixture")
        rows = ROWS + [("guide", "src/lib.rs")]
        self.refused(lambda r: r.write(".github/documentation-inventory.tsv", inventory(rows)),
                     "src/lib.rs: does not fit the documentation class `guide`", "code classed as a guide")

    def test_documentation_paths_are_portable(self):
        for name in ("docs/CON.md", "docs/lpt1.notes.md", "docs/dir./guide.md"):
            def planted(r: Repo, name=name) -> None:
                r.write(name, "# Planted\n")
                r.write(".github/documentation-inventory.tsv", inventory(ROWS + [("guide", name)]))
            self.refused(planted, "not a name every supported host can check out", name)

    def test_documentation_paths_are_regular_files(self):
        def executable(r: Repo) -> None:
            r.write("docs/guide.md", "# Guide\n", executable=True)
        self.refused(executable, "not a regular file of mode 100644", "an executable guide")

    def test_malformed_rows(self):
        for bad, problem in (
            ("guide\tdocs/guide.md\tagain\n", "classed twice"),
            ("prose\tdocs/x.md\treaders\n", "unknown class"),
            ("guide\tdocs/guide.md\n", "not `class<TAB>path<TAB>readers`"),
            ("guide\t-docs/x.md\treaders\n", "is not a plain path"),
        ):
            self.refused(lambda r, bad=bad: r.write(".github/documentation-inventory.tsv", inventory() + bad), problem, bad)

    def test_readers_outside_the_route(self):
        self.refused(lambda r: r.write("crates/conformance/src/cases/doc.rs",
                                       'const D: &str = include_str!("../../../../docs/guide.md");\n'),
                     "compiles in `../../../../docs/guide.md`", "an include_str! of a guide")
        self.refused(lambda r: r.write("src/doc.rs", 'const D: &[u8] = include_bytes!(concat!(env!("X"), "/assets/lexlean-logo.png"));\n'),
                     "the file name of a documentation path", "an include_bytes! of a logo")
        self.refused(lambda r: r.write("crates/lexlean/Cargo.toml", '[package]\nname = "lexlean"\nreadme = "../../docs/guide.md"\n'),
                     "`readme` reads the documentation path docs/guide.md", "a manifest whose readme is a guide")
        self.refused(lambda r: r.write("crates/other/Cargo.toml", '[package]\nname = "other"\nreadme = "../../README.md"\n'),
                     "`readme` reads the documentation path README.md", "a second crate that packages the README")
        self.refused(lambda r: r.write("Cargo.toml", '[workspace.package]\nlicense-file = "docs/guide.md"\n'),
                     "`license-file` reads the documentation path docs/guide.md", "a workspace license file that is a guide")

    def test_the_link_audit_reads_every_documentation_path(self):
        for old, new in (('["docs/"]', '["guides/"]'), ('["README.md"]', '["INDEX.md"]'),
                         ('("assets/lexlean-logo.svg", "svg"),\n', "")):
            self.refused(lambda r, old=old, new=new: r.write("xtask/src/audit.rs", AUDIT_RS.replace(old, new)),
                         "audit-documentation (xtask/src/audit.rs) does not read it", f"the audit without {old}")

    def test_the_two_encodings_of_the_classes_agree(self):
        paths = ["README.md", "docs/README.md", "docs/a.md", "docs/a/b.md", "docs.md", "mydocs/a.md", "docs/a.txt",
                 "assets/lexlean-logo.png", "assets/lexlean-logo.svg", "assets/other.png", "README.md.bak", "src/README.md"]
        for klass in inventory_check.DOCUMENTATION_CLASSES + ("fixture", "ci", "banner"):
            for path in paths:
                shell = subprocess.run(
                    ["bash", "-c", 'source "$1"; documentation_class "$2" "$3"', "-", str(CLASSIFIER), klass, path],
                    capture_output=True).returncode == 0
                self.assertEqual(shell, inventory_check.fits(klass, path), f"{klass} {path}")


if __name__ == "__main__":
    unittest.main()
