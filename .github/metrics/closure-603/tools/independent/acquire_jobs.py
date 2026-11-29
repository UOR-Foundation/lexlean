"""Read-only GitHub job acquisition; no qualification or retry authority."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

from job_pages import Hold, integer, require, unique, validate

REPO = 'UOR-Foundation/lexlean'
META = ('id', 'head_sha', 'run_attempt', 'status', 'conclusion', 'updated_at',
        'event', 'workflow_id')
JOB = ('id', 'run_attempt', 'run_id', 'head_sha', 'name', 'status', 'conclusion',
       'started_at', 'completed_at', 'runner_id', 'labels')


def get(path):
    return subprocess.run(['gh', 'api', '--method', 'GET', path], check=True,
                          stdout=subprocess.PIPE, timeout=120).stdout


def parse(raw):
    return json.loads(raw, object_pairs_hook=unique)


def capture(run, head, out, read=get):
    require(integer(run, 1), 'invalid run ID')
    require(isinstance(head, str) and re.fullmatch('[0-9a-f]{40}', head), 'expected head required')
    out = Path(out)
    require(not out.exists(), 'output directory must be new')
    root = f'repos/{REPO}/actions/runs/{run}'
    before = read(root)
    meta = parse(before)
    require(meta.get('id') == run and meta.get('head_sha') == head and
            meta.get('status') == 'completed' and integer(meta.get('run_attempt'), 1) and
            all(meta.get(k) is not None for k in META) and
            meta.get('repository', {}).get('full_name', '').lower() == REPO.lower(),
            'wrong or nonterminal run')
    files = {'run-before.json': before}
    inventories = []
    for size in (50, 30):
        def page(n):
            return read(f'{root}/jobs?filter=all&per_page={size}&page={n}')
        pages = {1: page(1)}
        total = parse(pages[1]).get('total_count')
        require(integer(total, 0) and total <= 10000, 'invalid or excessive count')
        for n in range(2, (total + size - 1) // size + 1):
            pages[n] = page(n)
        validate(run, size, pages, {n: hashlib.sha256(b).hexdigest() for n, b in pages.items()})
        rows = [j for raw in pages.values() for j in parse(raw)['jobs']]
        require(all(j.get('head_sha') == head and j['run_attempt'] <= meta['run_attempt'] and
                    j.get('status') == 'completed' and j.get('conclusion') is not None
                    for j in rows), 'foreign head, attempt or nonterminal job')
        inventories.append({(j['id'], j['run_attempt']): [j.get(k) for k in JOB] for j in rows})
        files.update({f'jobs-all-p{n}-of{size}.json': b for n, b in pages.items()})
    require(inventories[0] == inventories[1], 'cross-pagination inventory drift')
    after = read(root)
    final = parse(after)
    require(all(final.get(k) == meta[k] for k in META) and
            final.get('repository', {}).get('full_name') == meta['repository']['full_name'],
            'run changed during acquisition')
    files['run-after.json'] = after
    manifest = {'status': 'CAPTURE_COMPLETE', 'repository': REPO, 'run': run, 'head': head,
                'jobs': len(inventories[0]), 'qualification': 'NOT_ASSESSED',
                'sha256': {k: hashlib.sha256(b).hexdigest() for k, b in sorted(files.items())}}
    out.mkdir(parents=True, exist_ok=False)
    for name, raw in files.items():
        (out / name).write_bytes(raw)
    (out / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    return manifest


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('run', type=int)
    p.add_argument('head')
    p.add_argument('output')
    a = p.parse_args()
    print(json.dumps(capture(a.run, a.head, a.output)))
