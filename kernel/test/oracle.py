"""What the kernel's generation must answer, written without the kernel.

    python3 oracle.py                       prints, for every case, the request, what each media type says of the
                                            answer, and the answer; then the lines the driver must print of the seeds
                                            and the documents
    python3 oracle.py requests              prints the requests alone, then the seeds and the documents the driver reads
    python3 oracle.py documents REPO OUT    judges what the driver wrote of each document (see `documents`)

A case is a media type and a seed. The seeds are JSON of integers, ASCII strings, arrays and objects only, where the
canonical form of uor-addr is `json.dumps(sort_keys=True, separators=(',', ':'))`, with Python's own SHA-256 for the
label. None is a semantic module, so none has a notation, and the seeds that are no JSON are no notation either (a
bare word is one: the generic notation reads it as a declaration).

A document is a committed module of the repository, which `lexlean fmt --check` holds canonical. Of each the kernel
must answer its body for `application/x-tex`, byte for byte: the oracle of the notation is the committed source.
"""
import hashlib
import json
import os
import re
import sys

JSON, TEX, KAPPA = 'application/json', 'application/x-tex', 'kappa'
SEEDS = ['[3,1,2]', '[ 3, 1 ,2 ]', '{"b":1,"a":[2,{"d":"x","c":0}]}', '{ "a" : [ 2 , { "c" : 0 , "d" : "x" } ] , "b" : 1 }',
         '0', '"lexlean"', '[]', '{}', '[1', '{"a":}', ')(', '']
TYPES = [JSON, TEX, KAPPA, '', 'text/plain', 'application/jso']
SHAPELESS = ['[1]', 'application/json', '']
DOCUMENTS = ['kernel/src/Generation.lex.tex', 'kappa/src/Label.lex.tex', 'kappa/src/Axis.lex.tex', 'stdlib/src/Text.lex.tex',
             'stdlib/src/Json.lex.tex', 'bootstrap/src/ContentId.lex.tex', 'bootstrap/src/SurfaceModule.lex.tex']
OPEN, CLOSE = '\\begin{semanticmodule}', '\\end{semanticmodule}'
SPEC = 'lexlean/semantic-module/3'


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
        return ('refused: the seed is neither one JSON document nor a semantic module of language 1.2, '
                'so it has no canonical form and no kappa')
    if media == JSON:
        return form
    if media == KAPPA:
        return 'sha256:' + hashlib.sha256(form.encode()).hexdigest()
    if media == TEX:
        return 'refused: the seed\'s canonical form is no semantic module of language 1.2, so it has no notation'
    if media == '':
        return JSON + '\n' + TEX + '\n'
    return 'refused: the kernel has no facet of media type ' + media + ', and its facets are application/json and application/x-tex'


def conforms(media, artifact):
    if media == JSON:
        return canonical(artifact) == artifact
    if media == KAPPA:
        return re.fullmatch(r'sha256:[0-9a-f]{64}', artifact) is not None
    return False        # no answer to a case is the notation of a semantic module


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
    # of a document: its notation conforms; the notation is its own seed; the document, its notation and its form have
    # one kappa; and the form's notation is the document's
    out += ['document %d %s 11111' % (n, d) for n, d in enumerate(DOCUMENTS)]
    return out


def documents(repo, out):
    """what the driver wrote of each document, judged: `<n>.tex` is the document's body; `<n>.json` is canonical JSON
    of a semantic module of language 1.2; and `<n>.kappa` is the label of `<n>.json`."""
    bad = []
    for n, path in enumerate(DOCUMENTS):
        source = open(os.path.join(repo, path), 'rb').read().replace(b'\r\n', b'\n').decode()
        body = source[source.index(OPEN + '\n') + len(OPEN) + 1:source.index(CLOSE)]      # after the opening's line

        def read(kind):
            return open(os.path.join(out, '%d.%s' % (n, kind)), 'rb').read().decode()
        if read('tex') != body:
            bad.append(path + ': the notation is not the committed body')
        form = read('json')
        try:
            value = json.loads(form)
            if not isinstance(value, dict) or value.get('spec') != SPEC:
                bad.append(path + ': the form names another spec')
            if json.dumps(value, sort_keys=True, separators=(',', ':'), ensure_ascii=False) != form:
                bad.append(path + ': the form is not canonical')
        except ValueError:
            bad.append(path + ': the form is no JSON')
        if read('kappa') != 'sha256:' + hashlib.sha256(form.encode()).hexdigest():
            bad.append(path + ': the kappa is not the label of the form')
    return bad


if __name__ == '__main__':
    if sys.argv[1:] == ['requests']:
        sys.stdout.write(''.join(shown(r) + '\n' for r in requests())
                         + ''.join('seed ' + shown(s) + '\n' for s in SEEDS if s and canonical(s) is not None)
                         + ''.join('document %d %s\n' % (n, d) for n, d in enumerate(DOCUMENTS)))
    elif sys.argv[1:2] == ['documents']:
        found = documents(sys.argv[2], sys.argv[3])
        sys.stdout.write(''.join(b + '\n' for b in found))
        sys.exit(1 if found else 0)
    else:
        sys.stdout.write('\n'.join(lines()) + '\n')
