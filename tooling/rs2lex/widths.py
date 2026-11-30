"""The width of an unsigned integer, read from the source, for the operations whose result depends on it.

The translation has `u8` to `u64` and `usize` as one type, `Nat`. Most arithmetic does not need more: where a result
leaves its type Rust panics, and the translation keeps no panic. Four operations give a value there instead:

    a.saturating_add(b)   a.saturating_mul(b)        the type's greatest value
    a.checked_add(b)      a.checked_mul(b)           None
    a.wrapping_add(b)     a.wrapping_mul(b)          the result modulo two to the width

so their translation has to know the width. This pass reads it where the source writes it: a parameter's type, a
field's, a `let`'s annotation or what its value is, a cast, a function's result, an element of what is iterated. A call
whose receiver or argument has a width so read is renamed `<method>__w<bits>`, and the translator's rule is exact for
it. One whose width cannot be read keeps its name, and the translator refuses it: it does not guess 64.

Run after `unshadow`: every name is one binding, so a name has one type in a function.
"""
from unshadow import _walk

WIDTH = {'u8': 8, 'u16': 16, 'u32': 32, 'u64': 64, 'usize': 64}
SIZED = {'saturating_add', 'saturating_mul', 'checked_add', 'checked_mul', 'wrapping_add', 'wrapping_mul', 'wrapping_sub'}
USIZE = ('path', 'usize', [])
SAME = {'clone', 'cloned', 'copied', 'to_owned', 'iter', 'into_iter', 'iter_mut', 'rev', 'skip', 'take', 'peekable', 'as_slice',
        'to_vec', 'as_ref', 'as_mut', 'borrow', 'borrow_mut', 'min', 'max', 'saturating_add', 'saturating_sub', 'saturating_mul',
        'wrapping_add', 'wrapping_mul', 'wrapping_sub', 'abs_diff', 'pow', 'div_ceil', 'next_power_of_two', 'step_by'}
ELEMENT = {'Vec', 'VecDeque', 'BTreeSet', 'HashSet', 'Option', 'Box'}
EACH = {'map', 'filter', 'any', 'all', 'for_each', 'find', 'position', 'filter_map', 'flat_map', 'take_while', 'skip_while',
        'inspect', 'try_for_each', 'find_map', 'retain'}


def _bare(t):
    while t is not None and t[0] in ('ref', 'mut'): t = t[1]
    while t is not None and t[0] == 'path' and t[1] == 'Box' and t[2]: t = t[2][0]
    return t


def _element(t):
    t = _bare(t)
    if t is not None and t[0] == 'path' and t[1] in ELEMENT and t[2]: return t[2][0]
    return None


