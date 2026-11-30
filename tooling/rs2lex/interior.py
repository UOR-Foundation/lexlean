"""Interior mutability as state threading.

Cell<T> and RefCell<T> are translated as T. A `&T` parameter (`&self` included) that is the root of a mutation can
only be mutated in Rust through interior mutability, so it is upgraded to `&mut T`, and the translator's `&mut` rule
then threads its value through every caller. The upgrade is a fixpoint over the call graph: passing such a parameter
to a callee whose parameter was upgraded is a mutation too.

Sound when the same cell is not reachable through two different references during one call (no aliasing), which is
the shape of a context object passed down; the differential against the Rust is what checks it. A mutation through
a local variable bound to part of a parameter (a held `borrow_mut()` guard, `let c = &self.cache`) is an alias the
threading would lose, so the function is marked refused instead."""
import collections
import rs2lex_core as core

THROUGH = {'borrow', 'borrow_mut', 'get_mut', 'as_mut', 'as_ref', 'deref', 'deref_mut'}
MUTATING = set(core.MUTATORS) | {'set', 'replace', 'take', 'borrow_mut', 'get_mut', 'update', 'swap', 'clear', 'entry'}

# the types a value can be written through behind a shared reference, and the standard types that hold only what their
# arguments hold
INTERIOR = {'Cell', 'RefCell', 'UnsafeCell', 'OnceCell', 'OnceLock', 'LazyCell', 'LazyLock', 'Mutex', 'RwLock', 'AtomicBool',
            'AtomicUsize', 'AtomicU8', 'AtomicU16', 'AtomicU32', 'AtomicU64', 'AtomicIsize', 'AtomicI32', 'AtomicI64'}
PLAIN = {'Vec', 'Option', 'Result', 'Box', 'Rc', 'Arc', 'BTreeMap', 'BTreeSet', 'HashMap', 'HashSet', 'VecDeque', 'String',
         'str', 'bool', 'char', 'usize', 'isize', 'u8', 'u16', 'u32', 'u64', 'u128', 'i8', 'i16', 'i32', 'i64', 'i128', 'f32',
         'f64', 'Path', 'PathBuf', 'Utf8Path', 'Utf8PathBuf', 'Cow', 'Ordering', 'Range', 'PhantomData'}

def writable_behind_shared(items):
    """a test of a type: can a value of it change behind `&`? Only where a cell is somewhere inside it. A type this
    cannot see into (a generic parameter, an alias, a trait object, a type of another crate) is taken to hold one."""
    types = {i['name']: i for i in items if i['k'] in ('struct', 'enum')}
    known = {}
    def holds(t, owner, seen):
        if t is None: return False
        if t[0] in ('ref', 'mut'): return holds(t[1], owner, seen)
        if t[0] == 'tuple': return any(holds(x, owner, seen) for x in t[1])
        if t[0] != 'path' or not isinstance(t[1], str): return True
        n, args = t[1], t[2]
        if n == 'Self':
            if owner is None: return True
            n, args = owner, []
        if n in INTERIOR or any(holds(a, owner, seen) for a in args): return True
        if n in types:
            if n in seen: return False                      # a recursive type: what is outside the cycle decides
            if n in known and not seen: return known[n]
            it = types[n]
            fields = [ft for _, ft in it['fields']] if it['k'] == 'struct' else [ft for _, fs in it['variants'] for _, ft in fs]
            found = any(holds(ft, n, seen | {n}) for ft in fields)
            if not seen: known[n] = found
            return found
        return n not in PLAIN
    return lambda t, owner: holds(t, owner, frozenset())

def walk(e):
    if isinstance(e, list):
        for x in e: yield from walk(x)
    elif isinstance(e, tuple) and e:
        yield e
        for x in e:
            if isinstance(x, (tuple, list)): yield from walk(x)

def root(a):
    while a and isinstance(a, tuple):
        if a[0] in ('mutref', 'deref', 'field', 'index'): a = a[1]; continue
        if a[0] == 'mcall' and a[2] in THROUGH and not a[3]: a = a[1]; continue
        break
    return a[1][0] if a and a[0] == 'path' and len(a[1]) == 1 else None

