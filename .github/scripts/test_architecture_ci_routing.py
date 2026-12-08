"""Regression of the real governance planner against temporary Git trees."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class GovernanceRoutingTests(unittest.TestCase):
    def test_eligibility(self):
        scripts = Path(__file__).resolve().parent
        planner = (scripts.parent / 'ci-plan.sh').read_text()
        function = planner.split('governance_baseline() {', 1)[1].split(
            '\n# The documentation route, with its summary.', 1)[0]
        harness = 'governance_baseline() {' + function + '\n'
        harness += 'first_qualified_ancestor() { printf "%s\\n" "$BASELINE"; }\n'
        harness += 'if governance_baseline; then printf "%s\\n" "$impact_baseline"; else exit 1; fi\n'
        cases = (
            ('governance', 'docs/adr/new.md', True),
            ('functional', 'SPEC.md', False),
            ('policy', '.github/ci-plan.sh', False),
            ('unknown', 'other.md', False),
            ('nonmarkdown', 'docs/adr/script.py', False),
            ('docs', 'README.md', False),
            ('collision', 'docs/ADR/new.md', False),
            ('deletion', 'docs/adr/old.md', False),
            ('executable', 'docs/adr/new.md', False),
            ('missing-checker', 'docs/adr/new.md', False),
            ('symlink', 'docs/adr/new.md', False),
        )
        for kind, path, eligible in cases:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                def git(*args):
                    return subprocess.check_output(['git', *args], cwd=root,
                                                   stderr=subprocess.DEVNULL).decode().strip()
                def write(name, data):
                    dest = root / name
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    dest.write_text(data)
                git('init', '-q')
                git('config', 'user.email', 'test@example.invalid')
                git('config', 'user.name', 'Test')
                for name in ('architecture_impact.py', 'architecture_governance_scope.py'):
                    if kind != 'missing-checker':
                        write('.github/scripts/' + name, (scripts / name).read_text())
                write('docs/adr/old.md', 'old')
                write('README.md', 'old')
                git('add', '.')
                git('commit', '-qm', 'baseline')
                base = git('rev-parse', 'HEAD')
                if kind == 'deletion':
                    (root / path).unlink()
                elif kind == 'symlink':
                    (root / path).symlink_to('old.md')
                else:
                    write(path, 'new')
                    if kind == 'executable':
                        (root / path).chmod(0o755)
                if kind in ('functional', 'policy', 'unknown', 'nonmarkdown', 'collision', 'deletion'):
                    write('docs/adr/another.md', 'governance')
                git('add', '-A')
                git('commit', '-qm', 'candidate')
                result = subprocess.run(['bash', '-eu', '-o', 'pipefail', '-c', harness],
                                        cwd=root, env=dict(os.environ, BASELINE=base),
                                        text=True, capture_output=True, timeout=15)
                self.assertEqual(result.returncode == 0, eligible, result.stderr)
                if eligible:
                    self.assertEqual(result.stdout.strip(), base)