class Reader:
    def __init__(self, f, structs, free, methods, consts):
        self.f, self.structs, self.free, self.methods, self.consts = f, structs, free, methods, consts
        self.scope = {}
        for name, t in f['params']:
            if isinstance(name, str):
                self.scope[name] = ('path', f['owner'], []) if name == 'self' and f['owner'] else t

    def result(self, fn, owner):
        t = fn.get('ret')
        return ('path', owner, []) if t == ('path', 'Self', []) and owner else t

    def typ(self, e):
        """the written type of an expression, or None where the source does not say."""
        if not isinstance(e, tuple) or not e: return None
        h = e[0]
        if h == 'path' and isinstance(e[1], list):
            if len(e[1]) == 1: return self.scope.get(e[1][0]) or self.consts.get(e[1][0])
            return None
        if h in ('mutref', 'deref', 'ref', 'paren') and len(e) > 1: return self.typ(e[1])
        if h == 'cast': return e[2]
        if h == 'field':
            base = _bare(self.typ(e[1]))
            if base is None: return None
            if base[0] == 'tuple' and isinstance(e[2], int) and e[2] < len(base[1]): return base[1][e[2]]
            if base[0] == 'path' and base[1] in self.structs: return self.structs[base[1]].get(e[2])
            return None
        if h == 'index':
            base = _bare(self.typ(e[1]))
            if isinstance(e[2], tuple) and e[2][:1] == ('range',): return base
            return _element(base)
        if h == 'try' and len(e) > 1:                               # `x?`: what the Result or the Option holds
            b = _bare(self.typ(e[1]))
            return b[2][0] if b is not None and b[0] == 'path' and b[1] in ('Result', 'Option') and b[2] else None
        if h == 'arrayrep' and len(e) > 1: return ('path', 'Vec', [self.typ(e[1])]) if self.typ(e[1]) is not None else None
        if h == 'array' and len(e) > 1 and isinstance(e[1], list) and e[1]:
            first = self.typ(e[1][0]); return ('path', 'Vec', [first]) if first is not None else None
        if h == 'macro' and e[1] == 'vec' and len(e) > 2 and isinstance(e[2], list) and e[2]:
            first = self.typ(e[2][0]); return ('path', 'Vec', [first]) if first is not None else None
        if h == 'bin' and e[1] in ('+', '-', '*', '/', '%'):
            return self.typ(e[2]) or self.typ(e[3])
        if h == 'mcall':
            r, m = self.typ(e[1]), e[2].partition('__w')[0] if isinstance(e[2], str) else e[2]      # one this pass has named already
            if m in ('len', 'count'): return USIZE
            b = _bare(r)
            if m in ('unwrap', 'expect', 'unwrap_or', 'unwrap_or_default') and b is not None and b[0] == 'path' and b[1] in ('Option', 'Result') and b[2]:
                return b[2][0]
            if m in ('get', 'first', 'last') and _element(b) is not None: return ('path', 'Option', [_element(b)])
            if m == 'enumerate' and _element(b) is not None: return ('path', 'Vec', [('tuple', [USIZE, _element(b)])])
            if b is not None and b[0] == 'path' and (b[1], m) in self.methods: return self.result(self.methods[(b[1], m)], b[1])
            if m in SAME: return r if r is not None else (self.typ(e[3][0]) if e[3] else None)
            return None
        if h == 'call' and e[1][0] == 'path' and isinstance(e[1][1], list):
            segs = e[1][1]
            if len(segs) == 1 and segs[0] in self.free: return self.result(self.free[segs[0]], None)
            if len(segs) == 2 and (segs[0], segs[1]) in self.methods: return self.result(self.methods[(segs[0], segs[1])], segs[0])
            if len(segs) == 2 and segs[0] in WIDTH and segs[1] == 'from': return ('path', segs[0], [])
            if len(segs) == 2 and segs[0] in WIDTH and segs[1] == 'try_from': return ('path', 'Result', [('path', segs[0], [])])
            return None
        if h == 'range' and len(e) > 2: return ('path', 'Vec', [self.typ(e[1]) or self.typ(e[2]) or USIZE]) if (self.typ(e[1]) or self.typ(e[2])) else None
        return None

    def width(self, e):
        t = _bare(self.typ(e))
        return WIDTH.get(t[1]) if t is not None and t[0] == 'path' and isinstance(t[1], str) else None

    def bind(self, pat, t):
        if t is None or not isinstance(pat, tuple) or not pat: return
        if pat[0] == 'pid' and isinstance(pat[1], str): self.scope.setdefault(pat[1], t)
        elif pat[0] == 'pat_at' and isinstance(pat[1], str): self.scope.setdefault(pat[1], t)
        elif pat[0] == 'ptuple':
            b = _bare(t)
            if b is not None and b[0] == 'tuple' and len(b[1]) == len(pat[1]):
                for p, x in zip(pat[1], b[1]): self.bind(p, x)

    def learn(self):
        """the types of the names the body binds, to a fixed point over what earlier names say."""
        for _ in range(4):
            before = len(self.scope)
            for n in _walk(self.f['body']):
                if not n: continue
                if n[0] == 'let' and len(n) == 5: self.bind(n[1], n[2] if n[2] is not None else (self.typ(n[3]) if n[3] is not None else None))
                elif n[0] == 'for' and len(n) == 4: self.bind(n[1], _element(self.typ(n[2])))
                elif n[0] == 'closure' and len(n) > 1 and isinstance(n[1], list):
                    for p in n[1]:
                        if isinstance(p, tuple) and len(p) == 2 and p[1] is not None: self.bind(p[0], p[1])
                elif n[0] == 'mcall' and isinstance(n[3], list):
                    closures = [a for a in n[3] if isinstance(a, tuple) and a[:1] == ('closure',) and isinstance(a[1], list)]
                    each = _element(self.typ(n[1]))
                    if n[2] in EACH and len(closures) == 1 and len(closures[0][1]) == 1: self.bind(closures[0][1][0][0], each)
                    if n[2] == 'fold' and len(n[3]) == 2 and closures and len(closures[0][1]) == 2:
                        self.bind(closures[0][1][0][0], self.typ(n[3][0])); self.bind(closures[0][1][1][0], each)
            if len(self.scope) == before: break

    def sized(self, e):
        if isinstance(e, list): return [self.sized(x) for x in e]
        if not isinstance(e, tuple) or not e: return e
        e = tuple(self.sized(x) if isinstance(x, (tuple, list)) else x for x in e)
        if e[0] == 'mcall' and isinstance(e[2], str) and e[2] in SIZED and isinstance(e[3], list) and len(e[3]) == 1:
            w = self.width(e[1]) or self.width(e[3][0])
            if w: return ('mcall', e[1], f'{e[2]}__w{w}', e[3]) + tuple(e[4:])
        return e


def annotate(items):
    """every function's body with those calls named by the width the source gives them; the count named and not."""
    structs = {i['name']: dict(i['fields']) for i in items if i['k'] == 'struct'}
    free = {i['name']: i for i in items if i['k'] == 'fn' and i['owner'] is None}
    methods = {(i['owner'], i.get('orig_name', i['name'])): i for i in items if i['k'] == 'fn' and i['owner'] is not None}
    consts = {i['name']: i['type'] for i in items if i['k'] == 'const' and i.get('type') is not None}
    named = left = 0
    for f in items:
        if f['k'] != 'fn': continue
        if not any(n and n[0] == 'mcall' and isinstance(n[2], str) and n[2] in SIZED for n in _walk(f['body'])): continue
        r = Reader(f, structs, free, methods, consts)
        r.learn()
        f['body'] = r.sized(f['body'])
        for n in _walk(f['body']):
            if n and n[0] == 'mcall' and isinstance(n[2], str):
                if n[2] in SIZED: left += 1
                elif n[2].partition('__w')[0] in SIZED: named += 1
    return named, left
