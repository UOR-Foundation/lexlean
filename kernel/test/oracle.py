"""What the kernel's generation must answer, written without the kernel.

    python3 oracle.py REPO                  prints every line the driver must print
    python3 oracle.py REPO requests         prints what the driver reads: the requests, the seeds, the stores and the
                                            requests to each, and the documents
    python3 oracle.py REPO documents OUT    judges what the driver wrote of each document (see `documents`)

A case is a media type and a seed. The seeds are JSON of integers, ASCII strings, arrays and objects only, where the
canonical form of uor-addr is `json.dumps(sort_keys=True, separators=(',', ':'))`, with Python's own SHA-256 for the
label. None is a semantic module, so none has a notation, and the seeds that are no JSON are no notation either (a
bare word is one: the generic notation reads it as a declaration).

A store is entries, each a media type, a tab, the label of its content, a tab, the content's length in decimal, a line
feed, the content, and a line feed. A bundle is the entries of a form's facets, so a bundle is a store.

A document is a committed module of language 1.2 of the repository, which `lexlean fmt --check` holds canonical. Of
each the kernel must answer its body for `application/x-tex`, byte for byte: the oracle of the notation is the
committed source, which is what the compiler writes.
"""
import glob
import hashlib
import json
import os
import re
import sys

JSON, TEX, KAPPA, BUNDLE = 'application/json', 'application/x-tex', 'kappa', 'application/x.lexlean.bundle'
SEEDS = ['[3,1,2]', '[ 3, 1 ,2 ]', '{"b":1,"a":[2,{"d":"x","c":0}]}', '{ "a" : [ 2 , { "c" : 0 , "d" : "x" } ] , "b" : 1 }',
         '0', '"lexlean"', '[]', '{}', '[1', '{"a":}', ')(', '']
TYPES = [JSON, TEX, KAPPA, BUNDLE, '', 'text/plain', 'application/jso']
SHAPELESS = ['[1]', 'application/json', '']
OPEN, CLOSE = '\\begin{semanticmodule}\n', '\\end{semanticmodule}'
SPEC = 'lexlean/semantic-module/3'
PROJECTS = ['bootstrap', 'kappa', 'kernel', 'std-models', 'std-reasoning', 'stdlib', 'examples/*']
# A document larger than LARGEST is left out, and one larger than SMALL is not asked back from its JSON: the standard
# library's `JsonRead` and the readers of the notation take time that grows faster than the text they read (README.md).
LARGEST = int(os.environ.get('KERNEL_LARGEST', '16384'))
SMALL = 8192
ALWAYS = ['examples/collections/src/Main.lex.tex']       # the module that holds a scalar outside Latin-1


def canonical(seed):
    try:
        return json.dumps(json.loads(seed), sort_keys=True, separators=(',', ':'))
    except ValueError:
        return None


def label(content):
    return 'sha256:' + hashlib.sha256(content.encode()).hexdigest()


def entry(media, content):
    return media + '\t' + label(content) + '\t' + str(len(content.encode())) + '\n' + content + '\n'


def route(media, form):
    if media == JSON:
        return form
    if media == KAPPA:
        return label(form)
    known = [written for written, of in NOTATION_OF.items() if of == form]      # the modules the oracle knows by heart
    if media == TEX:
        return known[0] if known else 'refused: the seed\'s canonical form is no semantic module of language 1.2, so it has no notation'
    if media == BUNDLE:
        return entry(JSON, form) + (entry(TEX, known[0]) if known else '')
    if media == '':
        return JSON + '\n' + TEX + '\n' + BUNDLE + '\n'
    return ('refused: the kernel has no facet of media type ' + media
            + ', and its facets are application/json, application/x-tex and application/x.lexlean.bundle')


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
    return route(media, form)


def entries(store):
    """the entries of a store in order, then whether the whole of it was entries."""
    out, at = [], 0
    while at < len(store):
        found = re.compile(r'([^\t]*)\t([^\t]*)\t(0|[1-9][0-9]*)\n').match(store, at)
        if found is None:
            return out, False
        count = int(found.group(3))
        content = store[found.end():found.end() + count]
        if len(content) != count or store[found.end() + count:found.end() + count + 1] != '\n':
            return out, False
        out.append((found.group(1), found.group(2), content))
        at = found.end() + count + 1
    return out, True


def generate_from(store, request):
    if '\t' not in request:
        return 'refused: a request to a store is a media type, a tab, then a kappa'
    media, name = request.split('\t', 1)
    if re.fullmatch(r'sha256:[0-9a-f]{64}', name) is None:
        return 'refused: ' + name + ' is no kappa, which is sha256: and 64 lowercase hexadecimal digits'
    for kind, named, content in entries(store)[0]:
        if named == name and kind == JSON:
            if label(content) == name and canonical(content) == content:
                return route(media, content)
            return 'refused: the store\'s entry of ' + name + ' is not a canonical form of that kappa, so nothing is generated from it'
    return 'refused: the store holds no canonical form of ' + name


