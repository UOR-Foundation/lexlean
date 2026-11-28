"""Compare already validated all-job and per-attempt provider page sets.

No inference of allocation, root cause, or normative qualification.
"""
import re


class Hold(ValueError):
    pass


def require(ok, reason):
    if not ok:
        raise Hold(reason)


def positive(n):
    return type(n) is int and n > 0


FIELDS = ('id', 'run_id', 'run_attempt', 'head_sha', 'name', 'status',
          'conclusion', 'started_at', 'completed_at', 'runner_id')


def reconcile(run_id, head, latest, all_jobs, attempts):
    require(positive(run_id) and positive(latest), 'invalid run or attempt')
    require(isinstance(head, str) and re.fullmatch('[0-9a-f]{40}', head), 'invalid head')
    require(isinstance(attempts, dict) and all(positive(a) for a in attempts)
            and set(attempts) == set(range(1, latest + 1)), 'attempt coverage')

    def inventory(rows, attempt=None):
        require(isinstance(rows, list), 'jobs array required')
        result = {}
        for j in rows:
            require(isinstance(j, dict) and positive(j.get('id')) and
                    positive(j.get('run_id')) and j['run_id'] == run_id and
                    j.get('head_sha') == head and positive(j.get('run_attempt')) and
                    j['run_attempt'] <= latest and
                    (attempt is None or j['run_attempt'] == attempt), 'job identity')
            require(j.get('status') == 'completed' and isinstance(j.get('conclusion'), str)
                    and bool(j['conclusion']), 'nonterminal job')
            key = (j['run_attempt'], j['id'])
            require(key not in result, 'duplicate job receipt')
            result[key] = tuple(j.get(f) for f in FIELDS)
        return result

    union = {}
    outcomes = []
    for a in range(1, latest + 1):
        record = attempts[a]
        require(isinstance(record, dict) and isinstance(record.get('meta'), dict), 'attempt metadata required')
        m = record['meta']
        require(positive(m.get('id')) and m['id'] == run_id and m.get('head_sha') == head
                and positive(m.get('run_attempt')) and m['run_attempt'] == a
                and m.get('status') == 'completed' and isinstance(m.get('conclusion'), str)
                and bool(m['conclusion']), 'attempt metadata mismatch')
        jobs = inventory(record.get('jobs'), a)
        union.update(jobs)
        outcomes.append({'attempt': a, 'conclusion': m['conclusion'], 'receipts': len(jobs)})
    require(union == inventory(all_jobs), 'all-job/per-attempt disagreement')
    return {'status': 'ATTEMPT_INVENTORIES_MATCH', 'attempts': outcomes,
            'job_receipts': len(union), 'qualification': 'NOT_ASSESSED',
            'provenance': 'CALLER_SUPPLIED_NOT_AUTHENTICATED'}
