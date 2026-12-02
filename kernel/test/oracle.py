"""What the kernel must answer, written without the kernel.

    python3 oracle.py REPO                        prints every line the driver must print
    python3 oracle.py REPO requests               prints what the driver reads
    python3 oracle.py REPO documents OUT [LABELLER]   judges what the driver wrote of each document (see `documents`)

The kernel's subject is a semantic module of language 1.2, and its identity is the label of its code-module tree
(the mapping lexlean/ccmas/1 into uor-addr's code-module realization). The oracle has its own encoder and decoder of
that tree, Python's own JSON and SHA-256, and, where it is built, a program on the pinned uor-addr (LABELLER).

A seed is a JSON document or the notation of SPEC.md 17.21. The oracle cannot read the notation, so the notations it
answers for are those it knows by heart, with the module each states. Every other seed here is one the kernel refuses.

A store is entries, each a media type, a tab, the label of its content, a tab, the content's length in decimal, a line
feed, the content, and a line feed. A bundle is the entries of a module's tree and of the facets generated from it.

A document is a committed module of language 1.2 of the repository, which `lexlean fmt --check` holds canonical. Of
each the kernel must answer its body for `application/x-tex`, byte for byte: the oracle of the notation is the
committed source, which is what the compiler writes.
"""
import glob
import hashlib
import json
import os
import re
import subprocess
import sys

TREE, JSON, TEX, KAPPA, BUNDLE = 'application/x.lexlean.ccmas', 'application/json', 'application/x-tex', 'kappa', 'application/x.lexlean.bundle'
MANIFEST = 'application/x.lexlean.manifest'
FACETS = (TREE, JSON, TEX, MANIFEST, KAPPA, BUNDLE)
TYPES = [TREE, JSON, TEX, MANIFEST, KAPPA, BUNDLE, '', 'text/plain', 'application/jso']
MANIFEST_VERSION = 'lexlean/manifest/1'
SPEC = 'lexlean/semantic-module/3'
MAPPING = 'lexlean/ccmas/1'
OPEN, CLOSE = '\\begin{semanticmodule}\n', '\\end{semanticmodule}'
PROJECTS = ['bootstrap', 'kappa', 'kernel', 'std-models', 'std-reasoning', 'stdlib', 'examples/*']
# A document larger than LARGEST is left out, and one larger than SMALL is not asked back from its JSON: the standard
# library's `JsonRead` and the readers of the notation take time that grows faster than the text they read (README.md).
LARGEST = int(os.environ.get('KERNEL_LARGEST', '16384'))
SMALL = 8192
ALWAYS = ['bootstrap/src/RustPackage.lex.tex', 'examples/collections/src/Main.lex.tex']     # the two with a scalar outside Latin-1

# Two modules and the notation of each, as kernel/EXAMPLE.md records the kernel's answers.
DOUBLE = ('{"declarations":[{"body":{"kind":"add","left":{"kind":"var","name":"n"},"right":{"kind":"var","name":"n"}},'
          '"kind":"definition","name":"double","parameters":[{"name":"n","type":{"kind":"nat"}}],"result":{"kind":"nat"}}],'
          '"spec":"lexlean/semantic-module/3"}')
TWICE = DOUBLE.replace('"name":"double"', '"name":"twice"')
DOUBLE_NOTATION = 'definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}\n'
TWICE_NOTATION = 'definition{name: twice, parameters: [n : Nat], result: Nat, body: (n + n)}\n'
DOUBLE_SPREAD = 'definition{\n  name: double,\n  parameters: [n : Nat],\n  result: Nat,\n  body: (n + n)\n}\n'    # another spelling
STATES = {DOUBLE_NOTATION: DOUBLE, TWICE_NOTATION: TWICE, DOUBLE_SPREAD: DOUBLE}       # a notation, and the form it states
WRITTEN = {DOUBLE: DOUBLE_NOTATION, TWICE: TWICE_NOTATION}                             # a form, and its notation
SEEDS = [DOUBLE, json.dumps(json.loads(DOUBLE), indent=1), DOUBLE_NOTATION, DOUBLE_SPREAD, TWICE,
         '[3,1,2]', '[ 3, 1 ,2 ]', '{"b":1,"a":2}', '{ "a" : 1 }', '0', '"lexlean"', '[]', '{}', '{"spec":"' + SPEC + '"}',
         '{"declarations":[],"spec":7}', '[1', '{"a":}', ')(', '']
SHAPELESS = ['[1]', 'application/json', '']


def canonical(text):
    """the canonical JSON of uor-addr, for the documents here: integers, ASCII strings, arrays and objects."""
    try:
        return json.dumps(json.loads(text), sort_keys=True, separators=(',', ':'))
    except ValueError:
        return None


# ---- BLAKE3, written from its specification: Python's hashlib has none. `test.sh` holds it to `b3sum` where that is
# at hand, and uor-addr labels every tree and manifest with its own.
IV = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19]
PERMUTATION = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
CHUNK_START, CHUNK_END, PARENT, ROOT = 1, 2, 4, 8
M32 = 0xFFFFFFFF


