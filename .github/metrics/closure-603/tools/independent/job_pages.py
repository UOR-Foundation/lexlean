"""Offline validation of a frozen filter=all job-page acquisition.

Independent expected run ID and byte digests are caller supplied. This checks
page completeness, not provider authenticity or normative job obligations.
"""
import hashlib
import json


class Hold(ValueError):
    pass


def require(condition, reason):
    if not condition:
        raise Hold(reason)


def integer(value, minimum):
    return type(value) is int and value >= minimum


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, 'duplicate JSON key: ' + key)
        result[key] = value
    return result


def validate(run_id, per_page, pages, expected_digests):
    require(integer(run_id, 1), 'invalid run ID')
    require(integer(per_page, 1) and per_page <= 100, 'invalid page size')
    require(isinstance(pages, dict) and pages, 'no page receipts')
    require(isinstance(expected_digests, dict), 'digest inventory required')
    require(all(integer(n, 1) for n in pages) and
            all(integer(n, 1) for n in expected_digests), 'invalid page number')
    require(set(pages) == set(expected_digests), 'page digest coverage mismatch')
    require(set(pages) == set(range(1, len(pages) + 1)), 'page sequence gap')
    total = None
    identities = set()
    for number in sorted(pages):
        raw = pages[number]
        require(isinstance(raw, bytes), 'raw page bytes required')
        require(hashlib.sha256(raw).hexdigest() == expected_digests[number], 'page digest mismatch')
        try:
            doc = json.loads(raw, object_pairs_hook=unique)
        except (ValueError, UnicodeError) as exc:
            raise Hold('invalid page JSON') from exc
        require(isinstance(doc, dict), 'invalid page object')
        count = doc.get('total_count')
        require(integer(count, 0), 'invalid advertised count')
        if total is None:
            total = count
            require(len(pages) == max(1, (total + per_page - 1) // per_page), 'page count mismatch')
        require(count == total, 'advertised count drift')
        jobs = doc.get('jobs')
        require(isinstance(jobs, list), 'missing jobs array')
        require(len(jobs) == min(per_page, max(0, total - (number - 1) * per_page)), 'page length mismatch')
        for job in jobs:
            require(isinstance(job, dict), 'invalid job row')
            require(integer(job.get('run_id'), 1) and job['run_id'] == run_id, 'foreign run')
            require(integer(job.get('id'), 1) and integer(job.get('run_attempt'), 1), 'invalid job identity')
            identity = (job['id'], job['run_attempt'])
            require(identity not in identities, 'duplicate job/attempt')
            identities.add(identity)
    require(len(identities) == total, 'job count mismatch')
    return {'status': 'COMPLETE_PAGE_SET', 'run_id': run_id, 'jobs': total,
            'pages': len(pages), 'provenance': 'CALLER_SUPPLIED_NOT_AUTHENTICATED',
            'qualification': 'NOT_ASSESSED'}
