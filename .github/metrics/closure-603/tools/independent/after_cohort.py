"""Offline prospective cohort membership preflight; not a provider fetcher.

Policy proposal: complete read-only enumeration of merged PRs through an
explicit cutoff, strictly after activation. Classifications must come from
an independent, predeclared ordinary-PR rule, never outcome or CI cost.
Receipts are caller-supplied and must be separately authenticated. No claim
that this proves API completeness or that a selected PR is qualified.
"""
from datetime import datetime, timezone

class Hold(ValueError):
    pass

def need(ok, message):
    if not ok:
        raise Hold(message)

def positive(x):
    return type(x) is int and x > 0

def instant(x):
    need(isinstance(x, str), 'timestamp missing')
    try:
        t = datetime.fromisoformat(x.replace('Z', '+00:00'))
    except ValueError as e:
        raise Hold('invalid timestamp') from e
    need(t.tzinfo is not None, 'timestamp must be zoned')
    return t.astimezone(timezone.utc)

def select(*, activation, activation_pr, cutoff, pages, classifications, limit=50, previous=()):
    """Pages are a cursor-linked enumeration of the requested merge window.

    Each page: cursor, next_cursor, complete (bool), rows. Last next_cursor
    is None. Rows: pr, merged_at, head, base, merge_commit. All identities
    are required. classifications maps PR to {'ordinary': bool, 'reason': str};
    exclusions and unknowns cannot be silently inferred. previous is a
    previously published ordered prefix of selected PR IDs.
    """
    start, end = instant(activation), instant(cutoff)
    need(end > start and positive(activation_pr) and positive(limit), 'invalid boundary')
    need(isinstance(pages, list) and pages, 'no enumeration receipts')
    need(isinstance(classifications, dict), 'classification map missing')
    rows, cursors, expected_cursor = {}, set(), None
    boundary = []
    for i, p in enumerate(pages):
        need(p.get('complete') is True and p.get('cursor') == expected_cursor, 'incomplete page or cursor chain')
        cursor = p.get('cursor')
        need(cursor is None or (isinstance(cursor, str) and bool(cursor)), 'invalid cursor')
        need(cursor not in cursors, 'repeated cursor')
        cursors.add(cursor)
        need(isinstance(p.get('rows'), list), 'missing rows')
        for r in p['rows']:
            n = r.get('pr')
            need(positive(n) and n not in rows, 'invalid or duplicate PR')
            t = instant(r.get('merged_at'))
            need(start <= t <= end, 'outside acquisition window')
            for key in ('head', 'merge_commit'):
                h = r.get(key)
                need(isinstance(h,str) and len(h)==40 and all(c in '0123456789abcdef' for c in h), 'invalid source identity')
            need(isinstance(r.get('base'), str) and r['base'], 'missing base')
            rows[n] = (t,r)
            if t == start and n != activation_pr:
                boundary.append(n)
            need(n != activation_pr or t == start, 'activation PR timestamp drift')
        expected_cursor = p.get('next_cursor')
        need((expected_cursor is None) == (i == len(pages)-1), 'truncated or excess enumeration')
    need(not boundary, 'ambiguous activation-second ordering; require authoritative order')
    candidates = {n:(t,r) for n,(t,r) in rows.items() if t>start}
    need(set(classifications)==set(candidates), 'classification coverage mismatch')
    ordinary, excluded = [], []
    for n,(t,r) in sorted(candidates.items(), key=lambda x:(x[1][0],x[0])):
        c = classifications[n]
        need(type(c.get('ordinary')) is bool and isinstance(c.get('reason'),str) and c['reason'].strip(), 'unresolved classification')
        (ordinary if c['ordinary'] else excluded).append((t,n,r,c['reason']))
    if len(ordinary)>limit:
        need(ordinary[limit-1][0]!=ordinary[limit][0], 'ambiguous cutoff tie; require authoritative order')
    selected = ordinary[:limit]
    ids = [n for _,n,_,_ in selected]
    need(list(previous)==ids[:len(previous)], 'previous cohort prefix drift; investigate, do not overwrite')
    return {'membership_status':'COMPLETE' if len(ids)==limit else 'PROVISIONAL',
            'selected':[r for _,_,r,_ in selected], 'excluded':[{'pr':n,'reason':reason} for _,n,_,reason in excluded],
            'enumerated':len(rows), 'ordinary':len(ordinary), 'remaining':limit-len(ids),
            'qualification_status':'NOT_ASSESSED', 'receipt_provenance':'CALLER_SUPPLIED_NOT_AUTHENTICATED'}