# A module's form and notation, and another module's notation, as kernel/EXAMPLE.md records the kernel's answers. The
# oracle cannot read a notation, so it knows these three by heart: which notation is one, and which form it is of.
DOUBLE = ('{"declarations":[{"body":{"kind":"add","left":{"kind":"var","name":"n"},"right":{"kind":"var","name":"n"}},'
          '"kind":"definition","name":"double","parameters":[{"name":"n","type":{"kind":"nat"}}],"result":{"kind":"nat"}}],'
          '"spec":"lexlean/semantic-module/3"}')
DOUBLE_NOTATION = 'definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}\n'
TWICE_NOTATION = 'definition{name: twice, parameters: [n : Nat], result: Nat, body: (n + n)}\n'
NOTATION_OF = {DOUBLE_NOTATION: DOUBLE, TWICE_NOTATION: DOUBLE.replace('"name":"double"', '"name":"twice"')}


def entry_conforms(kind, content):
    return canonical(content) == content if kind == JSON else kind == TEX and content in NOTATION_OF


def sound(store):
    """a store's integrity: it is entries to its last byte, each content under its own label and of its media type."""
    found, whole = entries(store)
    return bool(store) and whole and all(label(c) == n and entry_conforms(k, c) for k, n, c in found)


def coherent(store):
    """a bundle: a form, and at most the notation of that form, and nothing else."""
    found, whole = entries(store)
    if not (sound(store) and found[0][0] == JSON and len(found) <= 2):
        return False
    return len(found) == 1 or (found[1][0] == TEX and NOTATION_OF[found[1][2]] == found[0][2])


def conforms(media, artifact):
    if media == JSON:
        return canonical(artifact) == artifact
    if media == KAPPA:
        return re.fullmatch(r'sha256:[0-9a-f]{64}', artifact) is not None
    if media == BUNDLE:
        return coherent(artifact)
    return False        # no answer to a case is the notation of a semantic module


def requests():
    return [m + '\t' + s for s in SEEDS for m in TYPES] + SHAPELESS


def stores():
    """each store with the requests made to it."""
    forms = [canonical(s) for s in SEEDS if s and canonical(s) is not None]
    held = ''.join(entry(JSON, f) for f in forms)
    asked = [m + '\t' + label(f) for f in forms[:3] for m in TYPES]
    asked += [JSON + '\t' + label('[4]'), JSON + '\tsha256:XYZ', JSON + '\t', 'nokappa', KAPPA + '\t' + label('{}').upper()]
    one, two = label('[1]'), label('[ 1 ]')
    forged = JSON + '\t' + one + '\t3\n[2]\n'                       # another content under a form's label
    loose = JSON + '\t' + two + '\t5\n[ 1 ]\n'                      # a content that is not canonical, under its own label
    cut = entry(JSON, '[1]')[:-2]                                   # an entry shorter than it says
    out = [(held, asked), (forged, [JSON + '\t' + one]), (loose, [JSON + '\t' + two]), (cut, [JSON + '\t' + one]),
           ('', [JSON + '\t' + one])]
    # a bundle is bound to one form: the form and its notation; the form alone; the form of one module with the
    # notation of another, each under its own true label; a notation alone; and a bundle with an entry after it
    of = TEX + '\t' + label(DOUBLE)
    whole = entry(JSON, DOUBLE) + entry(TEX, DOUBLE_NOTATION)
    out += [(whole, [of]), (entry(JSON, DOUBLE), []), (entry(JSON, DOUBLE) + entry(TEX, TWICE_NOTATION), [of]),
            (entry(TEX, DOUBLE_NOTATION), [of]), (whole + entry(JSON, '[1]'), [of])]
    # resolution is of one entry: the form's entry answers though a later entry is forged or cut short, and it does
    # not answer when an entry before it is cut short, which is where the reading of a store stops
    out += [(entry(JSON, '[1]') + forged.replace(one, two), [JSON + '\t' + one]), (entry(JSON, '[1]') + cut, [JSON + '\t' + one]),
            (entry(JSON, '[7]')[:-2] + entry(JSON, '[1]'), [JSON + '\t' + one])]
    return out


