"""Matched experiment matrix review; never authorizes production or hosted CI."""
from statistics import median
from experiment_acceptance import require, positive_int, nonnegative, validate


RESOURCE_KEYS = ('peak_rustc_rss_mib', 'max_swap_mib', 'min_avail_gib', 'target_bytes')


def review(chunks, variants, reps, cells, limits):
    """Expected inventories and limits must be frozen independently of results.

    cells: [{'receipt': exp_group receipt, 'outputs': per-chunk output map}].
    Report paired build+execute wall (not complete case or billed time).
    Resource limits apply to reported metrics only, not unsampled peaks.
    """
    require(isinstance(variants, list) and variants and all(isinstance(v, str) and v != 'base' for v in variants), 'invalid variant plan')
    require(len(set(variants)) == len(variants), 'duplicate variant')
    require(isinstance(reps, list) and len(reps) >= 2 and all(positive_int(r) for r in reps), 'at least two planned repetitions')
    require(len(set(reps)) == len(reps), 'duplicate repetition')
    require(isinstance(limits, dict) and set(limits) == set(RESOURCE_KEYS) and all(nonnegative(x) for x in limits.values()), 'resource limits required')
    expected = {(v, r) for v in ['base', *variants] for r in reps}
    require(isinstance(cells, list), 'missing matrix')
    by = {}
    for cell in cells:
        receipt = cell['receipt']
        key = (receipt.get('variant'), receipt.get('rep'))
        require(positive_int(key[1]) and key in expected and key not in by, 'unexpected or duplicate cell')
        require(type(receipt.get('jobs')) is int and receipt['jobs'] == 2, 'changed jobs safeguard')
        for k in RESOURCE_KEYS:
            value = receipt.get(k)
            require(nonnegative(value), 'missing or invalid resource metric: ' + k)
            require(value >= limits[k] if k == 'min_avail_gib' else value <= limits[k], 'resource limit crossed: ' + k)
        by[key] = cell
    require(set(by) == expected, 'incomplete matrix')
    first = by[('base', reps[0])]['outputs']
    results = []
    for v in variants:
        pairs = []
        for r in reps:
            a, b = by[('base', r)], by[(v, r)]
            ar, br = a['receipt'], b['receipt']
            validate(chunks, ar, br, a['outputs'], b['outputs'])
            require(all(a['outputs'][c]['stdout_sha256'] == first[c]['stdout_sha256'] for c in chunks), 'baseline output drift across repetitions')
            aw = ar['build_wall_s'] + ar['exec_wall_s']
            bw = br['build_wall_s'] + br['exec_wall_s']
            pairs.append({'rep': r, 'base_s': aw, 'treatment_s': bw,
                          'delta_s': bw - aw, 'delta_pct': 100 * (bw / aw - 1)})
        results.append({'variant': v, 'pairs': pairs,
                        'median_paired_delta_pct': median(p['delta_pct'] for p in pairs),
                        'all_pairs_faster': all(p['delta_s'] < 0 for p in pairs)})
    return {'status': 'MATCHED_SUBSET_MATRIX', 'results': results,
            'qualification': 'NOT_ASSESSED', 'provenance': 'CALLER_SUPPLIED_NOT_AUTHENTICATED'}
