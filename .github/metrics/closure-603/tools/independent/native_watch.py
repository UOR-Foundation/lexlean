"""Advisory CI-04 evaluation of caller-supplied native-lane receipts.
No acquisition, lane classification, comparability or inventory authentication.
"""
from collections import defaultdict

GIB = 1 << 30
HARD = {'correctness_failure', 'timeout', 'oom'}
OUTCOMES = HARD | {'success', 'infrastructure_failure', 'cancelled', 'unknown'}


def integer(value, minimum):
    return type(value) is int and value >= minimum


def evaluate(rows):
    if not isinstance(rows, list) or not rows:
        raise ValueError('nonempty receipt list required')
    groups = defaultdict(lambda: defaultdict(set))
    hard, incomplete, warnings, seen = [], [], [], set()
    for r in rows:
        identity = tuple(r.get(k) for k in ('run_id', 'attempt', 'job_id'))
        if not all(integer(x, 1) for x in identity) or identity in seen:
            raise ValueError('invalid or duplicate execution identity')
        seen.add(identity)
        lane, comparable = r.get('lane'), r.get('comparison_key')
        if not all(isinstance(x, str) and x.strip() for x in (lane, comparable)):
            raise ValueError('independent lane and comparison key required')
        outcome = r.get('outcome')
        if outcome not in OUTCOMES:
            raise ValueError('invalid outcome')
        if outcome in HARD:
            hard.append(identity)
        signals = set()
        missing = []
        for key, minimum in (('elapsed_s', 0), ('timeout_s', 1),
                             ('min_available_bytes', 0), ('peak_swap_bytes', 0)):
            value = r.get(key)
            if value is None:
                missing.append(key)
            elif not integer(value, minimum):
                raise ValueError('invalid metric: ' + key)
        if not {'elapsed_s', 'timeout_s'}.intersection(missing):
            if 5 * r['elapsed_s'] >= 4 * r['timeout_s']:
                signals.add('timeout_budget')
        if 'min_available_bytes' not in missing and r['min_available_bytes'] <= GIB:
            signals.add('memory_available')
        if 'peak_swap_bytes' not in missing and r['peak_swap_bytes'] >= 3 * GIB:
            signals.add('swap')
        if missing or outcome != 'success':
            incomplete.append({'identity': identity, 'missing': missing, 'outcome': outcome})
        if signals:
            warnings.append({'identity': identity, 'lane': lane, 'signals': sorted(signals)})
            # A missing unrelated metric cannot erase a known warning.
            if outcome == 'success':
                groups[(lane, comparable)][identity[0]].update(signals)
    repeated = [{'lane': lane, 'comparison_key': key, 'runs': sorted(runs)}
                for (lane, key), runs in sorted(groups.items()) if len(runs) >= 2]
    status = ('REOPEN' if hard or repeated else 'WARN' if warnings else
              'INCOMPLETE' if incomplete else 'NO_WARNING_IN_SUPPLIED_RECEIPTS')
    return {'status': status, 'hard_failures': hard, 'repeated': repeated,
            'warnings': warnings, 'incomplete': incomplete,
            'provenance': 'CALLER_SUPPLIED_NOT_AUTHENTICATED'}
