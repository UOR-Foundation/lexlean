// LexLean ts-std runtime (slice): the calculus primitives over the ts-std representation.
export const OVERFLOW: unique symbol = Symbol.for("lexlean.overflow");
export type Overflow = typeof OVERFLOW;
export type R<T> = T | Overflow;
export type Ord = -1 | 0 | 1;
export type Opt<T> = { readonly c: 0 } | { readonly c: 1; readonly f0: T };
export type Res<T, E> = { readonly c: 0; readonly f0: T } | { readonly c: 1; readonly f0: E };
export type List<T> = null | { readonly h: T; readonly t: List<T> };
export type Clo = { readonly fn: number; readonly k: readonly unknown[] };
type Kind = { readonly big: boolean; readonly bits: number; readonly signed: boolean; readonly lo: bigint; readonly hi: bigint };
const kind = (big: boolean, bits: number, signed: boolean): Kind =>
  Object.freeze({ big, bits, signed, lo: signed ? -(1n << BigInt(bits - 1)) : 0n, hi: signed ? (1n << BigInt(bits - 1)) - 1n : (1n << BigInt(bits)) - 1n });
const K_U8 = kind(false, 8, false);
const K_U16 = kind(false, 16, false);
const K_U32 = kind(false, 32, false);
const K_U64 = kind(true, 64, false);
const K_I8 = kind(false, 8, true);
const K_I16 = kind(false, 16, true);
const K_I32 = kind(false, 32, true);
const K_I64 = kind(true, 64, true);
const NAT_END = 1n << 64n;
const INT_LO = -(1n << 63n);
const INT_HI = (1n << 63n) - 1n;
const NONE: Opt<never> = Object.freeze({ c: 0 as const });
const some = <T>(f0: T): Opt<T> => Object.freeze({ c: 1 as const, f0 });
const ok = <T, E>(f0: T): Res<T, E> => Object.freeze({ c: 0 as const, f0 });
const err = <T, E>(f0: E): Res<T, E> => Object.freeze({ c: 1 as const, f0 });
const cons = <T>(h: T, t: List<T>): List<T> => Object.freeze({ h, t });
const pair = <A, B>(a: A, b: B): readonly [A, B] => Object.freeze([a, b] as const);
const nat = (x: bigint): R<bigint> => (x >= 0n && x < NAT_END ? x : OVERFLOW);
const int = (x: bigint): R<bigint> => (x >= INT_LO && x <= INT_HI ? x : OVERFLOW);
const natAdd = (a: bigint, b: bigint): R<bigint> => nat(a + b);
const natSub = (a: bigint, b: bigint): bigint => (a < b ? 0n : a - b);
const natMul = (a: bigint, b: bigint): R<bigint> => nat(a * b);
const natQuot = (a: bigint, b: bigint, z: bigint): bigint => (b === 0n ? z : a / b);
const natRem = (a: bigint, b: bigint, z: bigint): bigint => (b === 0n ? z : a % b);
const intAdd = (a: bigint, b: bigint): R<bigint> => int(a + b);
const intSub = (a: bigint, b: bigint): R<bigint> => int(a - b);
const intMul = (a: bigint, b: bigint): R<bigint> => int(a * b);
const intNeg = (a: bigint): R<bigint> => int(-a);
const intQuot = (a: bigint, b: bigint, z: bigint): R<bigint> => int(b === 0n ? z : a / b);
const intRem = (a: bigint, b: bigint, z: bigint): R<bigint> => int(b === 0n ? z : a % b);
const big = (x: number | bigint): bigint => (typeof x === "bigint" ? x : BigInt(x));
const out = (k: Kind, x: bigint): number | bigint => (k.big ? x : Number(x));
const fits = (k: Kind, x: bigint): boolean => x >= k.lo && x <= k.hi;
const fixed = (k: Kind, x: bigint): Opt<number | bigint> => (fits(k, x) ? some(out(k, x)) : NONE);
const wrap = (k: Kind, x: bigint): number | bigint => out(k, k.signed ? BigInt.asIntN(k.bits, x) : BigInt.asUintN(k.bits, x));
const fxAdd = (k: Kind, a: number | bigint, b: number | bigint) => fixed(k, big(a) + big(b));
const fxSub = (k: Kind, a: number | bigint, b: number | bigint) => fixed(k, big(a) - big(b));
const fxMul = (k: Kind, a: number | bigint, b: number | bigint) => fixed(k, big(a) * big(b));
const fxQuot = (k: Kind, a: number | bigint, b: number | bigint) => (big(b) === 0n ? NONE : fixed(k, big(a) / big(b)));
const fxNeg = (k: Kind, a: number | bigint) => fixed(k, -big(a));
const fxAnd = (k: Kind, a: number | bigint, b: number | bigint) => wrap(k, big(a) & big(b));
const fxOr = (k: Kind, a: number | bigint, b: number | bigint) => wrap(k, big(a) | big(b));
const fxXor = (k: Kind, a: number | bigint, b: number | bigint) => wrap(k, big(a) ^ big(b));
const fxNot = (k: Kind, a: number | bigint) => wrap(k, ~big(a));
const fxShl = (k: Kind, a: number | bigint, s: number) => (s < k.bits ? some(wrap(k, big(a) << BigInt(s))) : NONE);
const fxShr = (k: Kind, a: number | bigint, s: number) => (s < k.bits ? some(wrap(k, big(a) >> BigInt(s))) : NONE);
const convert = (k: Kind, a: number | bigint) => fixed(k, big(a));
const eq = (a: unknown, b: unknown): boolean => {
  if (a instanceof Uint8Array && b instanceof Uint8Array) return compareBytes(a, b) === 0;
  return a === b;
};
const cmpStr = (a: string, b: string): Ord => {
  const x = a[Symbol.iterator](), y = b[Symbol.iterator]();
  for (;;) {
    const p = x.next(), q = y.next();
    if (p.done) return q.done ? 0 : -1;
    if (q.done) return 1;
    const c = p.value.codePointAt(0)!, d = q.value.codePointAt(0)!;
    if (c !== d) return c < d ? -1 : 1;
  }
};
const compare = (a: any, b: any): Ord => {
  if (typeof a === "bigint" || typeof a === "number") return a < b ? -1 : a > b ? 1 : 0;
  if (typeof a === "boolean") return a === b ? 0 : a ? 1 : -1;
  if (typeof a === "string") return cmpStr(a, b);
  if (Array.isArray(a)) { const c = compare(a[0], b[0]); return c !== 0 ? c : compare(a[1], b[1]); }
  let x = a, y = b;
  while (x !== null && y !== null) { const c = compare(x.h, y.h); if (c !== 0) return c; x = x.t; y = y.t; }
  return x === null ? (y === null ? 0 : -1) : 1;
};
const compareBytes = (a: Uint8Array, b: Uint8Array): Ord => {
  const n = Math.min(a.length, b.length);
  for (let i = 0; i < n; i++) if (a[i] !== b[i]) return a[i] < b[i] ? -1 : 1;
  return a.length === b.length ? 0 : a.length < b.length ? -1 : 1;
};
const listAppend = <T>(a: List<T>, b: List<T>): List<T> => {
  const items: T[] = [];
  for (let x = a; x !== null; x = x.t) items.push(x.h);
  let outList = b;
  for (let i = items.length - 1; i >= 0; i--) outList = cons(items[i], outList);
  return outList;
};
const bytesAppend = (a: Uint8Array, b: Uint8Array): Uint8Array => { const o = new Uint8Array(a.length + b.length); o.set(a, 0); o.set(b, a.length); return o; };
const listLen = <T>(a: List<T>): bigint => { let n = 0n; for (let x = a; x !== null; x = x.t) n++; return n; };
const strLen = (a: string): bigint => { let n = 0n; for (const _ of a) n++; return n; };
const listIndex = <T>(a: List<T>, i: bigint): Opt<T> => { let x = a; for (let j = 0n; x !== null; j++, x = x.t) if (j === i) return some(x.h); return NONE; };
const bytesIndex = (a: Uint8Array, i: bigint): Opt<number> => (i < BigInt(a.length) ? some(a[Number(i)]) : NONE);
const listSlice = <T>(a: List<T>, s: bigint, n: bigint): Opt<List<T>> => {
  const items: T[] = [];
  for (let x = a; x !== null; x = x.t) items.push(x.h);
  if (s + n > BigInt(items.length)) return NONE;
  let o: List<T> = null;
  for (let i = Number(s + n) - 1; i >= Number(s); i--) o = cons(items[i], o);
  return some(o);
};
const bytesSlice = (a: Uint8Array, s: bigint, n: bigint): Opt<Uint8Array> => (s + n > BigInt(a.length) ? NONE : some(a.slice(Number(s), Number(s + n))));
const utf8Encode = (a: string): Uint8Array => new TextEncoder().encode(a);
const utf8Decode = (a: Uint8Array): Opt<string> => { try { return some(new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(a)); } catch { return NONE; } };
const update = (a: Uint8Array, i: bigint, v: number): Opt<Uint8Array> => { if (i >= BigInt(a.length)) return NONE; const o = a.slice(); o[Number(i)] = v; return some(o); };
const splitExact = (t: string, d: string, max: number): Opt<List<string>> => {
  if (d === "") return NONE;
  const fields = t.split(d);
  if (fields.length > max) return NONE;
  let o: List<string> = null;
  for (let i = fields.length - 1; i >= 0; i--) o = cons(fields[i], o);
  return some(o);
};
const join = (a: List<string>, d: string): string => { const items: string[] = []; for (let x = a; x !== null; x = x.t) items.push(x.h); return items.join(d); };
const formatDecimal = (a: number | bigint): string => String(a);
const canonicalDecimal = (t: string): boolean => /^-?(0|[1-9][0-9]*)$/.test(t) && t !== "-0";
const parseInt64 = (t: string): R<Opt<bigint>> => { if (!canonicalDecimal(t)) return NONE; const v = int(BigInt(t)); return v === OVERFLOW ? OVERFLOW : some(v); };
const parseFixed = (k: Kind, t: string): Opt<number | bigint> => (canonicalDecimal(t) ? fixed(k, BigInt(t)) : NONE);
const bytesOf = (hex: string): Uint8Array => { const o = new Uint8Array(hex.length / 2); for (let i = 0; i < o.length; i++) o[i] = parseInt(hex.slice(2 * i, 2 * i + 2), 16); return o; };
const unreachable = (): never => { throw new Error("lexlean: unreachable"); };
const refuse = (what: string): never => { throw new TypeError("lexlean: " + what); };
const isNat = (x: any): boolean => typeof x === "bigint" && x >= 0n && x < NAT_END;
const isInt = (x: any): boolean => typeof x === "bigint" && x >= INT_LO && x <= INT_HI;
const isFixed = (k: Kind, x: any): boolean => (k.big ? typeof x === "bigint" : typeof x === "number" && Number.isInteger(x)) && fits(k, big(x));
const isText = (x: any): boolean => typeof x === "string" && (x as any).isWellFormed();
const isTag = (x: any, c: number, n: number): boolean => typeof x === "object" && x !== null && x.c === c && Object.keys(x).length === n + 1;