def pairs():
    """two seeds and whether they have one kappa. The identity is of a module's body: its name and its imports are
    no part of it."""
    head = '\\begin{lexlean}{%s}\n\\useglossary{lexlean.std.nat@1.2.0}\n%s\\title{Natural number addition}\n'
    body = '\\begin{semanticmodule}\n%s\\end{semanticmodule}\n\\end{lexlean}\n'
    one = head % ('One', '') + body % DOUBLE_NOTATION
    two = head % ('Two', '\\importmodule{LexLeanStd.Text}\n') + body % DOUBLE_NOTATION
    return [(one, two, True), (one, DOUBLE_NOTATION, True), (one, DOUBLE, True), (one, head % ('One', '') + body % TWICE_NOTATION, False)]


def judge(request):
    """the lineage's table: whether a kernel is admitted, from what the caller states of it. The verdict of the checks,
    whether the lineage reaches the genesis, and who verified are the caller's words, which the table does not check."""
    parts = request.split('\t')
    if len(parts) != 8 or parts[0] != 'admit':
        return ('refused: a request is admit, then a candidate, a parent, the current kernel, the lineage, a verifier, '
                'a signature and a verdict, each after a tab')
    _, candidate, parent, head, lineage, verifier, signature, verdict = parts
    if re.fullmatch(r'sha256:[0-9a-f]{64}', candidate) is None:
        return 'refused: ' + candidate + ' is no kappa, and a kernel is named by the kappa of its own record'
    if signature != 'none':
        return ('refused: kernel ' + candidate + ' carries a signature, but a kernel is keyless: only the verification of '
                'the current kernel admits one')
    if verdict != 'passed':
        return 'refused: the checks did not pass on kernel ' + candidate + ', so it is not admitted'
    if parent == 'none':
        if head != 'none':
            return 'refused: kernel ' + candidate + ' names no parent, but the genesis is already made and the current kernel is ' + head
        if verifier != candidate:
            return 'refused: the genesis kernel ' + candidate + ' was verified by ' + verifier + ', not by itself'
        return 'admitted: kernel ' + candidate + ' is the genesis, verified by itself with no key'
    if lineage != 'reaches':
        return 'refused: the lineage of kernel ' + candidate + ' does not reach the genesis'
    if parent != head:
        return 'refused: kernel ' + candidate + ' derives from ' + parent + ', not from the current kernel ' + head
    if verifier != head:
        return ('refused: kernel ' + candidate + ' was verified by ' + verifier + ', not by the current kernel ' + head
                + ', and no verifier outside the kernel admits a kernel')
    return 'admitted: kernel ' + candidate + ' follows ' + head + ', verified by ' + head + ' with no key'


def judged():
    """the requests to the lineage: the two admissions, each refusal Studio.Kernel of verdant-studio has but the one
    of a maintainer, and the requests that are no request."""
    k0, k1, k2, x9 = label('k0'), label('k1'), label('k2'), label('x9')
    ask = lambda *fields: '\t'.join(('admit',) + fields)
    return [ask(k1, 'none', 'none', 'genesis', k1, 'none', 'passed'),            # the genesis
            ask(k2, k1, k1, 'reaches', k1, 'none', 'passed'),                    # a successor its current kernel verified
            ask(k2, k1, k1, 'reaches', k1, 'key:alex', 'passed'),                # signed
            ask(k2, k1, k1, 'reaches', k1, 'none', 'failed'),                    # its checks failed
            ask(k2, k1, k1, 'broken', k1, 'none', 'passed'),                     # its lineage is broken
            ask(k2, k0, k1, 'reaches', k1, 'none', 'passed'),                    # it does not follow the current kernel
            ask(k2, k1, k1, 'reaches', x9, 'none', 'passed'),                    # verified outside the kernel
            ask(k2, 'none', k1, 'genesis', k2, 'none', 'passed'),                # a second genesis
            ask(k1, 'none', 'none', 'genesis', x9, 'none', 'passed'),            # a genesis another verified
            ask('kernel-two', k1, k1, 'reaches', k1, 'none', 'passed'),          # named by no kappa
            ask(k2, k1, k1, 'reaches', k1, 'none'),                              # a part short
            ask(k2, k1, k1, 'reaches', k1, 'none', 'passed', 'more'),            # a part over
            '\t'.join(('retire', k2, k1, k1, 'reaches', k1, 'none', 'passed')),  # another verb
            'admit', '']


def shown(text):
    return text.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', '\\t')


def documents_of(repo):
    """the committed modules of language 1.2 that state a semantic module in the notation."""
    out = []
    for pattern in PROJECTS:
        for project in sorted(glob.glob(os.path.join(repo, pattern))):
            toml = os.path.join(project, 'lexlean.toml')
            if not os.path.isfile(toml) or 'language = "1.2"' not in open(toml, encoding='utf-8').read():
                continue
            for path in sorted(glob.glob(os.path.join(project, 'src', '**', '*.lex.tex'), recursive=True)):
                kept = os.path.getsize(path) <= LARGEST or os.path.relpath(path, repo).replace(os.sep, '/') in ALWAYS
                if OPEN in source_of(path) and kept:
                    out.append(os.path.relpath(path, repo).replace(os.sep, '/'))
    return out