def infer(items):
    fns = [i for i in items if i['k'] == 'fn']
    # a call by a bare name is of a free function, whose name is its own; `Type::function` is that type's; a method
    # call names no type here, so it is any type's method of that name. A free function and a method that share a
    # name are not each other's callee.
    free, typed, methods = {}, {}, collections.defaultdict(list)
    for f in fns:
        if f['owner'] is None: free[f['name']] = [f]
        else: typed[(f['owner'], f['name'])] = [f]; methods[f['name']].append(f)
    def mut_positions(found):
        return {i for f in found for i, (_, t) in enumerate(f['params']) if t[0] == 'mut'}
    upgraded = 0
    can_change = writable_behind_shared(items)
    changed = True
    while changed:
        changed = False
        for f in fns:
            refs = {p for p, t in f['params'] if t[0] == 'ref'}
            roots = set()
            for n in walk(f['body']):
                if n[0] == 'mcall' and n[2] in MUTATING: roots.add(root(n[1]))
                elif n[0] == 'assign': roots.add(root(n[1]))
                if n[0] == 'call' and n[1][0] == 'path' and len(n[1][1]) in (1, 2):
                    segs = [f['owner'] if x == 'Self' else x for x in n[1][1]]
                    found = free.get(segs[0], []) if len(segs) == 1 else typed.get((segs[0], segs[1]), [])
                    for i in mut_positions(found):
                        if i < len(n[2]): roots.add(root(n[2][i]))
                if n[0] == 'mcall':
                    asts = [n[1]] + list(n[3])
                    for i in mut_positions(methods.get(n[2], [])):
                        if i < len(asts): roots.add(root(asts[i]))
            # a mutation is found by a method's name, which a read may share (`get`, `next`, `take` of some other type):
            # behind `&`, only a type with a cell inside it can change, so only such a parameter is threaded
            kinds = dict(f['params'])
            hit = {p for p in refs & roots if can_change(kinds[p], f['owner'])}
            if hit:
                f['params'] = [(p, ('mut', t[1]) if p in hit else t) for p, t in f['params']]
                f['interior'] = True; upgraded += len(hit); changed = True
    # a local that only names a place in a parameter (`let g = self.cache.borrow_mut()`, `let c = &mut self.state`)
    # is that place for as long as it lives (the borrow rules keep the place from changing under it): every use of
    # it becomes the place, so its writes reach the threaded parameter. Bound once, never assigned, and a place made
    # of fields, borrows and dereferences only.
    def placelike(e, params):
        while isinstance(e, tuple) and e:
            if e[0] in ('mutref', 'deref', 'field'): e = e[1]; continue
            if e[0] == 'mcall' and e[2] in THROUGH and not e[3]: e = e[1]; continue
            return e[0] == 'path' and len(e[1]) == 1 and e[1][0] in params
        return False
    def substitute(e, name, place):
        if isinstance(e, list): return [substitute(x, name, place) for x in e]
        if not isinstance(e, tuple): return e
        if e == ('path', [name]): return place
        if e and e[0] == 'block':
            stmts = [x for x in e[1] if not (x[0] == 'let' and x[1] == ('pid', name))]
            return ('block', [substitute(x, name, place) for x in stmts], substitute(e[2], name, place))
        return tuple(substitute(x, name, place) for x in e)
    for f in fns:
        params = {p for p, _ in f['params']}
        lets = collections.Counter(n[1][1] for n in walk(f['body']) if n[0] == 'let' and n[1] and n[1][0] == 'pid')
        assigned = {root(n[1]) for n in walk(f['body']) if n[0] == 'assign' and n[1][0] == 'path'}
        for n in list(walk(f['body'])):
            if n[0] == 'let' and n[1] and n[1][0] == 'pid' and n[3] is not None and n[3][0] != 'path' and placelike(n[3], params):
                name = n[1][1]
                written = any((m[0] == 'mcall' and m[2] in MUTATING and root(m[1]) == name) or (m[0] == 'assign' and root(m[1]) == name)
                              for m in walk(f['body']))
                in_format = any(m[0] in ('str', 'macro') and ('{' + name) in repr(m) for m in walk(f['body']))
                if written and not in_format and lets[name] == 1 and name not in assigned and name not in params:
                    f['body'] = substitute(f['body'], name, n[3]); f['aliases_inlined'] = f.get('aliases_inlined', 0) + 1
    # a local bound to part of a parameter, then mutated: an alias the threading cannot follow. Not every such local
    # is an alias. `let mut term = self.head;` takes a value, and `term = …` or `term.push(…)` after it changes the
    # local alone. It is another name for the parameter's part only where it was bound through `&mut` or a borrow, where
    # the part is itself a `&mut` (a field of that type), or where a cell is written through it.
    types = {i['name']: i for i in items if i['k'] in ('struct', 'enum')}
    def part_type(e, kinds, owner):
        """the written type of a chain of fields from a parameter, or None where it is not one this can follow."""
        if e[0] == 'path' and len(e[1]) == 1:
            t = kinds.get(e[1][0])
            if e[1][0] == 'self' and owner is not None: return ('path', owner, [])
            return t
        if e[0] != 'field' or not isinstance(e[2], str): return None
        base = part_type(e[1], kinds, owner)
        while base is not None and base[0] in ('ref', 'mut'): base = base[1]
        if base is None or base[0] != 'path' or base[1] not in types or types[base[1]]['k'] != 'struct': return None
        return dict(types[base[1]]['fields']).get(e[2])
    CELL_WRITES = {'set', 'replace', 'take', 'swap', 'update', 'borrow_mut', 'get_mut'}
    for f in fns:
        params = {p for p, _ in f['params']}
        kinds = dict(f['params'])
        bound = {}
        for n in walk(f['body']):
            if n[0] == 'let' and n[1] and n[1][0] == 'pid' and n[3] is not None and root(n[3]) in params and n[3][0] != 'path':
                bound[n[1][1]] = n[3]
        if not bound: continue
        def a_value(name):
            """the local holds a value taken from the parameter, and no cell: nothing written to it reaches the parameter."""
            init = bound[name]
            if init[0] in ('mutref', 'deref') or (init[0] == 'mcall' and init[2] in THROUGH): return False, False
            t = part_type(init, kinds, f['owner'])
            if t is None or t[0] == 'mut': return False, False
            return True, can_change(t, f['owner'])
        for n in walk(f['body']):
            r = None
            if n[0] == 'mcall' and n[2] in MUTATING:
                r = root(n[1])
                if r in bound and n[1] == ('path', [r]):
                    value, cells = a_value(r)
                    if value and (not cells or n[2] not in CELL_WRITES): r = None      # the local itself is changed
            elif n[0] == 'assign':
                r = root(n[1])
                if r in bound and n[1] == ('path', [r]) and a_value(r)[0]: r = None    # the local is given another value
            if r in bound:
                f['refuse'] = 'a mutation through a local alias of a parameter (interior mutability)'; break
    return upgraded