def compress(chaining, words, counter, length, flags):
    """the sixteen words BLAKE3's compression leaves of a chaining value and a block."""
    v = chaining + IV[:4] + [counter & M32, counter >> 32, length, flags]
    m = list(words)

    def g(a, b, c, d, x, y):
        v[a] = (v[a] + v[b] + x) & M32
        v[d] = ((v[d] ^ v[a]) >> 16 | (v[d] ^ v[a]) << 16) & M32
        v[c] = (v[c] + v[d]) & M32
        v[b] = ((v[b] ^ v[c]) >> 12 | (v[b] ^ v[c]) << 20) & M32
        v[a] = (v[a] + v[b] + y) & M32
        v[d] = ((v[d] ^ v[a]) >> 8 | (v[d] ^ v[a]) << 24) & M32
        v[c] = (v[c] + v[d]) & M32
        v[b] = ((v[b] ^ v[c]) >> 7 | (v[b] ^ v[c]) << 25) & M32
    for turn in range(7):
        g(0, 4, 8, 12, m[0], m[1]); g(1, 5, 9, 13, m[2], m[3]); g(2, 6, 10, 14, m[4], m[5]); g(3, 7, 11, 15, m[6], m[7])
        g(0, 5, 10, 15, m[8], m[9]); g(1, 6, 11, 12, m[10], m[11]); g(2, 7, 8, 13, m[12], m[13]); g(3, 4, 9, 14, m[14], m[15])
        m = [m[i] for i in PERMUTATION]
    return [v[i] ^ v[i + 8] for i in range(8)] + [v[i + 8] ^ chaining[i] for i in range(8)]


def block_words(block):
    padded = block + b'\0' * (64 - len(block))
    return [int.from_bytes(padded[i:i + 4], 'little') for i in range(0, 64, 4)]


def chunk_value(chunk, counter, root):
    """a chunk's chaining value: its blocks of 64 bytes compressed in turn, the last one closing it."""
    blocks = [chunk[i:i + 64] for i in range(0, len(chunk), 64)] or [b'']
    value = IV
    for n, block in enumerate(blocks):
        flags = (CHUNK_START if n == 0 else 0) | (CHUNK_END if n == len(blocks) - 1 else 0)
        flags |= ROOT if root and n == len(blocks) - 1 else 0
        value = compress(value, block_words(block), counter, len(block), flags)[:8]
    return value