UNADDRESSED = ('refused: the seed is a semantic module, but its form holds a number that is no integer, '
               'a repeated member name, or a scalar outside ASCII and Latin-1, '
               'and the kappa of such a form is not defined (KA-03)')


def addressed(repo, path):
    """whether the module's form has a kappa: the canonical JSON of the kappa project refuses a scalar outside ASCII
    and Latin-1 (SPEC.md KA-03), and no module of the repository holds the other two things it refuses."""
    return all(ord(c) <= 0xff for c in source_of(os.path.join(repo, path)))


def small(repo, path):
    return len(source_of(os.path.join(repo, path)).encode()) <= SMALL


def source_of(path):
    return open(path, 'rb').read().replace(b'\r\n', b'\n').decode()


def lines(repo):
    # kappa-registry's label of the blob `hello world` (its conformance test `blob_kappa_is_sha256`)
    out = ['registry sha256:b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9']
    for r in requests():
        answer = generate(r)
        marks = ''.join('1' if conforms(m, answer) else '0' for m in (JSON, TEX, KAPPA, BUNDLE))
        out.append(shown(r) + ' => ' + marks + ' ' + shown(answer))
    # the canonical form is its own seed; two spellings of one seed have one kappa; and a form's bundle is a store
    # that answers the form for its kappa
    for s in SEEDS:
        form = canonical(s) if s else None
        if form is not None:
            held = generate(BUNDLE + '\t' + s)
            out.append('fixed ' + ''.join('1' if b else '0' for b in (
                generate(JSON + '\t' + form) == form, generate(KAPPA + '\t' + form) == generate(KAPPA + '\t' + s),
                generate_from(held, JSON + '\t' + label(form)) == form)))
    for store, asked in stores():
        out.append('store ' + ('1' if sound(store) else '0') + ('1' if coherent(store) else '0'))
        out += ['at ' + shown(r) + ' => ' + shown(generate_from(store, r)) for r in asked]
    out += ['pair ' + ('1' if alike else '0') for _, _, alike in pairs()]
    out += ['judge ' + shown(r) + ' => ' + shown(judge(r)) for r in judged()]
    # of a document: its notation conforms; the document and its notation have one kappa; its bundle conforms; and of
    # a small one, the form has that kappa, the form's notation is the document's, and the bundle, as a store, answers
    # the notation and the form for the kappa
    out += ['document %d %s %s' % (n, d, ('1111111' if small(repo, d) else '111') if addressed(repo, d) else 'unaddressed ' + UNADDRESSED)
            for n, d in enumerate(documents_of(repo))]
    return out


def reads(repo):
    out = [shown(r) for r in requests()] + ['seed ' + shown(s) for s in SEEDS if s and canonical(s) is not None]
    for store, asked in stores():
        out.append('store ' + shown(store))
        out += ['at ' + shown(r) for r in asked]
    for one, two, _ in pairs():
        out += ['first ' + shown(one), 'second ' + shown(two)]
    out += ['judge ' + shown(r) for r in judged()]
    return out + ['document %d %s %s' % (n, 'small' if small(repo, d) else 'large', d) for n, d in enumerate(documents_of(repo))]


def documents(repo, out):
    """what the driver wrote of each document, judged: `<n>.tex` is the document's body; `<n>.json` is canonical JSON
    of a semantic module of language 1.2; `<n>.kappa` is the label of `<n>.json`; and `<n>.bundle` is the entries of
    the form and of the notation."""
    bad = []
    for n, path in enumerate(documents_of(repo)):
        if not addressed(repo, path):
            continue
        source = source_of(os.path.join(repo, path))
        body = source[source.index(OPEN) + len(OPEN):source.index(CLOSE)]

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
        if read('kappa') != label(form):
            bad.append(path + ': the kappa is not the label of the form')
        if read('bundle') != entry(JSON, form) + entry(TEX, body):
            bad.append(path + ': the bundle is not the entries of the form and the notation')
    return bad


if __name__ == '__main__':
    repo = sys.argv[1]
    if sys.argv[2:] == ['requests']:
        sys.stdout.write('\n'.join(reads(repo)) + '\n')
    elif sys.argv[2:3] == ['documents']:
        found = documents(repo, sys.argv[3])
        sys.stdout.write(''.join(b + '\n' for b in found))
        sys.exit(1 if found else 0)
    else:
        sys.stdout.write('\n'.join(lines(repo)) + '\n')
