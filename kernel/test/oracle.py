"""What the kernel's generation must answer, written without the kernel: Python's own JSON and SHA-256.

    python3 oracle.py            prints, for every case, the request, the answer, and what each media type says of the answer

A case is a media type and a seed. The seeds are JSON of integers, ASCII strings, arrays and objects only, where the
canonical form of uor-addr is `json.dumps(sort_keys=True, separators=(',', ':'))`.
"""
import hashlib
import json
import re

JSON, TEX, KAPPA = 'application/json', 'application/x-tex', 'kappa'
SEEDS = ['[3,1,2]', '[ 3, 1 ,2 ]', '{"b":1,"a":[2,{"d":"x","c":0}]}', '{ "a" : [ 2 , { "c" : 0 , "d" : "x" } ] , "b" : 1 }',
         '0', '"lexlean"', '[]', '{}', '[1', '{"a":}', 'lexlean', '']
TYPES = [JSON, TEX, KAPPA, '', 'text/plain', 'application/jso']
SHAPELESS = ['[1]', 'application/json', '']


def canonical(seed):
    try:
        return json.dumps(json.loads(seed), sort_keys=True, separators=(',', ':'))
    except ValueError:
        return None


def generate(request):
    if '\t' not in request:
        return 'refused: a request is a media type, a tab, then the seed, and an empty media type asks for the kernel\'s facets'
    media, seed = request.split('\t', 1)
    if seed == '':
        return 'refused: the seed is empty, so there is nothing to generate from'
    form = canonical(seed)
    if form is None:
        return 'refused: the seed is not one JSON document, so it has no canonical form and no kappa'
    if media == JSON:
        return form
    if media == KAPPA:
        return 'sha256:' + hashlib.sha256(form.encode()).hexdigest()
    if media == TEX:
        return '\\begin{lexlean}{Seed}\n\\begin{semanticmodule}\n\\semanticdata{' + form + '}\n\\end{semanticmodule}\n\\end{lexlean}\n'
    if media == '':
        return JSON + '\n' + TEX + '\n'
    return 'refused: the kernel has no facet of media type ' + media + ', and its facets are application/json and application/x-tex'


def conforms(media, artifact):
    if media == JSON:
        return canonical(artifact) == artifact
    if media == KAPPA:
        return re.fullmatch(r'sha256:[0-9a-f]{64}', artifact) is not None
    if media == TEX:
        return artifact.startswith('\\begin{lexlean}{')
    return False


def requests():
    return [m + '\t' + s for s in SEEDS for m in TYPES] + SHAPELESS


def shown(text):
    return text.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', '\\t')


def lines():
    # kappa-registry's label of the blob `hello world` (its conformance test `blob_kappa_is_sha256`)
    out = ['registry sha256:b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9']
    for r in requests():
        answer = generate(r)
        marks = ''.join('1' if conforms(m, answer) else '0' for m in (JSON, TEX, KAPPA))
        out.append(shown(r) + ' => ' + marks + ' ' + shown(answer))
    # the canonical form is its own seed, and two spellings of one seed have one kappa
    for s in SEEDS:
        form = canonical(s) if s else None
        if form is not None:
            out.append('fixed ' + str(generate(JSON + '\t' + form) == form) + ' ' + str(generate(KAPPA + '\t' + form) == generate(KAPPA + '\t' + s)))
    return out


if __name__ == '__main__':
    import sys
    if sys.argv[1:] == ['requests']:
        sys.stdout.write(''.join(shown(r) + '\n' for r in requests()) + ''.join('seed ' + shown(s) + '\n' for s in SEEDS if s and canonical(s) is not None))
    else:
        sys.stdout.write('\n'.join(lines()) + '\n')
