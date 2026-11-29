"""Read-only attempt acquisition; no retry, allocation or acceptance authority."""
import hashlib
import json
from pathlib import Path
import re
import subprocess

REPO = 'UOR-Foundation/lexlean'
FIELDS = ('id', 'run_id', 'run_attempt', 'head_sha', 'name', 'status',
          'conclusion', 'started_at', 'completed_at', 'runner_id', 'labels')
META = ('id', 'head_sha', 'run_attempt', 'status', 'conclusion', 'updated_at',
        'event', 'workflow_id')


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def integer(value, minimum=1):
    return type(value) is int and value >= minimum


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'duplicate JSON key')
        result[key] = value
    return result


def read_api(path):
    return subprocess.run(['gh', 'api', '--method', 'GET', path], check=True,
                          stdout=subprocess.PIPE, timeout=120).stdout


def capture(run, head, output, read=read_api):
    require(integer(run), 'invalid run')
    require(isinstance(head, str) and re.fullmatch('[0-9a-f]{40}', head), 'invalid head')
    output = Path(output)
    require(not output.exists(), 'output must be new')
    root = f'repos/{REPO}/actions/runs/{run}'
    files = {}

    def read_json(name, path):
        raw = read(path)
        require(isinstance(raw, bytes), 'raw receipt required')
        obj = json.loads(raw, object_pairs_hook=unique)
        require(isinstance(obj, dict), 'object required')
        files[name] = raw
        return obj

    def metadata(name, path, attempt=None):
        m = read_json(name, path)
        require(integer(m.get('id')) and m['id'] == run and m.get('head_sha') == head
                and m.get('status') == 'completed' and integer(m.get('run_attempt'))
                and all(m.get(k) is not None for k in META)
                and isinstance(m['conclusion'], str) and bool(m['conclusion'])
                and m.get('repository', {}).get('full_name', '').lower() == REPO.lower()
                and (attempt is None or m['run_attempt'] == attempt), 'wrong run metadata')
        return m

    before = metadata('run-before.json', root)
    latest = before['run_attempt']
    require(latest <= 100, 'attempt bound exceeded')

    def pages(prefix, path, attempt=None):
        inventory = {}
        total = None
        n = 1
        while True:
            obj = read_json(f'{prefix}-{n}.json', f'{path}&per_page=50&page={n}')
            count, jobs = obj.get('total_count'), obj.get('jobs')
            require(integer(count, 0) and count <= 10000, 'invalid count')
            if total is None:
                total = count
            require(count == total and isinstance(jobs, list)
                    and len(jobs) == min(50, max(0, total - (n-1)*50)), 'page drift')
            for j in jobs:
                require(isinstance(j, dict) and integer(j.get('id'))
                        and integer(j.get('run_id')) and j['run_id'] == run
                        and j.get('head_sha') == head and integer(j.get('run_attempt'))
                        and j['run_attempt'] <= latest
                        and (attempt is None or j['run_attempt'] == attempt)
                        and j.get('status') == 'completed'
                        and isinstance(j.get('conclusion'), str) and bool(j['conclusion']), 'job identity')
                key = (j['run_attempt'], j['id'])
                require(key not in inventory, 'duplicate receipt')
                inventory[key] = [j.get(k) for k in FIELDS]
            if n*50 >= total:
                break
            n += 1
        require(len(inventory) == total, 'incomplete pages')
        return inventory

    all_jobs = pages('all', f'{root}/jobs?filter=all')
    union = {}
    attempts = []
    for a in range(1, latest+1):
        path = f'{root}/attempts/{a}'
        m = metadata(f'attempt-{a}-meta.json', path, a)
        jobs = pages(f'attempt-{a}-jobs', f'{path}/jobs?filter=all', a)
        require(not union.keys() & jobs.keys(), 'overlapping attempt receipts')
        union.update(jobs)
        attempts.append({'attempt': a, 'conclusion': m['conclusion'], 'receipts': len(jobs)})
    require(union == all_jobs, 'all/per-attempt disagreement')
    after = metadata('run-after.json', root)
    require(all(before[k] == after[k] for k in META), 'run changed during capture')
    require(attempts[-1]['conclusion'] == before['conclusion'], 'latest conclusion mismatch')
    manifest = {'status': 'ATTEMPT_CAPTURE_COMPLETE', 'qualification': 'NOT_ASSESSED',
                'repository': REPO, 'run': run, 'head': head, 'attempts': attempts,
                'job_receipts': len(union),
                'sha256': {k: hashlib.sha256(v).hexdigest() for k, v in sorted(files.items())}}
    output.mkdir(parents=True, exist_ok=False)
    for name, raw in files.items():
        (output / name).write_bytes(raw)
    (output / 'manifest.json').write_text(json.dumps(manifest, indent=2)+'\n', encoding='utf-8')
    return manifest