def subtree(data, counter, root):
    """the chaining value of the chunks of `data`: a chunk, or a parent of a left subtree that is a power of two of
    chunks and of what is left."""
    if len(data) <= 1024:
        return chunk_value(data, counter, root)
    left = 1024
    while left * 2 < len(data):
        left *= 2
    words = subtree(data[:left], counter, False) + subtree(data[left:], counter + left // 1024, False)
    return compress(IV, words, 0, 64, PARENT | (ROOT if root else 0))[:8]


def blake3(data):
    return b''.join(word.to_bytes(4, 'little') for word in subtree(data, 0, True)).hex()


def label(content):
    data = content.encode() if isinstance(content, str) else content
    return 'blake3:' + blake3(data)


def entry(media, content):
    return media + '\t' + label(content) + '\t' + str(len(content.encode())) + '\n' + content + '\n'


# ---- the code-module tree: canonical S-expressions as uor-addr writes them. An atom is its length in bytes, a colon
# and its bytes; a list is its parts between parentheses, one space apart.

def atom(content):
    data = content.encode() if isinstance(content, str) else content
    return str(len(data)).encode() + b':' + data


def listed(parts):
    return b'(' + b' '.join(parts) + b')'


def encode(value):
    if isinstance(value, bool):
        return listed([atom('bool'), atom('true' if value else 'false')])
    if isinstance(value, int):
        return listed([atom('int'), atom(str(value))])
    if isinstance(value, str):
        return listed([atom('str'), atom(value)])
    if isinstance(value, list):
        return listed([atom('list')] + [encode(v) for v in value])
    keys = sorted(value, key=lambda k: k.encode())
    if isinstance(value.get('kind'), str):
        return listed([atom('call'), atom(value['kind'])] + [listed([atom(k), encode(value[k])]) for k in keys if k != 'kind'])
    return listed([atom('obj')] + [listed([atom(k), encode(value[k])]) for k in keys])


def tree_of(value):
    """the tree of a parsed semantic module, or None when the value is no module."""
    if not (isinstance(value, dict) and sorted(value) == ['declarations', 'spec']
            and isinstance(value['spec'], str) and isinstance(value['declarations'], list)):
        return None
    return listed([atom('mod'), atom(MAPPING), encode(value['spec'])] + [encode(d) for d in value['declarations']])


def parse(data, at=0):
    """one S-expression of canonical bytes from `at`: a nested list of atoms' bytes, and where it ends."""
    if data[at:at + 1] == b'(':
        at += 1
        parts = []
        while data[at:at + 1] != b')':
            if parts:
                assert data[at:at + 1] == b' ', 'a list\'s parts are one space apart'
                at += 1
            part, at = parse(data, at)
            parts.append(part)
        return parts, at + 1
    colon = data.index(b':', at)
    count = int(data[at:colon])
    assert str(count).encode() == data[at:colon], 'an atom\'s length is canonical decimal'
    return data[colon + 1:colon + 1 + count], colon + 1 + count


def decode(node):
    """the value a tree's node states: the inverse of `encode`."""
    tag = node[0].decode()
    if tag == 'bool':
        return node[1] == b'true'
    if tag == 'int':
        return int(node[1])
    if tag == 'str':
        return node[1].decode()
    if tag == 'list':
        return [decode(n) for n in node[1:]]
    if tag == 'obj':
        return {k.decode(): decode(v) for k, v in node[1:]}
    assert tag == 'call', tag
    return dict([('kind', node[1].decode())] + [(k.decode(), decode(v)) for k, v in node[2:]])


def module_of(written):
    """the semantic module a tree states: the inverse of `tree_of`."""
    node, end = parse(written)
    assert end == len(written) and node[0] == b'mod' and node[1] == MAPPING.encode()
    return {'spec': decode(node[2]), 'declarations': [decode(n) for n in node[3:]]}


def valid(written):
    """whether bytes are a tree of the mapping: they read as a module, and that module's tree is those bytes."""
    try:
        return tree_of(module_of(written)) == written
    except (AssertionError, ValueError, IndexError, KeyError, TypeError, AttributeError, RecursionError):
        return False


# ---- the manifest of a module's bundle: its source and its facets, each by its role, its media type and the label
# of its content, in canonical S-expressions

def manifest_of(written, form, notation):
    """the manifest of a module: its tree, then its canonical JSON where it has one, then its notation."""
    groups = [[b'source', label(written).encode(), TREE.encode(), MAPPING.encode()]]
    if form is not None:
        groups.append([b'facet', b'json', JSON.encode(), label(form).encode()])
    if notation is not None:
        groups.append([b'facet', b'notation', TEX.encode(), label(notation).encode()])
    return manifest_text(groups).decode()


def manifest_text(groups):
    return listed([atom('manifest'), atom(MANIFEST_VERSION)] + [listed([atom(a) for a in g]) for g in groups])


def valid_manifest(written):
    """whether bytes are a manifest: they read as groups of atoms that write back to those bytes; the first is the
    source, a label, the tree's media type and the mapping's version; the rest are facets, each of a known role with
    its own media type and a label, the roles in their order and none twice."""
    is_label = lambda b: re.fullmatch(rb'blake3:[0-9a-f]{64}', b) is not None
    try:
        node, end = parse(written)
        if end != len(written) or node[:2] != [b'manifest', MANIFEST_VERSION.encode()] or len(node) < 3:
            return False
        groups = node[2:]
        if not all(isinstance(g, list) and g and all(isinstance(a, bytes) for a in g) for g in groups):
            return False
        if manifest_text(groups) != written:
            return False
        source = groups[0]
        if len(source) != 4 or source[0] != b'source' or not is_label(source[1]) or source[2:] != [TREE.encode(), MAPPING.encode()]:
            return False
        rank = {(b'json', JSON.encode()): 1, (b'notation', TEX.encode()): 2}
        above = 0
        for g in groups[1:]:
            stated = rank.get((g[1], g[2]), 0) if len(g) == 4 and g[0] == b'facet' else 0
            if stated <= above or not is_label(g[3]):
                return False
            above = stated
        return True
    except (AssertionError, ValueError, IndexError, TypeError):
        return False


def manifests():
    """bytes that are a manifest, and bytes that are none."""
    mine = facets(DOUBLE)
    whole = mine[MANIFEST]
    k, j, x = mine[KAPPA], label(DOUBLE), label(DOUBLE_NOTATION)
    head = '(8:manifest 18:lexlean/manifest/1 '
    source = '(6:source 71:%s 27:application/x.lexlean.ccmas 15:lexlean/ccmas/1)' % k
    fj = '(5:facet 4:json 16:application/json 71:%s)' % j
    fx = '(5:facet 8:notation 17:application/x-tex 71:%s)' % x
    return [whole,                                                  # a module's manifest
            head + source + ' ' + fx + ')',                         # a module with no canonical JSON
            head + source + ')',                                    # a source with no facet
            head + source + ' ' + fx + ' ' + fj + ')',              # the facets out of their order
            head + source + ' ' + fj + ' ' + fj + ')',              # a facet stated twice
            head + source + ' (5:facet 4:json 17:application/x-tex 71:%s) ' % j + fx + ')',     # a role under another's media type
            head + source + ' (5:facet 8:notation 16:application/json 71:%s))' % j,             # the roles swapped
            head + source + ' (5:facet 4:lean 11:text/x-lean 71:%s))' % j,                      # a role the manifest has not
            head + source + ' (5:facet 4:json 16:application/json 71:%s))' % j.replace('blake3:', 'sha256:'),   # another axis
            head + source.replace('blake3:', 'sha256:') + ' ' + fj + ')',
            head + source + ' (5:facet 4:json 16:application/json 6:blake3))',                  # a label cut short
            head + fj + ' ' + fx + ')',                             # no source
            head + source + ' ' + source + ')',                     # two sources
            head + source.replace('15:lexlean/ccmas/1', '15:lexlean/ccmas/2') + ' ' + fj + ')',     # another version of the mapping
            head + source.replace('27:application/x.lexlean.ccmas', '16:application/json') + ')',  # a source that is no tree
            whole.replace('lexlean/manifest/1', 'lexlean/manifest/2'),                          # another version of the manifest
            head + source + ' ' + fj[:-1] + ' 5:extra))',           # a part over
            head + source + '  ' + fj + ')',                        # two spaces
            whole + '\n',                                           # a byte after the manifest
            head + source,                                          # cut short
            '(manifest lexlean/manifest/1)',                        # the token form
            '']


# ---- a seed, and the facets of the module it states

def form_of(seed):
    """the canonical JSON of the module a seed states, or None when the kernel refuses the seed."""
    if seed in STATES:
        return STATES[seed]
    form = canonical(seed)
    return form if form is not None and tree_of(json.loads(form)) is not None else None


def facets(form):
    """the facets of a module, by media type; the oracle knows the notation of two modules only."""
    written = tree_of(json.loads(form)).decode()
    out = {TREE: written, KAPPA: label(written), JSON: form, TEX: WRITTEN[form]}
    out[MANIFEST] = manifest_of(written, form, WRITTEN[form])
    out[BUNDLE] = entry(MANIFEST, out[MANIFEST]) + entry(TREE, written) + entry(JSON, form) + entry(TEX, WRITTEN[form])
    return out


def route(media, form):
    if media in FACETS:
        return facets(form)[media]
    if media == '':
        return TREE + '\n' + JSON + '\n' + TEX + '\n' + MANIFEST + '\n' + BUNDLE + '\n'
    return ('refused: the kernel has no facet of media type ' + media + ', and its facets are application/x.lexlean.ccmas, '
            'application/json, application/x-tex, application/x.lexlean.manifest and application/x.lexlean.bundle')


def generate(request):
    if '\t' not in request:
        return 'refused: a request is a media type, a tab, then the seed, and an empty media type asks for the kernel\'s facets'
    media, seed = request.split('\t', 1)
    if seed == '':
        return 'refused: the seed is empty, so there is nothing to generate from'
    form = form_of(seed)
    if form is None:
        return 'refused: the seed is no semantic module of language 1.2, so it has no code-module tree and no kappa'
    return route(media, form)


# ---- a document's linked kappa: the kappa of its body, its glossaries, and each import with the kappa the
# environment states for it

LINKED, LINKED_VERSION = 'application/x.lexlean.linked', 'lexlean/linked/1'


def stated_in(header, control):
    """the names a header states with a control, as `\\importmodule{Name}` on a line of its own."""
    out = []
    for line in header.split('\n'):
        line = line[:-1] if line.endswith('\r') else line
        if line.startswith(control) and line.endswith('}'):
            out.append(line[len(control):-1])
    return sorted(set(out), key=lambda n: n.encode())


def generate_linked(environment, request):
    if '\t' not in request:
        return 'refused: a request is a media type, a tab, then the seed, and an empty media type asks for the kernel\'s facets'
    media, seed = request.split('\t', 1)
    opening = '\\begin{semanticmodule}'
    if opening not in seed or CLOSE not in seed:
        return ('refused: a linked kappa is of a document, whose glossaries and imports stand before its semantic module, '
                'and the seed is none')
    body = seed[seed.index(opening) + len(opening):seed.index(CLOSE)].lstrip('\n') if False else seed[seed.index(OPEN) + len(OPEN):seed.index(CLOSE)]
    form = form_of(body)
    if form is None:
        return 'refused: the seed is no semantic module of language 1.2, so it has no code-module tree and no kappa'
    known = {}
    for line in environment.split('\n'):
        name, tab, given = line.partition('\t')
        if tab and name not in known and re.fullmatch(r'blake3:[0-9a-f]{64}', given):
            known[name] = given
    header = seed[:seed.index(opening) + len(opening)]
    imports = stated_in(header, '\\importmodule{')
    for name in imports:
        if name not in known:
            return 'refused: the document imports ' + name + ', and the environment states no kappa for it'
    record = linked_text([[b'body', facets(form)[KAPPA].encode()],
                          [b'glossary'] + [g.encode() for g in stated_in(header, '\\useglossary{')]]
                         + [[b'import', n.encode(), known[n].encode()] for n in imports]).decode()
    if media == LINKED:
        return record
    if media == KAPPA:
        return label(record)
    return route(media, form) if media not in FACETS and media != '' else route('text/none', form).replace('text/none', media)


def linked_text(groups):
    return listed([atom('linked'), atom(LINKED_VERSION)] + [listed([atom(a) for a in g]) for g in groups])


def valid_linked(written):
    """whether bytes are a linked record: groups of atoms that write back to those bytes; a body with a label; the
    glossaries, in their order and none twice; then the imports, each a name and a label, in the order of their names
    and none twice."""
    is_label = lambda b: re.fullmatch(rb'blake3:[0-9a-f]{64}', b) is not None
    try:
        node, end = parse(written)
        if end != len(written) or node[:2] != [b'linked', LINKED_VERSION.encode()] or len(node) < 4:
            return False
        groups = node[2:]
        if not all(isinstance(g, list) and g and all(isinstance(a, bytes) for a in g) for g in groups):
            return False
        if linked_text(groups) != written:
            return False
        body, glossary, imports = groups[0], groups[1], groups[2:]
        if len(body) != 2 or body[0] != b'body' or not is_label(body[1]):
            return False
        if glossary[0] != b'glossary' or any(a >= b for a, b in zip(glossary[1:], glossary[2:])):
            return False
        above = b''
        for g in imports:
            if len(g) != 3 or g[0] != b'import' or not above < g[1] or not is_label(g[2]):
                return False
            above = g[1]
        return True
    except (AssertionError, ValueError, IndexError, TypeError):
        return False


def linkeds():
    """bytes that are a linked record, and bytes that are none."""
    k, a, b = facets(DOUBLE)[KAPPA], label('text one'), label('order one')
    head = '(6:linked 16:lexlean/linked/1 '
    body = '(4:body 71:%s)' % k
    nat, boo = '21:lexlean.std.nat@1.2.0', '22:lexlean.std.bool@1.2.0'
    order = '(6:import 16:LexLeanStd.Order 71:%s)' % b
    text = '(6:import 15:LexLeanStd.Text 71:%s)' % a
    return [head + body + ' (8:glossary ' + nat + '))',                          # no import
            head + body + ' (8:glossary ' + boo + ' ' + nat + ') ' + order + ' ' + text + ')',
            head + body + ' (8:glossary))',                                      # no glossary
            head + body + ' (8:glossary ' + nat + ') ' + text + ' ' + order + ')',     # the imports out of their order
            head + body + ' (8:glossary ' + nat + ') ' + text + ' ' + text + ')',      # an import twice
            head + body + ' (8:glossary ' + nat + ' ' + boo + '))',              # the glossaries out of their order
            head + body + ' (8:glossary ' + nat + ' ' + nat + '))',              # a glossary twice
            head + body + ')',                                                   # no glossaries stated
            head + '(8:glossary ' + nat + ') ' + text + ')',                     # no body
            head + body.replace('blake3:', 'sha256:') + ' (8:glossary))',        # a body of another axis
            head + body + ' (8:glossary) ' + text.replace('blake3:', 'sha256:') + ')',
            head + body + ' (8:glossary) (6:import 15:LexLeanStd.Text))',        # an import with no kappa
            head + body + ' (8:glossary) (6:import (15:LexLeanStd.Text 71:%s)))' % a,   # an import nested
            head + body + ' (8:glossary) (7:exports 1:x 71:%s))' % a,            # a group the record has not
            head.replace('linked/1', 'linked/2') + body + ' (8:glossary))',      # another version
            head + body + '  (8:glossary))',                                     # two spaces
            head + body + ' (8:glossary))\n',                                    # a byte after the record
            head + body,                                                         # cut short
            '(linked lexlean/linked/1)',                                         # the token form
            '']


def linkings():
    """each environment with the requests made in it."""
    head = '\\begin{lexlean}{%s}\n%s\\title{Natural number addition}\n'
    body = '\\begin{semanticmodule}\n%s\\end{semanticmodule}\n\\end{lexlean}\n'
    nat, boolean = '\\useglossary{lexlean.std.nat@1.2.0}\n', '\\useglossary{lexlean.std.bool@1.2.0}\n'
    text, order = '\\importmodule{LexLeanStd.Text}\n', '\\importmodule{LexLeanStd.Order}\n'
    alone = head % ('One', nat) + body % DOUBLE_NOTATION                     # no import
    one = head % ('Two', nat + text) + body % DOUBLE_NOTATION                # one import
    two = head % ('Two', nat + boolean + text + order) + body % DOUBLE_NOTATION
    other = head % ('Three', boolean + nat + order + text + text) + body % DOUBLE_NOTATION   # the same, in another order, one twice
    renamed = head % ('Four', nat + text) + body % DOUBLE_NOTATION           # another name, the same header and body
    twice = head % ('Two', nat + text) + body % TWICE_NOTATION               # another body
    absent = head % ('Five', nat + '\\importmodule{Absent}\n') + body % DOUBLE_NOTATION
    empty = head % ('Six', nat) + body % ')('                                # no module
    docs = [alone, one, two, other, renamed, twice, absent, empty, DOUBLE_NOTATION, DOUBLE]
    a, b, c = label('text one'), label('order one'), label('text two')
    first = 'LexLeanStd.Text\t%s\nLexLeanStd.Order\t%s\n' % (a, b)
    second = 'LexLeanStd.Text\t%s\nLexLeanStd.Order\t%s\n' % (c, b)       # an import changed
    third = 'LexLeanStd.Text\tsha256:%s\nLexLeanStd.Order\t%s\n' % ('0' * 64, b)   # a label of another axis
    asked = [m + '\t' + d for d in docs for m in (LINKED, KAPPA)] + ['text/plain\t' + one, 'nothing']
    return [(first, asked), (second, [KAPPA + '\t' + alone, KAPPA + '\t' + one, KAPPA + '\t' + two]), (third, [KAPPA + '\t' + one]),
            ('', [KAPPA + '\t' + alone, KAPPA + '\t' + one])]


# ---- a store, and a request to it by kappa alone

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
    if re.fullmatch(r'blake3:[0-9a-f]{64}', name) is None:
        return 'refused: ' + name + ' is no kappa, which is blake3: and 64 lowercase hexadecimal digits'
    for kind, named, content in entries(store)[0]:
        if named == name and kind == TREE:
            if label(content) == name and valid(content.encode()):
                return route(media, canonical(json.dumps(module_of(content.encode()))))
            return 'refused: the store\'s entry of ' + name + ' is not a code-module tree of that kappa, so nothing is generated from it'
    return 'refused: the store holds no code-module tree of ' + name


def entry_conforms(kind, content):
    if kind == TREE:
        return valid(content.encode())
    if kind == MANIFEST:
        return valid_manifest(content.encode())
    if kind == JSON:
        return canonical(content) == content
    return kind == TEX and content in WRITTEN.values()          # the notations the oracle knows by heart


def sound(store):
    """a store's integrity: it is entries to its last byte, each content under its own label and of its media type."""
    found, whole = entries(store)
    return bool(store) and whole and all(label(c) == n and entry_conforms(k, c) for k, n, c in found)


def coherent(store):
    """a bundle: a manifest, then a tree, and the whole exactly what the kernel writes of the module the tree states."""
    found, _ = entries(store)
    if len(found) < 2 or found[0][0] != MANIFEST or label(found[0][2]) != found[0][1]:
        return False
    if found[1][0] != TREE or label(found[1][2]) != found[1][1] or not valid(found[1][2].encode()):
        return False
    form = canonical(json.dumps(module_of(found[1][2].encode())))
    return form in WRITTEN and facets(form)[BUNDLE] == store


def conforms(media, artifact):
    if media == TREE:
        return valid(artifact.encode())
    if media == MANIFEST:
        return valid_manifest(artifact.encode())
    if media == JSON:
        return canonical(artifact) == artifact
    if media == TEX:
        return artifact in WRITTEN.values()
    if media == KAPPA:
        return re.fullmatch(r'blake3:[0-9a-f]{64}', artifact) is not None
    return media == BUNDLE and coherent(artifact)


def stores():
    """each store with the requests made to it."""
    double, twice = facets(DOUBLE), facets(TWICE)
    k, k2 = double[KAPPA], twice[KAPPA]
    held = entry(TREE, double[TREE]) + entry(TREE, twice[TREE])
    asked = [m + '\t' + n for n in (k, k2) for m in TYPES]
    asked += [TEX + '\t' + label('[4]'), TEX + '\tblake3:XYZ', TEX + '\t', 'nokappa', KAPPA + '\t' + k.upper()]
    other = '(3:mod 5:empty)'                                          # a well-formed S-expression that is no tree
    forged = TREE + '\t' + k + '\t' + str(len(twice[TREE])) + '\n' + twice[TREE] + '\n'      # another tree under a module's label
    loose = entry(TREE, other)                                         # bytes that are no tree, under their own true label
    cut = entry(TREE, double[TREE])[:-2]                               # an entry shorter than it says
    out = [(held, asked), (forged, [TEX + '\t' + k]), (loose, [TEX + '\t' + label(other)]), (cut, [TEX + '\t' + k]), ('', [TEX + '\t' + k])]
    # a bundle is what the kernel writes of one module: the bundle; the tree alone; the tree of one module with the
    # facets of another, each under its own true label; the facets in another order; a facet alone; and a bundle with
    # an entry after it
    whole = double[BUNDLE]
    parts = entry(TREE, double[TREE]) + entry(JSON, DOUBLE) + entry(TEX, DOUBLE_NOTATION)
    swapped = double[MANIFEST].replace('4:json 16:application/json', '8:notation 17:application/x-tex', 1)
    out += [(parts, [TEX + '\t' + k]),                                        # the facets with no manifest
            (entry(MANIFEST, twice[MANIFEST]) + parts, [TEX + '\t' + k]),     # the manifest of another module
            (entry(MANIFEST, swapped) + parts, [TEX + '\t' + k]),             # a manifest that states a role twice
            (entry(MANIFEST, double[MANIFEST]) + entry(TREE, double[TREE]) + entry(JSON, TWICE) + entry(TEX, DOUBLE_NOTATION),
             [TEX + '\t' + k, JSON + '\t' + k])]                              # a facet the manifest does not name
    out += [(whole, [TEX + '\t' + k, JSON + '\t' + k, MANIFEST + '\t' + k]), (entry(TREE, double[TREE]), [TEX + '\t' + k]),
            (entry(TREE, double[TREE]) + entry(JSON, TWICE) + entry(TEX, TWICE_NOTATION), [TEX + '\t' + k]),
            (entry(TREE, double[TREE]) + entry(TEX, DOUBLE_NOTATION) + entry(JSON, DOUBLE), [TEX + '\t' + k]),
            (entry(TEX, DOUBLE_NOTATION), [TEX + '\t' + k]), (whole + entry(TREE, twice[TREE]), [TEX + '\t' + k])]
    # resolution is of one entry: the tree's entry answers though a later entry is forged or cut short, and it does not
    # answer when an entry before it is cut short, which is where the reading of a store stops
    out += [(entry(TREE, double[TREE]) + forged.replace(k, label('another')), [TEX + '\t' + k]), (entry(TREE, double[TREE]) + cut, [TEX + '\t' + k]),
            (entry(TREE, twice[TREE])[:-2] + entry(TREE, double[TREE]), [TEX + '\t' + k])]
    return out


def pairs():
    """two seeds and whether they have one kappa. The identity is of a module's body: its name and its imports are
    no part of it."""
    head = '\\begin{lexlean}{%s}\n\\useglossary{lexlean.std.nat@1.2.0}\n%s\\title{Natural number addition}\n'
    body = '\\begin{semanticmodule}\n%s\\end{semanticmodule}\n\\end{lexlean}\n'
    one = head % ('One', '') + body % DOUBLE_NOTATION
    two = head % ('Two', '\\importmodule{LexLeanStd.Text}\n') + body % DOUBLE_NOTATION
    return [(one, two, True), (one, DOUBLE_NOTATION, True), (one, DOUBLE_SPREAD, True), (one, DOUBLE, True),
            (one, head % ('One', '') + body % TWICE_NOTATION, False)]


def controls():
    """bytes that are a tree, and bytes that are none though uor-addr labels most of them: its code-module
    realization accepts any well-formed S-expression."""
    spec = '(3:str 25:lexlean/semantic-module/3)'
    head = '(3:mod 15:lexlean/ccmas/1 ' + spec
    whole = facets(DOUBLE)[TREE]
    return [whole,                                              # the tree of a module
            head + ')',                                         # a module of no declaration
            head + ' (3:str 2:\u03ba))',                         # a scalar outside Latin-1
            head + ' (3:int 2:-7) (4:bool 4:true) (4:list) (3:obj))',
            head + ' (3:obj (1:a (3:int 1:1)) (1:b (3:int 1:2))))',
            head + ' (4:call 3:add (4:left (3:int 1:1))))',
            '(3:mod 5:empty)',                                  # a well-formed S-expression of another shape
            '(3:mod 15:lexlean/ccmas/2 ' + spec + ')',          # another version of the mapping
            '(3:mod 15:lexlean/ccmas/1 (3:int 1:3))',           # a spec that is no string
            head + ' (3:obj (1:b (3:int 1:2)) (1:a (3:int 1:1))))',     # members out of order
            head + ' (3:obj (1:a (3:int 1:1)) (1:a (3:int 1:2))))',     # a member stated twice
            head + ' (4:call 3:add (4:kind (3:str 3:sub))))',   # a call that states its kind again
            head + ' (3:int 2:05))', head + ' (3:int 2:-0))', head + ' (3:int 2:+5))', head + ' (3:int 0:))',
            head + ' (4:bool 5:maybe))',
            head + ' (4:what 1:x))',                            # a tag the mapping has not
            head + '  (4:list))',                               # two spaces
            head + ' (4:list ))',                               # a space before the close
            head + ')\n',                                       # a byte after the tree
            head,                                               # cut short
            head + ' (3:str 9:short))',                         # an atom longer than what is there
            head + ' (3:str 02:ab))',                           # a length that is not canonical
            '(mod lexlean/ccmas/1 (str lexlean/semantic-module/3))',     # the token form uor-addr also reads
            whole.replace('6:double', '6:tripled'),             # a length that lies about its atom
            '']


# ---- a kernel's lineage

def judge(request):
    """the lineage's table: whether a kernel is admitted, from what the caller states of it. The verdict of the checks,
    whether the lineage reaches the genesis, and who verified are the caller's words, which the table does not check."""
    parts = request.split('\t')
    if len(parts) != 8 or parts[0] != 'admit':
        return ('refused: a request is admit, then a candidate, a parent, the current kernel, the lineage, a verifier, '
                'a signature and a verdict, each after a tab')
    _, candidate, parent, head, lineage, verifier, signature, verdict = parts
    if re.fullmatch(r'blake3:[0-9a-f]{64}', candidate) is None:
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


# ---- what the driver reads and what it must print

def requests():
    return [m + '\t' + s for s in SEEDS for m in TYPES] + SHAPELESS


def shown(text):
    return text.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', '\\t')


def source_of(path):
    return open(path, 'rb').read().replace(b'\r\n', b'\n').decode()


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


JSON_REFUSAL = ('refused: the module holds a number that is no integer, a repeated member name, or a scalar outside ASCII and '
                'Latin-1, so it has no canonical JSON (KA-03); its tree and its kappa do not depend on that')


def in_latin(repo, path):
    """whether the module has a canonical JSON: the canonical JSON of the kappa project refuses a scalar outside ASCII
    and Latin-1 (SPEC.md KA-03), and no module of the repository holds the other two things it refuses."""
    return all(ord(c) <= 0xff for c in source_of(os.path.join(repo, path)))


def small(repo, path):
    return len(source_of(os.path.join(repo, path)).encode()) <= SMALL


def lines(repo):
    # the label of no bytes, which is the first test vector of the BLAKE3 specification
    out = ['vector blake3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262']
    for r in requests():
        answer = generate(r)
        marks = ''.join('1' if conforms(m, answer) else '0' for m in FACETS)
        out.append(shown(r) + ' => ' + marks + ' ' + shown(answer))
    # of a seed that states a module: its form is a seed of the same kappa, and its bundle is a store that answers
    # the tree and the notation for the kappa
    for s in SEEDS:
        form = form_of(s) if s else None
        if form is not None:
            mine = facets(form)
            out.append('fixed ' + ''.join('1' if b else '0' for b in (
                generate(KAPPA + '\t' + form) == mine[KAPPA], generate_from(mine[BUNDLE], TREE + '\t' + mine[KAPPA]) == mine[TREE],
                generate_from(mine[BUNDLE], TEX + '\t' + mine[KAPPA]) == mine[TEX])))
    for store, asked in stores():
        out.append('store ' + ('1' if sound(store) else '0') + ('1' if coherent(store) else '0'))
        out += ['at ' + shown(r) + ' => ' + shown(generate_from(store, r)) for r in asked]
    for environment, asked in linkings():
        for r in asked:
            answer = generate_linked(environment, r)
            out.append('linked ' + shown(r) + ' => ' + ('1' if valid_linked(answer.encode()) else '0') + ' ' + shown(answer))
    out += ['pair ' + ('1' if alike else '0') for _, _, alike in pairs()]
    out += ['judge ' + shown(r) + ' => ' + shown(judge(r)) for r in judged()]
    out += ['tree ' + shown(c) + ' => ' + ('1' if valid(c.encode()) else '0') for c in controls()]
    out += ['manifest ' + shown(c) + ' => ' + ('1' if valid_manifest(c.encode()) else '0') for c in manifests()]
    out += ['record ' + shown(c) + ' => ' + ('1' if valid_linked(c.encode()) else '0') for c in linkeds()]
    # of a document: its notation conforms; the notation alone is a seed of the same kappa; its tree is valid; its
    # bundle conforms; the bundle, as a store, answers the notation and the tree for the kappa; and of a small one
    # that has a canonical JSON, that JSON is a seed of the same kappa
    out += ['document %d %s %s' % (n, d, '111111' + ('1' if small(repo, d) and in_latin(repo, d) else ''))
            for n, d in enumerate(documents_of(repo))]
    return out


def reads(repo):
    out = [shown(r) for r in requests()] + ['seed ' + shown(s) for s in SEEDS if s and form_of(s) is not None]
    for store, asked in stores():
        out.append('store ' + shown(store))
        out += ['at ' + shown(r) for r in asked]
    for environment, asked in linkings():
        out.append('environment ' + shown(environment))
        out += ['linked ' + shown(r) for r in asked]
    for one, two, _ in pairs():
        out += ['first ' + shown(one), 'second ' + shown(two)]
    out += ['judge ' + shown(r) for r in judged()]
    out += ['tree ' + shown(c) for c in controls()]
    out += ['manifest ' + shown(c) for c in manifests()]
    out += ['record ' + shown(c) for c in linkeds()]
    return out + ['document %d %s %s' % (n, 'small' if small(repo, d) and in_latin(repo, d) else 'large', d)
                  for n, d in enumerate(documents_of(repo))]


def documents(repo, out, labeller=None):
    """what the driver wrote of each document, judged. `<n>.ccmas` is a tree of the mapping that states a module of the
    spec of language 1.2, and it is the tree of the module it states, so nothing is lost and nothing is added.
    `<n>.kappa` is the label of the tree, and uor-addr gives the tree that label. `<n>.tex` is the document's body.
    `<n>.json` is the canonical JSON of the module the tree states, or the refusal of KA-03 where the module holds a
    scalar outside Latin-1. `<n>.bundle` is the entries of the tree, of that JSON where there is one, and of the body."""
    bad, files, listing = [], [], documents_of(repo)
    for n, path in enumerate(listing):
        source = source_of(os.path.join(repo, path))
        body = source[source.index(OPEN) + len(OPEN):source.index(CLOSE)]      # after the opening's line

        def read(kind):
            return open(os.path.join(out, '%d.%s' % (n, kind)), 'rb').read()
        written = read('ccmas')
        files.append(os.path.join(out, '%d.ccmas' % n))
        try:
            module = module_of(written)
        except (AssertionError, ValueError, IndexError):
            bad.append(path + ': the tree is no tree of the mapping')
            continue
        if module['spec'] != SPEC:
            bad.append(path + ': the tree names another spec')
        if tree_of(module) != written:
            bad.append(path + ': the tree is not the tree of the module it states')
        if read('kappa').decode() != label(written):
            bad.append(path + ': the kappa is not the label of the tree')
        if read('tex').decode() != body:
            bad.append(path + ': the notation is not the committed body')
        form = read('json').decode()
        if in_latin(repo, path):
            if json.dumps(module, sort_keys=True, separators=(',', ':'), ensure_ascii=False) != form:
                bad.append(path + ': the JSON is not the canonical JSON of the module the tree states')
            stated = manifest_of(written.decode(), form, body)
            held = entry(MANIFEST, stated) + entry(TREE, written.decode()) + entry(JSON, form) + entry(TEX, body)
        else:
            if form != JSON_REFUSAL:
                bad.append(path + ': a module with a scalar outside Latin-1 has a canonical JSON')
            stated = manifest_of(written.decode(), None, body)
            held = entry(MANIFEST, stated) + entry(TREE, written.decode()) + entry(TEX, body)
        if read('manifest').decode() != stated:
            bad.append(path + ': the manifest is not the manifest of the tree and its facets')
        if read('bundle').decode() != held:
            bad.append(path + ': the bundle is not the entries of the tree and its facets')
    if labeller:
        # the tree, and the manifest, which is canonical S-expressions too
        for kind in ('ccmas', 'manifest'):
            named = [f[:-len('ccmas')] + kind for f in files]
            given = subprocess.run([labeller] + named, capture_output=True, text=True).stdout.split()
            for path, file, stated in zip(listing, named, given + ['missing'] * len(named)):
                if stated != label(open(file, 'rb').read()):
                    bad.append(path + ': uor-addr gives the ' + kind + ' ' + stated)
    else:
        sys.stderr.write('kernel: no uor-addr labeller was built, so the labels of the trees are Python\'s alone\n')
    return bad


if __name__ == '__main__':
    repo = sys.argv[1]
    if sys.argv[2:] == ['requests']:
        sys.stdout.write('\n'.join(reads(repo)) + '\n')
    elif sys.argv[2:3] == ['documents']:
        found = documents(repo, sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
        sys.stdout.write(''.join(b + '\n' for b in found))
        sys.exit(1 if found else 0)
    else:
        sys.stdout.write('\n'.join(lines(repo)) + '\n')
