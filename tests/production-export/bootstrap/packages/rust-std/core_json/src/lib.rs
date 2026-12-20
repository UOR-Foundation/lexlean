#![forbid(unsafe_code)]
use core::cmp::Ordering;

use core::sync::atomic::{AtomicU64, Ordering as Memory};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Overflow;

pub type R<T> = Result<T, Overflow>;

static WORK: AtomicU64 = AtomicU64::new(0);

pub fn tick(units: u64) { WORK.fetch_add(units, Memory::Relaxed); }

pub fn work() -> u64 { WORK.load(Memory::Relaxed) }

pub trait Same {
    fn same(&self, other: &Self) -> bool;
}

pub trait Key {
    fn key(&self, other: &Self) -> Ordering;
}

impl Same for bool {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for bool {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u8 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u8 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u16 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u16 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u32 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u32 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for u64 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for u64 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i8 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i8 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i16 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i16 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i32 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i32 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for i64 {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl Key for i64 {
    fn key(&self, other: &Self) -> Ordering { self.cmp(other) }
}

impl Same for Ordering {
    fn same(&self, other: &Self) -> bool { self == other }
}

impl<A: Key, B: Key> Key for (A, B) {
    fn key(&self, other: &Self) -> Ordering { match self.0.key(&other.0) { Ordering::Equal => self.1.key(&other.1), decided => decided, } }
}

pub fn equal<T: Same>(a: T, b: T) -> bool { a.same(&b) }

pub fn compare<T: Key>(a: T, b: T) -> Ordering { a.key(&b) }

pub fn nat_add(p0: u64, p1: u64) -> R<u64> {
    match u64::checked_add(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn nat_sub(p0: u64, p1: u64) -> u64 {
    u64::saturating_sub(p0, p1)
}

pub fn nat_mul(p0: u64, p1: u64) -> R<u64> {
    match u64::checked_mul(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn nat_quot(p0: u64, p1: u64, p2: u64) -> u64 {
    u64::checked_div(p0, p1).unwrap_or(p2)
}

pub fn nat_rem(p0: u64, p1: u64, p2: u64) -> u64 {
    u64::checked_rem(p0, p1).unwrap_or(p2)
}

pub fn nat_eq(p0: u64, p1: u64) -> bool {
    core::cmp::PartialEq::eq(&p0, &p1)
}

pub fn nat_le(p0: u64, p1: u64) -> bool {
    core::cmp::PartialOrd::le(&p0, &p1)
}

pub fn nat_lt(p0: u64, p1: u64) -> bool {
    core::cmp::PartialOrd::lt(&p0, &p1)
}

pub fn nat_succ(p0: u64) -> R<u64> {
    match u64::checked_add(p0, 1u64) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<u64, Overflow>(Overflow)
        }
    }
}

pub fn int_add(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_add(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_sub(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_sub(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_mul(p0: i64, p1: i64) -> R<i64> {
    match i64::checked_mul(p0, p1) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_neg(p0: i64) -> R<i64> {
    match i64::checked_neg(p0) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    }
}

pub fn int_quot(p0: i64, p1: i64, p2: i64) -> R<i64> {
    { let value = { let (a, b, z): (i64, i64, i64) = (p0, p1, p2); if b == 0 { Some(z) } else { a.checked_div(b) } }; match value {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<i64, Overflow>(Overflow)
        }
    } }
}

pub fn int_rem(p0: i64, p1: i64, p2: i64) -> i64 {
    { let (a, b, z): (i64, i64, i64) = (p0, p1, p2); if b == 0 { z } else { a.wrapping_rem(b) } }
}

pub fn bool_not(p0: bool) -> bool {
    !p0
}

pub fn bool_and(p0: bool, p1: bool) -> bool {
    if p0 {
        p1
    } else {
        false
    }
}

pub fn bool_or(p0: bool, p1: bool) -> bool {
    if p0 {
        true
    } else {
        p1
    }
}

pub mod fixed_u8 {
    pub fn checked_add(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u8, p1: u8) -> Option<u8> {
        u8::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u8, p1: u8) -> u8 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u8, p1: u8) -> u8 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u8, p1: u8) -> u8 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u8) -> u8 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u8, p1: u32) -> Option<u8> {
        u8::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u8, p1: u32) -> Option<u8> {
        u8::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u8> {
        u8::try_from(p0).ok()
    }
}

pub mod fixed_u16 {
    pub fn checked_add(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u16, p1: u16) -> Option<u16> {
        u16::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u16, p1: u16) -> u16 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u16, p1: u16) -> u16 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u16, p1: u16) -> u16 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u16) -> u16 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u16, p1: u32) -> Option<u16> {
        u16::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u16, p1: u32) -> Option<u16> {
        u16::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u16> {
        u16::try_from(p0).ok()
    }
}

pub mod fixed_u32 {
    pub fn checked_add(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u32, p1: u32) -> u32 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u32, p1: u32) -> u32 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u32, p1: u32) -> u32 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u32) -> u32 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u32, p1: u32) -> Option<u32> {
        u32::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u32> {
        u32::try_from(p0).ok()
    }
}

pub mod fixed_u64 {
    pub fn checked_add(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: u64, p1: u64) -> Option<u64> {
        u64::checked_div(p0, p1)
    }

    pub fn bit_and(p0: u64, p1: u64) -> u64 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: u64, p1: u64) -> u64 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: u64, p1: u64) -> u64 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: u64) -> u64 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: u64, p1: u32) -> Option<u64> {
        u64::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: u64, p1: u32) -> Option<u64> {
        u64::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<u64> {
        u64::try_from(p0).ok()
    }
}

pub mod fixed_i8 {
    pub fn checked_add(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i8, p1: i8) -> Option<i8> {
        i8::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i8, p1: i8) -> i8 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i8, p1: i8) -> i8 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i8, p1: i8) -> i8 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i8) -> i8 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i8, p1: u32) -> Option<i8> {
        i8::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i8, p1: u32) -> Option<i8> {
        i8::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i8> {
        i8::try_from(p0).ok()
    }
}

pub fn checked_neg_i8(p0: i8) -> Option<i8> {
    i8::checked_neg(p0)
}

pub mod fixed_i16 {
    pub fn checked_add(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i16, p1: i16) -> Option<i16> {
        i16::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i16, p1: i16) -> i16 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i16, p1: i16) -> i16 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i16, p1: i16) -> i16 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i16) -> i16 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i16, p1: u32) -> Option<i16> {
        i16::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i16, p1: u32) -> Option<i16> {
        i16::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i16> {
        i16::try_from(p0).ok()
    }
}

pub fn checked_neg_i16(p0: i16) -> Option<i16> {
    i16::checked_neg(p0)
}

pub mod fixed_i32 {
    pub fn checked_add(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i32, p1: i32) -> Option<i32> {
        i32::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i32, p1: i32) -> i32 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i32, p1: i32) -> i32 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i32, p1: i32) -> i32 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i32) -> i32 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i32, p1: u32) -> Option<i32> {
        i32::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i32, p1: u32) -> Option<i32> {
        i32::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i32> {
        i32::try_from(p0).ok()
    }
}

pub fn checked_neg_i32(p0: i32) -> Option<i32> {
    i32::checked_neg(p0)
}

pub mod fixed_i64 {
    pub fn checked_add(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_add(p0, p1)
    }

    pub fn checked_sub(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_sub(p0, p1)
    }

    pub fn checked_mul(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_mul(p0, p1)
    }

    pub fn checked_quot(p0: i64, p1: i64) -> Option<i64> {
        i64::checked_div(p0, p1)
    }

    pub fn bit_and(p0: i64, p1: i64) -> i64 {
        core::ops::BitAnd::bitand(p0, p1)
    }

    pub fn bit_or(p0: i64, p1: i64) -> i64 {
        core::ops::BitOr::bitor(p0, p1)
    }

    pub fn bit_xor(p0: i64, p1: i64) -> i64 {
        core::ops::BitXor::bitxor(p0, p1)
    }

    pub fn bit_not(p0: i64) -> i64 {
        core::ops::Not::not(p0)
    }

    pub fn shift_left(p0: i64, p1: u32) -> Option<i64> {
        i64::checked_shl(p0, p1)
    }

    pub fn shift_right(p0: i64, p1: u32) -> Option<i64> {
        i64::checked_shr(p0, p1)
    }

    pub fn convert(p0: i128) -> Option<i64> {
        i64::try_from(p0).ok()
    }
}

pub fn checked_neg_i64(p0: i64) -> Option<i64> {
    i64::checked_neg(p0)
}
use core::str;

use std::mem;

use std::rc::Rc;

#[derive(Clone)]
pub struct Str(Rc<str>);

impl Str {
    pub fn lit(text: &str) -> Str { Str(Rc::from(text)) }
    pub fn text(&self) -> &str { &self.0 }
    pub fn length(&self) -> u64 { chars(&self.0) }
    pub fn utf8_encode(&self) -> Bytes { tick(self.0.len() as u64); Bytes::lit(self.0.as_bytes()) }
    pub fn split_exact(&self, delimiter: &Str, maximum: u32) -> Option<List<Str>> { if delimiter.0.is_empty() { return None; }; chars(&self.0); let mut fields: Vec<Str> = Vec::new(); for piece in self.0.split(&*delimiter.0) { fields.push(Str::lit(piece)); }; if fields.len() as u128 > u128::from(maximum) { return None; }; Some(List::onto(fields, List::nil())) }
    pub fn join(texts: List<Str>, delimiter: &Str) -> Str { let mut out = String::new(); let mut first = true; let mut cursor = &texts; while let Repr::Cell(cell) = &cursor.0 { tick(1); if !first { chars(&delimiter.0); out.push_str(&delimiter.0); }; first = false; chars(&cell.head.0); out.push_str(&cell.head.0); cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for text in buffer[..*len].iter().rev() { tick(1); if !first { chars(&delimiter.0); out.push_str(&delimiter.0); }; first = false; chars(&text.0); out.push_str(&text.0); } }, _ => { }, }; Str::lit(&out) }
    pub fn parse_int(text: &Str) -> Option<Option<i64>> { match canonical_decimal(&text.0) { None => Some(None), Some(Some(n)) => match i64::try_from(n) { Ok(value) => Some(Some(value)), Err(_) => None, }, Some(None) => None, } }
    pub fn format_u8(a: u8) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u8(text: &Str) -> Option<u8> { match canonical_decimal(&text.0) { Some(Some(n)) => u8::try_from(n).ok(), _ => None, } }
    pub fn format_u16(a: u16) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u16(text: &Str) -> Option<u16> { match canonical_decimal(&text.0) { Some(Some(n)) => u16::try_from(n).ok(), _ => None, } }
    pub fn format_u32(a: u32) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u32(text: &Str) -> Option<u32> { match canonical_decimal(&text.0) { Some(Some(n)) => u32::try_from(n).ok(), _ => None, } }
    pub fn format_u64(a: u64) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_u64(text: &Str) -> Option<u64> { match canonical_decimal(&text.0) { Some(Some(n)) => u64::try_from(n).ok(), _ => None, } }
    pub fn format_i8(a: i8) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i8(text: &Str) -> Option<i8> { match canonical_decimal(&text.0) { Some(Some(n)) => i8::try_from(n).ok(), _ => None, } }
    pub fn format_i16(a: i16) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i16(text: &Str) -> Option<i16> { match canonical_decimal(&text.0) { Some(Some(n)) => i16::try_from(n).ok(), _ => None, } }
    pub fn format_i32(a: i32) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i32(text: &Str) -> Option<i32> { match canonical_decimal(&text.0) { Some(Some(n)) => i32::try_from(n).ok(), _ => None, } }
    pub fn format_i64(a: i64) -> Str { let text = a.to_string(); tick(text.len() as u64); Str::lit(&text) }
    pub fn parse_i64(text: &Str) -> Option<i64> { match canonical_decimal(&text.0) { Some(Some(n)) => i64::try_from(n).ok(), _ => None, } }
}

#[derive(Clone)]
pub struct Bytes(Rc<[u8]>);

impl Bytes {
    pub fn lit(octets: &[u8]) -> Bytes { Bytes(Rc::from(octets)) }
    pub fn octets(&self) -> &[u8] { &self.0 }
    pub fn update(mut a: Bytes, i: u64, byte: u8) -> Option<Bytes> { let at = match usize::try_from(i) { Ok(at) => at, Err(_) => return None, }; if at >= a.0.len() { return None; }; tick(1); match Rc::get_mut(&mut a.0) { Some(cells) => { let slot: &mut [u8] = cells; slot[at] = byte; Some(a) }, None => { tick(a.0.len() as u64); let mut out = Vec::with_capacity(a.0.len()); out.extend_from_slice(&a.0); out[at] = byte; Some(Bytes(Rc::from(out))) }, } }
    pub fn append(a: Bytes, b: Bytes) -> Bytes { tick((a.0.len() + b.0.len()) as u64); let mut out = Vec::with_capacity(a.0.len() + b.0.len()); out.extend_from_slice(&a.0); out.extend_from_slice(&b.0); Bytes(Rc::from(out)) }
    pub fn length(&self) -> u64 { self.0.len() as u64 }
    pub fn index(&self, i: u64) -> Option<u8> { match usize::try_from(i) { Ok(at) => self.0.get(at).copied(), Err(_) => None, } }
    pub fn slice(&self, start: u64, count: u64) -> Option<Bytes> { let end = u128::from(start) + u128::from(count); if end > self.0.len() as u128 { return None; }; tick(count); Some(Bytes::lit(&self.0[start as usize..end as usize])) }
    pub fn utf8_decode(&self) -> Option<Str> { tick(self.0.len() as u64); match str::from_utf8(&self.0) { Ok(text) => Some(Str::lit(text)), Err(_) => None, } }
    pub fn compare(&self, other: &Bytes) -> Ordering { tick(1 + self.0.len().min(other.0.len()) as u64); self.0.cmp(&other.0) }
}

pub struct Node<T> { head: T, tail: List<T> }

pub enum Repr<T> { Nil, Run { buffer: Rc<Vec<T>>, len: usize }, Cell(Rc<Node<T>>) }

pub struct List<T>(Repr<T>);

impl<T> Clone for List<T> {
    fn clone(&self) -> Self { List(match &self.0 { Repr::Nil => Repr::Nil, Repr::Run { buffer, len } => Repr::Run { buffer: buffer.clone(), len: *len }, Repr::Cell(cell) => Repr::Cell(cell.clone()), }) }
}

impl<T> List<T> {
    fn take(&mut self) -> Repr<T> { mem::replace(&mut self.0, Repr::Nil) }
}

impl<T> Drop for Node<T> {
    fn drop(&mut self) { let mut next = match self.tail.take() { Repr::Cell(cell) => Some(cell), _ => None, }; while let Some(cell) = next { match Rc::try_unwrap(cell) { Ok(mut node) => next = match node.tail.take() { Repr::Cell(cell) => Some(cell), _ => None, }, Err(_) => break, } } }
}

impl<T: Clone> List<T> {
    pub fn nil() -> Self { List(Repr::Nil) }
    pub fn cons(head: T, mut tail: List<T>) -> Self { List(match tail.take() { Repr::Nil => { let mut buffer = Vec::with_capacity(16); buffer.push(head); Repr::Run { buffer: Rc::new(buffer), len: 1 } }, Repr::Run { mut buffer, len } => { match Rc::get_mut(&mut buffer) { Some(cells) => { cells.truncate(len); cells.push(head); Repr::Run { buffer, len: len + 1 } }, None => { let mut cells = Vec::with_capacity(len + 1); cells.extend_from_slice(&buffer[..len]); cells.push(head); Repr::Run { buffer: Rc::new(cells), len: len + 1 } }, } }, rest => Repr::Cell(Rc::new(Node { head, tail: List(rest) })), }) }
    pub fn uncons(&self) -> Option<(T, List<T>)> { match &self.0 { Repr::Nil => None, Repr::Run { buffer, len } => { let head = buffer[len - 1].clone(); Some((head, List(if *len == 1 { Repr::Nil } else { Repr::Run { buffer: buffer.clone(), len: len - 1 } }))) }, Repr::Cell(cell) => Some((cell.head.clone(), cell.tail.clone())), } }
    pub fn length(&self) -> u64 { let mut count = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); count += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer: _, len } => { tick(*len as u64); count += *len as u64; }, _ => { }, }; count }
    pub fn append(a: List<T>, b: List<T>) -> List<T> { List::onto(a.items(), b) }
    pub fn index(&self, i: u64) -> Option<T> { let mut position = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); if position == i { return Some(cell.head.clone()); }; position += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { if position <= i { let k = i - position; if k < *len as u64 { tick(k + 1); return Some(buffer[*len - 1 - k as usize].clone()); }; }; tick(*len as u64); }, _ => { }, }; None }
    pub fn slice(&self, start: u64, count: u64) -> Option<List<T>> { let end = u128::from(start) + u128::from(count); let mut part = Vec::new(); let mut position: u128 = 0; let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); if position >= end { return Some(List::onto(part, List::nil())); }; if position >= u128::from(start) { part.push(cell.head.clone()); }; position += 1; cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); if position >= end { return Some(List::onto(part, List::nil())); }; if position >= u128::from(start) { part.push(item.clone()); }; position += 1; } }, _ => { }, }; if position < end { None } else { Some(List::onto(part, List::nil())) } }
    fn items(&self) -> Vec<T> { let mut out = Vec::new(); let mut cursor = self; while let Repr::Cell(cell) = &cursor.0 { tick(1); out.push(cell.head.clone()); cursor = &cell.tail; }; match &cursor.0 { Repr::Run { buffer, len } => { for item in buffer[..*len].iter().rev() { tick(1); out.push(item.clone()); } }, _ => { }, }; out }
    fn onto(mut items: Vec<T>, tail: List<T>) -> List<T> { let mut out = tail; while let Some(item) = items.pop() { tick(1); out = List::cons(item, out); }; out }
}

pub fn chars(text: &str) -> u64 { let mut count = 0; for _ in text.chars() { tick(1); count += 1; }; count }

impl Same for Str {
    fn same(&self, other: &Self) -> bool { let mut left = self.0.chars(); let mut right = other.0.chars(); loop { tick(1); match (left.next(), right.next()) { (None, None) => return true, (a, b) if a != b => return false, _ => { }, } } }
}

impl Same for Bytes {
    fn same(&self, other: &Self) -> bool { tick(1 + self.0.len().min(other.0.len()) as u64); self.0 == other.0 }
}

impl Key for Str {
    fn key(&self, other: &Self) -> Ordering { let mut left = self.0.chars(); let mut right = other.0.chars(); loop { tick(1); match (left.next(), right.next()) { (None, None) => return Ordering::Equal, (None, Some(_)) => return Ordering::Less, (Some(_), None) => return Ordering::Greater, (Some(a), Some(b)) => match a.cmp(&b) { Ordering::Equal => { }, decided => return decided, }, } } }
}

pub fn canonical_decimal(text: &str) -> Option<Option<i128>> { let digits = match text.strip_prefix('-') { Some(rest) => rest, None => text, }; let mut canonical = !digits.is_empty() && (digits == "0" || !digits.starts_with('0')) && text != "-0"; for c in digits.chars() { tick(1); canonical = canonical && c.is_ascii_digit(); }; if !canonical { return None; }; Some(text.parse::<i128>().ok()) }

pub fn append_list<T: Clone>(p0: List<T>, p1: List<T>) -> List<T> {
    List::append(p0, p1)
}

pub fn length_list<T: Clone>(p0: List<T>) -> u64 {
    List::length(&p0)
}

pub fn index_list<T: Clone>(p0: List<T>, p1: u64) -> Option<T> {
    List::index(&p0, p1)
}

pub fn slice_list<T: Clone>(p0: List<T>, p1: u64, p2: u64) -> Option<List<T>> {
    List::slice(&p0, p1, p2)
}

pub fn append_bytes(p0: Bytes, p1: Bytes) -> Bytes {
    Bytes::append(p0, p1)
}

pub fn length_bytes(p0: Bytes) -> u64 {
    Bytes::length(&p0)
}

pub fn length_string(p0: Str) -> u64 {
    Str::length(&p0)
}

pub fn index_bytes(p0: Bytes, p1: u64) -> Option<u8> {
    Bytes::index(&p0, p1)
}

pub fn slice_bytes(p0: Bytes, p1: u64, p2: u64) -> Option<Bytes> {
    Bytes::slice(&p0, p1, p2)
}

pub fn utf8_encode(p0: Str) -> Bytes {
    Str::utf8_encode(&p0)
}

pub fn utf8_decode(p0: Bytes) -> Option<Str> {
    Bytes::utf8_decode(&p0)
}

pub fn compare_bytes(p0: Bytes, p1: Bytes) -> Ordering {
    Bytes::compare(&p0, &p1)
}

pub fn split_exact(p0: Str, p1: Str, p2: u32) -> Option<List<Str>> {
    Str::split_exact(&p0, &p1, p2)
}

pub fn join(p0: List<Str>, p1: Str) -> Str {
    Str::join(p0, &p1)
}

pub fn format_u8(p0: u8) -> Str {
    Str::format_u8(p0)
}

pub fn parse_u8(p0: Str) -> Option<u8> {
    Str::parse_u8(&p0)
}

pub fn format_u16(p0: u16) -> Str {
    Str::format_u16(p0)
}

pub fn parse_u16(p0: Str) -> Option<u16> {
    Str::parse_u16(&p0)
}

pub fn format_u32(p0: u32) -> Str {
    Str::format_u32(p0)
}

pub fn parse_u32(p0: Str) -> Option<u32> {
    Str::parse_u32(&p0)
}

pub fn format_u64(p0: u64) -> Str {
    Str::format_u64(p0)
}

pub fn parse_u64(p0: Str) -> Option<u64> {
    Str::parse_u64(&p0)
}

pub fn format_i8(p0: i8) -> Str {
    Str::format_i8(p0)
}

pub fn parse_i8(p0: Str) -> Option<i8> {
    Str::parse_i8(&p0)
}

pub fn format_i16(p0: i16) -> Str {
    Str::format_i16(p0)
}

pub fn parse_i16(p0: Str) -> Option<i16> {
    Str::parse_i16(&p0)
}

pub fn format_i32(p0: i32) -> Str {
    Str::format_i32(p0)
}

pub fn parse_i32(p0: Str) -> Option<i32> {
    Str::parse_i32(&p0)
}

pub fn format_i64(p0: i64) -> Str {
    Str::format_i64(p0)
}

pub fn parse_i64(p0: Str) -> Option<i64> {
    Str::parse_i64(&p0)
}

pub fn parse_int(p0: Str) -> R<Option<i64>> {
    match Str::parse_int(&p0) {
        Some(v0) => {
            Ok(v0)
        }
        None => {
            Err::<Option<i64>, Overflow>(Overflow)
        }
    }
}

pub fn format_int(p0: i64) -> Str {
    Str::format_i64(p0)
}

pub fn update_bytes(p0: Bytes, p1: u64, p2: u8) -> Option<Bytes> {
    Bytes::update(p0, p1, p2)
}

#[derive(Clone)]
pub enum Adt0 {
    C0(Bytes, List<Bytes>, List<Adt1>, List<u64>, List<Adt6>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(u64),
    C1(std::rc::Rc<Adt2>),
    C2(Bytes, List<Adt2>),
    C3(u64, u64),
    C4(Bytes, Adt3, u64, u64),
    C5(Bytes, Adt3, u64, u64),
    C6(Bytes, u64, u64, u64, bool),
    C7(Bytes),
    C8(List<u64>),
    C9(List<Adt4>, u64),
    C10(Bytes, Bytes, u64, u64),
}

#[derive(Clone)]
pub enum Adt2 {
    C0,
    C1(std::rc::Rc<Adt2>),
    C2(std::rc::Rc<Adt2>, std::rc::Rc<Adt2>),
    C3(std::rc::Rc<Adt2>, std::rc::Rc<Adt2>),
    C4(Bytes),
}

#[derive(Clone)]
pub enum Adt3 {
    C0,
    C1,
    C2,
    C3,
}

#[derive(Clone)]
pub enum Adt4 {
    C0(Bytes, std::rc::Rc<Adt5>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(bool),
    C1(Bytes),
    C2(Bytes),
    C3(Bytes),
    C4(Bytes),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(bool),
    C1(bool, u64),
    C2(Bytes),
    C3(std::rc::Rc<Adt6>),
    C4(std::rc::Rc<Adt6>),
    C5,
    C6(std::rc::Rc<Adt6>, std::rc::Rc<Adt6>),
    C7(Bytes, std::rc::Rc<Adt6>, std::rc::Rc<Adt6>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(u64, List<Bytes>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Fn0 {
    F4,
}

impl Fn0 {
    pub fn apply(&self, p0: Adt6) -> R<Bytes> {
        match self {
            Fn0::F4 => f4(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F7,
}

impl Fn1 {
    pub fn apply(&self, p0: Bytes) -> R<Bytes> {
        match self {
            Fn1::F7 => f7(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F9,
}

impl Fn2 {
    pub fn apply(&self, p0: Adt1) -> R<Bytes> {
        match self {
            Fn2::F9 => f9(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F11,
}

impl Fn3 {
    pub fn apply(&self, p0: u64) -> R<Bytes> {
        match self {
            Fn3::F11 => f11(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F14(Bytes),
}

impl Fn4 {
    pub fn apply(&self, p0: (bool, Bytes), p1: Bytes) -> (bool, Bytes) {
        match self {
            Fn4::F14(k0) => f14(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F16(Bytes),
    F63(Bytes),
    F71(u64, Bytes),
}

impl Fn5 {
    pub fn apply(&self, p0: (u64, Bytes)) -> R<Option<(u64, Bytes)>> {
        match self {
            Fn5::F16(k0) => f16(k0.clone(), p0),
            Fn5::F63(k0) => f63(k0.clone(), p0),
            Fn5::F71(k0, k1) => Ok(f71(*k0, k1.clone(), p0)),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F19(Fn0),
}

impl Fn6 {
    pub fn apply(&self, p0: List<Bytes>, p1: Adt6) -> R<List<Bytes>> {
        match self {
            Fn6::F19(k0) => f19(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F22(Fn1),
    F32,
    F81,
}

impl Fn7 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> R<List<Bytes>> {
        match self {
            Fn7::F22(k0) => f22(k0.clone(), p0, p1),
            Fn7::F32 => Ok(f32(p0, p1)),
            Fn7::F81 => Ok(f81(p0, p1)),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F24(Fn2),
}

impl Fn8 {
    pub fn apply(&self, p0: List<Bytes>, p1: Adt1) -> R<List<Bytes>> {
        match self {
            Fn8::F24(k0) => f24(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F27(Fn3),
    F37,
}

impl Fn9 {
    pub fn apply(&self, p0: List<Bytes>, p1: u64) -> R<List<Bytes>> {
        match self {
            Fn9::F27(k0) => f27(k0.clone(), p0, p1),
            Fn9::F37 => f37(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F39,
}

impl Fn10 {
    pub fn apply(&self, p0: List<Bytes>, p1: Adt4) -> R<List<Bytes>> {
        match self {
            Fn10::F39 => f39(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F42(u64, Bytes),
}

impl Fn11 {
    pub fn apply(&self, p0: Adt7) -> R<Option<Adt7>> {
        match self {
            Fn11::F42(k0, k1) => f42(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F55,
}

impl Fn12 {
    pub fn apply(&self, p0: List<Bytes>, p1: Adt2) -> R<List<Bytes>> {
        match self {
            Fn12::F55 => f55(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F66,
    F125,
}

impl Fn13 {
    pub fn apply(&self, p0: List<(Bytes, Bytes)>, p1: (Bytes, Bytes)) -> List<(Bytes, Bytes)> {
        match self {
            Fn13::F66 => f66(p0, p1),
            Fn13::F125 => f125(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F69,
}

impl Fn14 {
    pub fn apply(&self, p0: List<Bytes>, p1: (Bytes, Bytes)) -> R<List<Bytes>> {
        match self {
            Fn14::F69 => f69(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F80,
}

impl Fn15 {
    pub fn apply(&self, p0: List<Bytes>) -> R<Option<List<Bytes>>> {
        match self {
            Fn15::F80 => f80(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F84(Bytes),
}

impl Fn16 {
    pub fn apply(&self, p0: Option<Bytes>, p1: Bytes) -> Option<Bytes> {
        match self {
            Fn16::F84(k0) => f84(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F91(u64, Bytes),
}

impl Fn17 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn17::F91(k0, k1) => f91(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F94(u64),
}

impl Fn18 {
    pub fn apply(&self, p0: Adt8) -> R<Option<Adt8>> {
        match self {
            Fn18::F94(k0) => f94(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F101,
}

impl Fn19 {
    pub fn apply(&self, p0: List<List<(Bytes, Bytes)>>, p1: (Bytes, Bytes)) -> List<List<(Bytes, Bytes)>> {
        match self {
            Fn19::F101 => f101(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn20 {
    F103,
}

impl Fn20 {
    pub fn apply(&self, p0: List<List<(Bytes, Bytes)>>) -> R<Option<List<List<(Bytes, Bytes)>>>> {
        match self {
            Fn20::F103 => f103(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn21 {
    F109,
}

impl Fn21 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn21::F109 => f109(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn22 {
    F112,
}

impl Fn22 {
    pub fn apply(&self, p0: List<List<(Bytes, Bytes)>>, p1: List<(Bytes, Bytes)>) -> List<List<(Bytes, Bytes)>> {
        match self {
            Fn22::F112 => f112(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn23 {
    F119,
}

impl Fn23 {
    pub fn apply(&self, p0: (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)) -> R<Option<(List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)>> {
        match self {
            Fn23::F119 => f119(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn24 {
    F124,
}

impl Fn24 {
    pub fn apply(&self, p0: (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))) -> Option<(List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))> {
        match self {
            Fn24::F124 => f124(p0),
        }
    }
}

pub fn f0(v0: Adt0) -> R<Bytes> {
    Ok(f1(List::cons(f2(Str::lit("{'declarations':["))?, List::cons(f1(f3(match v0.clone() {
        Adt0::C0(_, _, _, _, h1) => {
            h1
        }
    }, Fn0::F4)?, f5(Str::lit(","))), List::cons(f2(Str::lit("],'imports':["))?, List::cons(f1(f6(match v0.clone() {
        Adt0::C0(_, h2, _, _, _) => {
            h2
        }
    }, Fn1::F7)?, f5(Str::lit(","))), List::cons(f2(Str::lit("],'nodes':["))?, List::cons(f1(f8(match v0.clone() {
        Adt0::C0(_, _, h3, _, _) => {
            h3
        }
    }, Fn2::F9)?, f5(Str::lit(","))), List::cons(f2(Str::lit("],'proof_nodes':["))?, List::cons(f1(f10(match v0.clone() {
        Adt0::C0(_, _, _, h4, _) => {
            h4
        }
    }, Fn3::F11)?, f5(Str::lit(","))), List::cons(f2(Str::lit("],'spec':"))?, List::cons(f12(match v0 {
        Adt0::C0(h5, _, _, _, _) => {
            h5
        }
    })?, List::cons(f5(Str::lit("}")), List::<Bytes>::nil()))))))))))), f5(Str::lit(""))))
}

pub fn f1(v0: List<Bytes>, v1: Bytes) -> Bytes {
    let (_, h6) = f13(Fn4::F14(v1), (true, f5(Str::lit(""))), v0);
    h6
}

pub fn f2(v0: Str) -> R<Bytes> {
    let v1: Bytes = f5(v0);
    let (_, h7) = {
        let (h8, _) = f15(Fn5::F16(v1.clone()), {
            let a10 = {
                let a9 = v1;
                length_bytes(a9)
            };
            let a11 = 1u64;
            nat_add(a10, a11)?
        }, (0u64, Bytes::lit(&[])))?;
        h8
    };
    Ok(h7)
}

pub fn f3(v0: List<Adt6>, v1: Fn0) -> R<List<Bytes>> {
    f17(f18(Fn6::F19(v1), List::<Bytes>::nil(), v0)?)
}

pub fn f4(v0: Adt6) -> R<Bytes> {
    f20(v0)
}

pub fn f5(v0: Str) -> Bytes {
    let a12 = v0;
    utf8_encode(a12)
}

pub fn f6(v0: List<Bytes>, v1: Fn1) -> R<List<Bytes>> {
    f17(f21(Fn7::F22(v1), List::<Bytes>::nil(), v0)?)
}

pub fn f7(v0: Bytes) -> R<Bytes> {
    f12(v0)
}

pub fn f8(v0: List<Adt1>, v1: Fn2) -> R<List<Bytes>> {
    f17(f23(Fn8::F24(v1), List::<Bytes>::nil(), v0)?)
}

pub fn f9(v0: Adt1) -> R<Bytes> {
    f25(v0)
}

pub fn f10(v0: List<u64>, v1: Fn3) -> R<List<Bytes>> {
    f17(f26(Fn9::F27(v1), List::<Bytes>::nil(), v0)?)
}

pub fn f11(v0: u64) -> R<Bytes> {
    f28(v0)
}

pub fn f12(v0: Bytes) -> R<Bytes> {
    f29(v0)
}

pub fn f13(v0: Fn4, p16: (bool, Bytes), p17: List<Bytes>) -> (bool, Bytes) {
    let m15 = (p16, p17);
    {
        let mut m15 = m15;
        loop {
            let step = {
                let (v1, v2) = m15;
                let m13 = v2;
                match m13.uncons() {
                    None => {
                        Err::<((bool, Bytes), List<Bytes>), (bool, Bytes)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((bool, Bytes), List<Bytes>), (bool, Bytes)>(({
                            let c14: Fn4 = v0.clone();
                            c14.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m15 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f14(v0: Bytes, v1: (bool, Bytes), v2: Bytes) -> (bool, Bytes) {
    (false, {
        let (h18, _) = v1;
        if h18 {
            v2
        } else {
            f30(f30({
                let (_, h19) = v1;
                h19
            }, v0), v2)
        }
    })
}

pub fn f15(v0: Fn5, p24: u64, p25: (u64, Bytes)) -> R<((u64, Bytes), bool)> {
    let m23 = (p24, p25);
    {
        let mut m23 = m23;
        loop {
            let step = {
                let (v1, v2) = m23;
                let m20 = v1;
                if m20 == 0 {
                    Err::<(u64, (u64, Bytes)), R<((u64, Bytes), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m20 - 1;
                    let m22 = {
                        let c21: Fn5 = v0.clone();
                        c21.apply(v2.clone())?
                    };
                    match m22 {
                        None => {
                            Err::<(u64, (u64, Bytes)), R<((u64, Bytes), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (u64, Bytes)), R<((u64, Bytes), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m23 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f16(v0: Bytes, v1: (u64, Bytes)) -> R<Option<(u64, Bytes)>> {
    f31(v0, v1)
}

pub fn f17(v0: List<Bytes>) -> R<List<Bytes>> {
    f21(Fn7::F32, List::<Bytes>::nil(), v0)
}

pub fn f18(v0: Fn6, p29: List<Bytes>, p30: List<Adt6>) -> R<List<Bytes>> {
    let m28 = (p29, p30);
    {
        let mut m28 = m28;
        loop {
            let step = {
                let (v1, v2) = m28;
                let m26 = v2;
                match m26.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Adt6>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Adt6>), R<List<Bytes>>>(({
                            let c27: Fn6 = v0.clone();
                            c27.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m28 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f19(v0: Fn0, v1: List<Bytes>, v2: Adt6) -> R<List<Bytes>> {
    Ok(List::cons({
        let c31: Fn0 = v0;
        c31.apply(v2)?
    }, v1))
}

pub fn f20(v0: Adt6) -> R<Bytes> {
    f33(v0)
}

pub fn f21(v0: Fn7, p35: List<Bytes>, p36: List<Bytes>) -> R<List<Bytes>> {
    let m34 = (p35, p36);
    {
        let mut m34 = m34;
        loop {
            let step = {
                let (v1, v2) = m34;
                let m32 = v2;
                match m32.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), R<List<Bytes>>>(({
                            let c33: Fn7 = v0.clone();
                            c33.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m34 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f22(v0: Fn1, v1: List<Bytes>, v2: Bytes) -> R<List<Bytes>> {
    Ok(List::cons({
        let c37: Fn1 = v0;
        c37.apply(v2)?
    }, v1))
}

pub fn f23(v0: Fn8, p41: List<Bytes>, p42: List<Adt1>) -> R<List<Bytes>> {
    let m40 = (p41, p42);
    {
        let mut m40 = m40;
        loop {
            let step = {
                let (v1, v2) = m40;
                let m38 = v2;
                match m38.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Adt1>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Adt1>), R<List<Bytes>>>(({
                            let c39: Fn8 = v0.clone();
                            c39.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m40 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f24(v0: Fn2, v1: List<Bytes>, v2: Adt1) -> R<List<Bytes>> {
    Ok(List::cons({
        let c43: Fn2 = v0;
        c43.apply(v2)?
    }, v1))
}

pub fn f25(v0: Adt1) -> R<Bytes> {
    let m44 = v0;
    match m44 {
        Adt1::C0(v1) => {
            Ok(f30(f30(f2(Str::lit("{'i':"))?, f28(v1)?), f2(Str::lit(",'k':'b'}"))?))
        }
        Adt1::C1(r45) => {
            let v2 = (*r45).clone();
            Ok(f30(f30(f2(Str::lit("{'k':'s','l':"))?, f34(v2)?), f5(Str::lit("}"))))
        }
        Adt1::C2(v3, v4) => {
            Ok(f30(f30(f30(f30(f2(Str::lit("{'k':'c','n':"))?, f12(v3)?), f2(Str::lit(",'u':["))?), f35(v4)?), f5(Str::lit("]}"))))
        }
        Adt1::C3(v5, v6) => {
            Ok(f30(f30(f30(f30(f2(Str::lit("{'f':"))?, f28(v5)?), f2(Str::lit(",'k':'a','x':"))?), f28(v6)?), f5(Str::lit("}"))))
        }
        Adt1::C4(v7, v8, v9, v10) => {
            f36(f5(Str::lit("l")), v7, v8, v9, v10)
        }
        Adt1::C5(v11, v12, v13, v14) => {
            f36(f5(Str::lit("p")), v11, v12, v13, v14)
        }
        Adt1::C6(v15, v16, v17, v18, v19) => {
            Ok(f30(f30(f30(f30(f30(f30(f30(f30(f2(Str::lit("{'body':"))?, f28(v18)?), f2(Str::lit(",'d':"))?), if v19 {
                f5(Str::lit("true"))
            } else {
                f5(Str::lit("false"))
            }), f2(Str::lit(",'k':'e','n':"))?), f12(v15)?), f30(f2(Str::lit(",'t':"))?, f28(v16)?)), f30(f2(Str::lit(",'v':"))?, f28(v17)?)), f5(Str::lit("}"))))
        }
        Adt1::C7(v20) => {
            Ok(f30(f30(f2(Str::lit("{'k':'n','v':"))?, f12(v20)?), f5(Str::lit("}"))))
        }
        Adt1::C8(v21) => {
            Ok(f30(f30(f2(Str::lit("{'k':'t','v':["))?, f1(f17(f26(Fn9::F37, List::<Bytes>::nil(), v21)?)?, f5(Str::lit(",")))), f5(Str::lit("]}"))))
        }
        Adt1::C9(v22, v23) => {
            Ok(f30(f30(f30(f30(f2(Str::lit("{'k':'d','m':["))?, f1(f17(f38(Fn10::F39, List::<Bytes>::nil(), v22)?)?, f5(Str::lit(",")))), f2(Str::lit("],'x':"))?), f28(v23)?), f5(Str::lit("}"))))
        }
        Adt1::C10(v24, v25, v26, v27) => {
            Ok(f30(f30(f30(f30(f30(f30(f30(f30(f2(Str::lit("{'i':"))?, f28(v26)?), f2(Str::lit(",'k':'j','n':"))?), f12(v24)?), f2(Str::lit(",'s':"))?), f12(v25)?), f2(Str::lit(",'x':"))?), f28(v27)?), f5(Str::lit("}"))))
        }
    }
}

pub fn f26(v0: Fn9, p49: List<Bytes>, p50: List<u64>) -> R<List<Bytes>> {
    let m48 = (p49, p50);
    {
        let mut m48 = m48;
        loop {
            let step = {
                let (v1, v2) = m48;
                let m46 = v2;
                match m46.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<u64>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<u64>), R<List<Bytes>>>(({
                            let c47: Fn9 = v0.clone();
                            c47.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m48 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f27(v0: Fn3, v1: List<Bytes>, v2: u64) -> R<List<Bytes>> {
    Ok(List::cons({
        let c51: Fn3 = v0;
        c51.apply(v2)?
    }, v1))
}

pub fn f28(v0: u64) -> R<Bytes> {
    f40(v0)
}

pub fn f29(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a52 = v0.clone();
        length_bytes(a52)
    };
    let v2: Adt7 = {
        let (h53, _) = f41(Fn11::F42(v1, v0), {
            let a54 = v1;
            let a55 = 1u64;
            nat_add(a54, a55)?
        }, Adt7::C0(0u64, List::<Bytes>::nil()))?;
        h53
    };
    Ok(f43(f43(f44(Str::lit("\"")), f45(match v2 {
        Adt7::C0(_, h56) => {
            h56
        }
    })?), f44(Str::lit("\""))))
}

pub fn f30(v0: Bytes, v1: Bytes) -> Bytes {
    let a57 = v0;
    let a58 = v1;
    append_bytes(a57, a58)
}

pub fn f31(v0: Bytes, v1: (u64, Bytes)) -> R<Option<(u64, Bytes)>> {
    let m60 = f46(v0.clone(), {
        let (h59, _) = v1.clone();
        h59
    });
    match m60 {
        None => {
            Ok(None::<(u64, Bytes)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a62 = {
                    let (h61, _) = v1.clone();
                    h61
                };
                let a63 = 1u64;
                nat_add(a62, a63)?
            }, f30({
                let (_, h64) = v1;
                h64
            }, {
                let a111 = {
                    let v3: u8 = v2;
                    let a109 = {
                        let a85 = {
                            let a73 = {
                                let a67 = {
                                    let a65 = v3;
                                    let a66 = 128u8;
                                    fixed_u8::bit_and(a65, a66)
                                };
                                let a68 = 128u8;
                                if equal(a67, a68) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a74 = {
                                let a71 = {
                                    let a69 = v3;
                                    let a70 = 64u8;
                                    fixed_u8::bit_and(a69, a70)
                                };
                                let a72 = 64u8;
                                if equal(a71, a72) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a73, a74)?
                        };
                        let a86 = {
                            let a83 = {
                                let a77 = {
                                    let a75 = v3;
                                    let a76 = 32u8;
                                    fixed_u8::bit_and(a75, a76)
                                };
                                let a78 = 32u8;
                                if equal(a77, a78) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a84 = {
                                let a81 = {
                                    let a79 = v3;
                                    let a80 = 16u8;
                                    fixed_u8::bit_and(a79, a80)
                                };
                                let a82 = 16u8;
                                if equal(a81, a82) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a83, a84)?
                        };
                        nat_add(a85, a86)?
                    };
                    let a110 = {
                        let a107 = {
                            let a95 = {
                                let a89 = {
                                    let a87 = v3;
                                    let a88 = 8u8;
                                    fixed_u8::bit_and(a87, a88)
                                };
                                let a90 = 8u8;
                                if equal(a89, a90) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a96 = {
                                let a93 = {
                                    let a91 = v3;
                                    let a92 = 4u8;
                                    fixed_u8::bit_and(a91, a92)
                                };
                                let a94 = 4u8;
                                if equal(a93, a94) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a95, a96)?
                        };
                        let a108 = {
                            let a105 = {
                                let a99 = {
                                    let a97 = v3;
                                    let a98 = 2u8;
                                    fixed_u8::bit_and(a97, a98)
                                };
                                let a100 = 2u8;
                                if equal(a99, a100) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a106 = {
                                let a103 = {
                                    let a101 = v3;
                                    let a102 = 1u8;
                                    fixed_u8::bit_and(a101, a102)
                                };
                                let a104 = 1u8;
                                if equal(a103, a104) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a105, a106)?
                        };
                        nat_add(a107, a108)?
                    };
                    nat_add(a109, a110)?
                };
                let a112 = 39u64;
                if nat_eq(a111, a112) {
                    Bytes::lit(&[0x22])
                } else {
                    f47(v0, {
                        let (h113, _) = v1;
                        h113
                    }, 1u64)
                }
            }))))
        }
    }
}

pub fn f32(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f33(v0: Adt6) -> R<Bytes> {
    let m114 = v0;
    match m114 {
        Adt6::C0(v1) => {
            if v1 {
                Ok(Bytes::lit(&[0x74, 0x72, 0x75, 0x65]))
            } else {
                Ok(Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]))
            }
        }
        Adt6::C1(v2, v3) => {
            f48(v2, v3)
        }
        Adt6::C2(v4) => {
            f49(v4)
        }
        Adt6::C3(r115) => {
            let v5 = (*r115).clone();
            Ok(f50(f51(v5)?))
        }
        Adt6::C4(r116) => {
            let v6 = (*r116).clone();
            f52(f53(v6)?)
        }
        Adt6::C5 => {
            Ok(Bytes::lit(&[]))
        }
        Adt6::C6(_, _) => {
            Ok(Bytes::lit(&[]))
        }
        Adt6::C7(_, _, _) => {
            Ok(Bytes::lit(&[]))
        }
    }
}

pub fn f34(v0: Adt2) -> R<Bytes> {
    let m117 = v0;
    match m117 {
        Adt2::C0 => {
            f2(Str::lit("{'k':'z'}"))
        }
        Adt2::C1(r118) => {
            let v1 = (*r118).clone();
            Ok(f30(f30(f2(Str::lit("{'a':"))?, f34(v1)?), f2(Str::lit(",'k':'s'}"))?))
        }
        Adt2::C2(r119, r120) => {
            let v2 = (*r119).clone();
            let v3 = (*r120).clone();
            Ok(f30(f30(f30(f30(f2(Str::lit("{'a':["))?, f34(v2)?), f5(Str::lit(","))), f34(v3)?), f2(Str::lit("],'k':'m'}"))?))
        }
        Adt2::C3(r121, r122) => {
            let v4 = (*r121).clone();
            let v5 = (*r122).clone();
            Ok(f30(f30(f30(f30(f2(Str::lit("{'a':["))?, f34(v4)?), f5(Str::lit(","))), f34(v5)?), f2(Str::lit("],'k':'i'}"))?))
        }
        Adt2::C4(v6) => {
            Ok(f30(f30(f2(Str::lit("{'a':"))?, f12(v6)?), f2(Str::lit(",'k':'p'}"))?))
        }
    }
}

pub fn f35(v0: List<Adt2>) -> R<Bytes> {
    Ok(f1(f17(f54(Fn12::F55, List::<Bytes>::nil(), v0)?)?, f5(Str::lit(","))))
}

pub fn f36(v0: Bytes, v1: Bytes, v2: Adt3, v3: u64, v4: u64) -> R<Bytes> {
    Ok(f30(f30(f30(f30(f30(f30(f30(f30(f2(Str::lit("{'b':'"))?, f56(v2)), f2(Str::lit("','k':'"))?), v0), f2(Str::lit("','n':"))?), f12(v1)?), f30(f2(Str::lit(",'t':"))?, f28(v3)?)), f30(f2(Str::lit(",'v':"))?, f28(v4)?)), f5(Str::lit("}"))))
}

pub fn f37(v0: List<Bytes>, v1: u64) -> R<List<Bytes>> {
    Ok(List::cons(f28(v1)?, v0))
}

pub fn f38(v0: Fn10, p126: List<Bytes>, p127: List<Adt4>) -> R<List<Bytes>> {
    let m125 = (p126, p127);
    {
        let mut m125 = m125;
        loop {
            let step = {
                let (v1, v2) = m125;
                let m123 = v2;
                match m123.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Adt4>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Adt4>), R<List<Bytes>>>(({
                            let c124: Fn10 = v0.clone();
                            c124.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m125 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f39(v0: List<Bytes>, v1: Adt4) -> R<List<Bytes>> {
    Ok(List::cons(f57(v1)?, v0))
}

pub fn f40(v0: u64) -> R<Bytes> {
    f58(f59(), 10u64, v0)
}

pub fn f41(v0: Fn11, p132: u64, p133: Adt7) -> R<(Adt7, bool)> {
    let m131 = (p132, p133);
    {
        let mut m131 = m131;
        loop {
            let step = {
                let (v1, v2) = m131;
                let m128 = v1;
                if m128 == 0 {
                    Err::<(u64, Adt7), R<(Adt7, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m128 - 1;
                    let m130 = {
                        let c129: Fn11 = v0.clone();
                        c129.apply(v2.clone())?
                    };
                    match m130 {
                        None => {
                            Err::<(u64, Adt7), R<(Adt7, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt7), R<(Adt7, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m131 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f42(v0: u64, v1: Bytes, v2: Adt7) -> R<Option<Adt7>> {
    f60(v1, v0, v2)
}

pub fn f43(v0: Bytes, v1: Bytes) -> Bytes {
    let a134 = v0;
    let a135 = v1;
    append_bytes(a134, a135)
}

pub fn f44(v0: Str) -> Bytes {
    let a136 = v0;
    utf8_encode(a136)
}

pub fn f45(v0: List<Bytes>) -> R<Bytes> {
    f61(f62(v0)?)
}

pub fn f46(v0: Bytes, v1: u64) -> Option<u8> {
    let a137 = v0;
    let a138 = v1;
    index_bytes(a137, a138)
}

pub fn f47(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m142 = {
        let a139 = v0;
        let a140 = v1;
        let a141 = v2;
        slice_bytes(a139, a140, a141)
    };
    match m142 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f48(v0: bool, v1: u64) -> R<Bytes> {
    if if v0 {
        let a143 = 0u64;
        let a144 = v1;
        nat_lt(a143, a144)
    } else {
        false
    } {
        let a145 = Bytes::lit(&[0x2d]);
        let a146 = f40(v1)?;
        Ok(append_bytes(a145, a146))
    } else {
        f40(v1)
    }
}

pub fn f49(v0: Bytes) -> R<Bytes> {
    let a152 = {
        let a150 = Bytes::lit(&[0x22]);
        let a151 = {
            let (_, h147) = {
                let (h148, _) = f15(Fn5::F63(v0.clone()), {
                    let a149 = v0;
                    length_bytes(a149)
                }, (0u64, Bytes::lit(&[])))?;
                h148
            };
            h147
        };
        append_bytes(a150, a151)
    };
    let a153 = Bytes::lit(&[0x22]);
    Ok(append_bytes(a152, a153))
}

pub fn f50(v0: List<Bytes>) -> Bytes {
    let a156 = {
        let a154 = Bytes::lit(&[0x5b]);
        let a155 = f64(v0, Bytes::lit(&[0x2c]));
        append_bytes(a154, a155)
    };
    let a157 = Bytes::lit(&[0x5d]);
    append_bytes(a156, a157)
}

pub fn f51(v0: Adt6) -> R<List<Bytes>> {
    let m158 = v0;
    match m158 {
        Adt6::C0(_) => {
            Ok(List::<Bytes>::nil())
        }
        Adt6::C1(_, _) => {
            Ok(List::<Bytes>::nil())
        }
        Adt6::C2(_) => {
            Ok(List::<Bytes>::nil())
        }
        Adt6::C3(_) => {
            Ok(List::<Bytes>::nil())
        }
        Adt6::C4(_) => {
            Ok(List::<Bytes>::nil())
        }
        Adt6::C5 => {
            Ok(List::<Bytes>::nil())
        }
        Adt6::C6(r159, r160) => {
            let v7 = (*r159).clone();
            let v8 = (*r160).clone();
            Ok(List::cons(f33(v7)?, f51(v8)?))
        }
        Adt6::C7(_, _, _) => {
            Ok(List::<Bytes>::nil())
        }
    }
}

pub fn f52(v0: List<(Bytes, Bytes)>) -> R<Bytes> {
    let v1: List<(Bytes, Bytes)> = f65(Fn13::F66, List::<(Bytes, Bytes)>::nil(), f67(v0)?);
    let v2: List<Bytes> = f68(Fn14::F69, List::<Bytes>::nil(), v1)?;
    let a163 = {
        let a161 = Bytes::lit(&[0x7b]);
        let a162 = f64(v2, Bytes::lit(&[0x2c]));
        append_bytes(a161, a162)
    };
    let a164 = Bytes::lit(&[0x7d]);
    Ok(append_bytes(a163, a164))
}

pub fn f53(v0: Adt6) -> R<List<(Bytes, Bytes)>> {
    let m165 = v0;
    match m165 {
        Adt6::C0(_) => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C1(_, _) => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C2(_) => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C3(_) => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C4(_) => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C5 => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C6(_, _) => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Adt6::C7(v9, r166, r167) => {
            let v10 = (*r166).clone();
            let v11 = (*r167).clone();
            Ok(List::cons((v9, f33(v10)?), f53(v11)?))
        }
    }
}

pub fn f54(v0: Fn12, p171: List<Bytes>, p172: List<Adt2>) -> R<List<Bytes>> {
    let m170 = (p171, p172);
    {
        let mut m170 = m170;
        loop {
            let step = {
                let (v1, v2) = m170;
                let m168 = v2;
                match m168.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Adt2>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Adt2>), R<List<Bytes>>>(({
                            let c169: Fn12 = v0.clone();
                            c169.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m170 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f55(v0: List<Bytes>, v1: Adt2) -> R<List<Bytes>> {
    Ok(List::cons(f34(v1)?, v0))
}

pub fn f56(v0: Adt3) -> Bytes {
    let m173 = v0;
    match m173 {
        Adt3::C0 => {
            f5(Str::lit("e"))
        }
        Adt3::C1 => {
            f5(Str::lit("i"))
        }
        Adt3::C2 => {
            f5(Str::lit("s"))
        }
        Adt3::C3 => {
            f5(Str::lit("c"))
        }
    }
}

pub fn f57(v0: Adt4) -> R<Bytes> {
    Ok(f30(f30(f30(f30(f2(Str::lit("{'n':"))?, f12(match v0.clone() {
        Adt4::C0(h174, _) => {
            h174
        }
    })?), f2(Str::lit(",'v':"))?), {
        let m176 = match v0 {
            Adt4::C0(_, h175) => {
                (*h175).clone()
            }
        };
        match m176 {
            Adt5::C0(v1) => {
                f30(f30(f2(Str::lit("{'t':'b','v':"))?, if v1 {
                    f5(Str::lit("true"))
                } else {
                    f5(Str::lit("false"))
                }), f5(Str::lit("}")))
            }
            Adt5::C1(v2) => {
                f30(f30(f2(Str::lit("{'t':'n','v':"))?, f12(v2)?), f5(Str::lit("}")))
            }
            Adt5::C2(v3) => {
                f30(f30(f2(Str::lit("{'t':'i','v':"))?, f12(v3)?), f5(Str::lit("}")))
            }
            Adt5::C3(v4) => {
                f30(f30(f2(Str::lit("{'t':'s','v':"))?, f12(v4)?), f5(Str::lit("}")))
            }
            Adt5::C4(v5) => {
                f30(f30(f2(Str::lit("{'t':'m','v':"))?, f12(v5)?), f5(Str::lit("}")))
            }
        }
    }), f5(Str::lit("}"))))
}

pub fn f58(v0: Bytes, v1: u64, v2: u64) -> R<Bytes> {
    let a177 = v2;
    let a178 = 0u64;
    if nat_eq(a177, a178) {
        Ok(f70(v0, 0u64))
    } else {
        let (_, h179) = {
            let (h180, _) = f15(Fn5::F71(v1, v0), v2, (v2, Bytes::lit(&[])))?;
            h180
        };
        Ok(h179)
    }
}

pub fn f59() -> Bytes {
    Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39])
}

pub fn f60(v0: Bytes, v1: u64, v2: Adt7) -> R<Option<Adt7>> {
    let v3: u64 = match v2.clone() {
        Adt7::C0(h181, _) => {
            h181
        }
    };
    let a182 = v3;
    let a183 = v1;
    if nat_lt(a182, a183) {
        let v4: u64 = f72(v0.clone(), v3)?;
        let a184 = v4;
        let a185 = 32u64;
        if if nat_lt(a184, a185) {
            true
        } else {
            let a186 = v4;
            let a187 = 34u64;
            if nat_eq(a186, a187) {
                true
            } else {
                let a188 = v4;
                let a189 = 92u64;
                if nat_eq(a188, a189) {
                    true
                } else {
                    let a190 = v4;
                    let a191 = 37u64;
                    if nat_eq(a190, a191) {
                        true
                    } else {
                        let a192 = v4;
                        let a193 = 127u64;
                        nat_eq(a192, a193)
                    }
                }
            }
        } {
            Ok(Some(Adt7::C0({
                let a194 = v3;
                let a195 = 1u64;
                nat_add(a194, a195)?
            }, List::cons(f73(v4), match v2 {
                Adt7::C0(_, h196) => {
                    h196
                }
            }))))
        } else {
            let a197 = v4;
            let a198 = 128u64;
            if nat_lt(a197, a198) {
                let v5: u64 = f74(v0.clone(), v1, v3)?;
                Ok(Some(Adt7::C0(v5, List::cons(f47(v0, v3, {
                    let a199 = v5;
                    let a200 = v3;
                    nat_sub(a199, a200)
                }), match v2 {
                    Adt7::C0(_, h201) => {
                        h201
                    }
                }))))
            } else {
                let v6: u64 = f75(v0.clone(), v3)?;
                let v7: u64 = f76(v0.clone(), v3)?;
                Ok(Some(Adt7::C0({
                    let a202 = v3;
                    let a203 = v6;
                    nat_add(a202, a203)?
                }, List::cons(if f77(v7)? {
                    f78(v7)
                } else {
                    f47(v0, v3, v6)
                }, match v2 {
                    Adt7::C0(_, h204) => {
                        h204
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt7>)
    }
}

pub fn f61(v0: List<Bytes>) -> R<Bytes> {
    let m207 = {
        let (h205, _) = f79(Fn15::F80, {
            let a206 = v0.clone();
            length_list(a206)
        }, v0)?;
        h205
    };
    match m207.uncons() {
        None => {
            Ok(Bytes::lit(&[]))
        }
        Some((v1, _)) => {
            Ok(v1)
        }
    }
}

pub fn f62(v0: List<Bytes>) -> R<List<Bytes>> {
    f21(Fn7::F81, List::<Bytes>::nil(), v0)
}

pub fn f63(v0: Bytes, v1: (u64, Bytes)) -> R<Option<(u64, Bytes)>> {
    f82(v0, v1)
}

pub fn f64(v0: List<Bytes>, v1: Bytes) -> Bytes {
    let m208 = f83(Fn16::F84(v1), None::<Bytes>, v0);
    match m208 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f65(v0: Fn13, p212: List<(Bytes, Bytes)>, p213: List<(Bytes, Bytes)>) -> List<(Bytes, Bytes)> {
    let m211 = (p212, p213);
    {
        let mut m211 = m211;
        loop {
            let step = {
                let (v1, v2) = m211;
                let m209 = v2;
                match m209.uncons() {
                    None => {
                        Err::<(List<(Bytes, Bytes)>, List<(Bytes, Bytes)>), List<(Bytes, Bytes)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Bytes)>, List<(Bytes, Bytes)>), List<(Bytes, Bytes)>>(({
                            let c210: Fn13 = v0.clone();
                            c210.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m211 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f66(v0: List<(Bytes, Bytes)>, v1: (Bytes, Bytes)) -> List<(Bytes, Bytes)> {
    f85(v0, v1)
}

pub fn f67(v0: List<(Bytes, Bytes)>) -> R<List<(Bytes, Bytes)>> {
    f86(v0)
}

pub fn f68(v0: Fn14, p217: List<Bytes>, p218: List<(Bytes, Bytes)>) -> R<List<Bytes>> {
    let m216 = (p217, p218);
    {
        let mut m216 = m216;
        loop {
            let step = {
                let (v1, v2) = m216;
                let m214 = v2;
                match m214.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<(Bytes, Bytes)>), R<List<Bytes>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<(Bytes, Bytes)>), R<List<Bytes>>>(({
                            let c215: Fn14 = v0.clone();
                            c215.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m216 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f69(v0: List<Bytes>, v1: (Bytes, Bytes)) -> R<List<Bytes>> {
    Ok(List::cons(f87(v1)?, v0))
}

pub fn f70(v0: Bytes, v1: u64) -> Bytes {
    let m222 = {
        let a219 = v0;
        let a220 = v1;
        let a221 = 1u64;
        slice_bytes(a219, a220, a221)
    };
    match m222 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f71(v0: u64, v1: Bytes, v2: (u64, Bytes)) -> Option<(u64, Bytes)> {
    f88(v1, v0, v2)
}

pub fn f72(v0: Bytes, v1: u64) -> R<u64> {
    let m223 = f46(v0, v1);
    match m223 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a268 = {
                let a244 = {
                    let a232 = {
                        let a226 = {
                            let a224 = v3;
                            let a225 = 128u8;
                            fixed_u8::bit_and(a224, a225)
                        };
                        let a227 = 128u8;
                        if equal(a226, a227) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a233 = {
                        let a230 = {
                            let a228 = v3;
                            let a229 = 64u8;
                            fixed_u8::bit_and(a228, a229)
                        };
                        let a231 = 64u8;
                        if equal(a230, a231) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a232, a233)?
                };
                let a245 = {
                    let a242 = {
                        let a236 = {
                            let a234 = v3;
                            let a235 = 32u8;
                            fixed_u8::bit_and(a234, a235)
                        };
                        let a237 = 32u8;
                        if equal(a236, a237) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a243 = {
                        let a240 = {
                            let a238 = v3;
                            let a239 = 16u8;
                            fixed_u8::bit_and(a238, a239)
                        };
                        let a241 = 16u8;
                        if equal(a240, a241) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a242, a243)?
                };
                nat_add(a244, a245)?
            };
            let a269 = {
                let a266 = {
                    let a254 = {
                        let a248 = {
                            let a246 = v3;
                            let a247 = 8u8;
                            fixed_u8::bit_and(a246, a247)
                        };
                        let a249 = 8u8;
                        if equal(a248, a249) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a255 = {
                        let a252 = {
                            let a250 = v3;
                            let a251 = 4u8;
                            fixed_u8::bit_and(a250, a251)
                        };
                        let a253 = 4u8;
                        if equal(a252, a253) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a254, a255)?
                };
                let a267 = {
                    let a264 = {
                        let a258 = {
                            let a256 = v3;
                            let a257 = 2u8;
                            fixed_u8::bit_and(a256, a257)
                        };
                        let a259 = 2u8;
                        if equal(a258, a259) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a265 = {
                        let a262 = {
                            let a260 = v3;
                            let a261 = 1u8;
                            fixed_u8::bit_and(a260, a261)
                        };
                        let a263 = 1u8;
                        if equal(a262, a263) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a264, a265)?
                };
                nat_add(a266, a267)?
            };
            nat_add(a268, a269)
        }
    }
}

pub fn f73(v0: u64) -> Bytes {
    let a270 = v0;
    let a271 = 34u64;
    if nat_eq(a270, a271) {
        f44(Str::lit("\\\""))
    } else {
        let a272 = v0;
        let a273 = 92u64;
        if nat_eq(a272, a273) {
            f44(Str::lit("\\\\"))
        } else {
            let a274 = v0;
            let a275 = 8u64;
            if nat_eq(a274, a275) {
                f44(Str::lit("\\b"))
            } else {
                let a276 = v0;
                let a277 = 12u64;
                if nat_eq(a276, a277) {
                    f44(Str::lit("\\f"))
                } else {
                    let a278 = v0;
                    let a279 = 10u64;
                    if nat_eq(a278, a279) {
                        f44(Str::lit("\\n"))
                    } else {
                        let a280 = v0;
                        let a281 = 13u64;
                        if nat_eq(a280, a281) {
                            f44(Str::lit("\\r"))
                        } else {
                            let a282 = v0;
                            let a283 = 9u64;
                            if nat_eq(a282, a283) {
                                f44(Str::lit("\\t"))
                            } else {
                                f43(f44(Str::lit("\\u00")), f89(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f74(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h284, _) = f90(Fn17::F91(v1, v0), {
        let a285 = v1;
        let a286 = v2;
        nat_sub(a285, a286)
    }, v2)?;
    Ok(h284)
}

pub fn f75(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f72(v0, v1)?;
    let a287 = v2;
    let a288 = 128u64;
    if nat_lt(a287, a288) {
        Ok(1u64)
    } else {
        let a289 = v2;
        let a290 = 224u64;
        if nat_lt(a289, a290) {
            Ok(2u64)
        } else {
            let a291 = v2;
            let a292 = 240u64;
            if nat_lt(a291, a292) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f76(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f72(v0.clone(), v1)?;
    let v3: u64 = {
        let a295 = f72(v0.clone(), {
            let a293 = v1;
            let a294 = 1u64;
            nat_add(a293, a294)?
        })?;
        let a296 = 128u64;
        nat_sub(a295, a296)
    };
    let v4: u64 = {
        let a299 = f72(v0.clone(), {
            let a297 = v1;
            let a298 = 2u64;
            nat_add(a297, a298)?
        })?;
        let a300 = 128u64;
        nat_sub(a299, a300)
    };
    let a301 = v2;
    let a302 = 128u64;
    if nat_lt(a301, a302) {
        Ok(v2)
    } else {
        let a303 = v2;
        let a304 = 224u64;
        if nat_lt(a303, a304) {
            let a309 = {
                let a307 = {
                    let a305 = v2;
                    let a306 = 192u64;
                    nat_sub(a305, a306)
                };
                let a308 = 64u64;
                nat_mul(a307, a308)?
            };
            let a310 = v3;
            nat_add(a309, a310)
        } else {
            let a311 = v2;
            let a312 = 240u64;
            if nat_lt(a311, a312) {
                let a321 = {
                    let a315 = {
                        let a313 = v2;
                        let a314 = 224u64;
                        nat_sub(a313, a314)
                    };
                    let a316 = 4096u64;
                    nat_mul(a315, a316)?
                };
                let a322 = {
                    let a319 = {
                        let a317 = v3;
                        let a318 = 64u64;
                        nat_mul(a317, a318)?
                    };
                    let a320 = v4;
                    nat_add(a319, a320)?
                };
                nat_add(a321, a322)
            } else {
                let a339 = {
                    let a325 = {
                        let a323 = v2;
                        let a324 = 240u64;
                        nat_sub(a323, a324)
                    };
                    let a326 = 262144u64;
                    nat_mul(a325, a326)?
                };
                let a340 = {
                    let a337 = {
                        let a327 = v3;
                        let a328 = 4096u64;
                        nat_mul(a327, a328)?
                    };
                    let a338 = {
                        let a335 = {
                            let a329 = v4;
                            let a330 = 64u64;
                            nat_mul(a329, a330)?
                        };
                        let a336 = {
                            let a333 = f72(v0, {
                                let a331 = v1;
                                let a332 = 3u64;
                                nat_add(a331, a332)?
                            })?;
                            let a334 = 128u64;
                            nat_sub(a333, a334)
                        };
                        nat_add(a335, a336)?
                    };
                    nat_add(a337, a338)?
                };
                nat_add(a339, a340)
            }
        }
    }
}

pub fn f77(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a342 = {
            let a341 = f92();
            length_bytes(a341)
        };
        let a343 = 6u64;
        let a344 = 0u64;
        nat_quot(a342, a343, a344)
    };
    let v2: u64 = {
        let m347 = {
            let (h346, _) = f93(Fn18::F94(v0), 32u64, Adt8::C0(0u64, v1))?;
            h346
        };
        match m347 {
            Adt8::C0(h345, _) => {
                h345
            }
        }
    };
    let a348 = v2;
    let a349 = v1;
    if nat_lt(a348, a349) {
        let a350 = f95(v2, 0u64)?;
        let a351 = v0;
        Ok(nat_le(a350, a351))
    } else {
        Ok(false)
    }
}

pub fn f78(v0: u64) -> Bytes {
    let a352 = v0;
    let a353 = 65536u64;
    if nat_lt(a352, a353) {
        f43(f44(Str::lit("\\u")), f96(v0))
    } else {
        f43(f44(Str::lit("\\U")), f43(f96({
            let a354 = v0;
            let a355 = 65536u64;
            let a356 = 0u64;
            nat_quot(a354, a355, a356)
        }), f96(v0)))
    }
}

pub fn f79(v0: Fn15, p361: u64, p362: List<Bytes>) -> R<(List<Bytes>, bool)> {
    let m360 = (p361, p362);
    {
        let mut m360 = m360;
        loop {
            let step = {
                let (v1, v2) = m360;
                let m357 = v1;
                if m357 == 0 {
                    Err::<(u64, List<Bytes>), R<(List<Bytes>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m357 - 1;
                    let m359 = {
                        let c358: Fn15 = v0.clone();
                        c358.apply(v2.clone())?
                    };
                    match m359 {
                        None => {
                            Err::<(u64, List<Bytes>), R<(List<Bytes>, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<Bytes>), R<(List<Bytes>, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m360 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f80(v0: List<Bytes>) -> R<Option<List<Bytes>>> {
    f97(v0)
}

pub fn f81(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f82(v0: Bytes, v1: (u64, Bytes)) -> R<Option<(u64, Bytes)>> {
    let m366 = {
        let a364 = v0.clone();
        let a365 = {
            let (h363, _) = v1.clone();
            h363
        };
        index_bytes(a364, a365)
    };
    match m366 {
        None => {
            Ok(None::<(u64, Bytes)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a368 = {
                    let (h367, _) = v1.clone();
                    h367
                };
                let a369 = 1u64;
                nat_add(a368, a369)?
            }, {
                let a372 = {
                    let (_, h370) = v1;
                    h370
                };
                let a373 = f98(v0, {
                    let (h371, _) = v1;
                    h371
                }, v2)?;
                append_bytes(a372, a373)
            })))
        }
    }
}

pub fn f83(v0: Fn16, p377: Option<Bytes>, p378: List<Bytes>) -> Option<Bytes> {
    let m376 = (p377, p378);
    {
        let mut m376 = m376;
        loop {
            let step = {
                let (v1, v2) = m376;
                let m374 = v2;
                match m374.uncons() {
                    None => {
                        Err::<(Option<Bytes>, List<Bytes>), Option<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Option<Bytes>, List<Bytes>), Option<Bytes>>(({
                            let c375: Fn16 = v0.clone();
                            c375.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m376 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f84(v0: Bytes, v1: Option<Bytes>, v2: Bytes) -> Option<Bytes> {
    let m379 = v1;
    match m379 {
        None => {
            Some(v2)
        }
        Some(v3) => {
            Some({
                let a382 = {
                    let a380 = v3;
                    let a381 = v0;
                    append_bytes(a380, a381)
                };
                let a383 = v2;
                append_bytes(a382, a383)
            })
        }
    }
}

pub fn f85(v0: List<(Bytes, Bytes)>, v1: (Bytes, Bytes)) -> List<(Bytes, Bytes)> {
    let m384 = v0.clone();
    match m384.uncons() {
        None => {
            List::cons(v1, v0)
        }
        Some((v2, v3)) => {
            let a387 = {
                let (h385, _) = v2;
                h385
            };
            let a388 = {
                let (h386, _) = v1.clone();
                h386
            };
            if equal(a387, a388) {
                List::cons(v1, v3)
            } else {
                List::cons(v1, v0)
            }
        }
    }
}

pub fn f86(v0: List<(Bytes, Bytes)>) -> R<List<(Bytes, Bytes)>> {
    let v1: List<List<(Bytes, Bytes)>> = f99(f100(Fn19::F101, List::<List<(Bytes, Bytes)>>::nil(), v0.clone()));
    let m393 = {
        let (h389, _) = f102(Fn20::F103, {
            let a391 = {
                let a390 = v0;
                length_list(a390)
            };
            let a392 = 1u64;
            nat_add(a391, a392)?
        }, v1)?;
        h389
    };
    match m393.uncons() {
        None => {
            Ok(List::<(Bytes, Bytes)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f87(v0: (Bytes, Bytes)) -> R<Bytes> {
    let a398 = {
        let a395 = f49({
            let (h394, _) = v0;
            h394
        })?;
        let a396 = Bytes::lit(&[0x3a]);
        append_bytes(a395, a396)
    };
    let a399 = {
        let (_, h397) = v0;
        h397
    };
    Ok(append_bytes(a398, a399))
}

pub fn f88(v0: Bytes, v1: u64, v2: (u64, Bytes)) -> Option<(u64, Bytes)> {
    let v3: u64 = {
        let (h400, _) = v2;
        h400
    };
    let a401 = v3;
    let a402 = 0u64;
    if nat_eq(a401, a402) {
        None::<(u64, Bytes)>
    } else {
        Some(({
            let a403 = v3;
            let a404 = v1;
            let a405 = 0u64;
            nat_quot(a403, a404, a405)
        }, {
            let a410 = f70(v0, {
                let a406 = v3;
                let a407 = v1;
                let a408 = 0u64;
                nat_rem(a406, a407, a408)
            });
            let a411 = {
                let (_, h409) = v2;
                h409
            };
            append_bytes(a410, a411)
        }))
    }
}

pub fn f89(v0: u64) -> Bytes {
    f43(f104(v0, 16u64), f105(v0))
}

pub fn f90(v0: Fn17, p416: u64, p417: u64) -> R<(u64, bool)> {
    let m415 = (p416, p417);
    {
        let mut m415 = m415;
        loop {
            let step = {
                let (v1, v2) = m415;
                let m412 = v1;
                if m412 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m412 - 1;
                    let m414 = {
                        let c413: Fn17 = v0.clone();
                        c413.apply(v2)?
                    };
                    match m414 {
                        None => {
                            Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, u64), R<(u64, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m415 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f91(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f106(v1, v0, v2)
}

pub fn f92() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f93(v0: Fn18, p422: u64, p423: Adt8) -> R<(Adt8, bool)> {
    let m421 = (p422, p423);
    {
        let mut m421 = m421;
        loop {
            let step = {
                let (v1, v2) = m421;
                let m418 = v1;
                if m418 == 0 {
                    Err::<(u64, Adt8), R<(Adt8, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m418 - 1;
                    let m420 = {
                        let c419: Fn18 = v0.clone();
                        c419.apply(v2.clone())?
                    };
                    match m420 {
                        None => {
                            Err::<(u64, Adt8), R<(Adt8, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt8), R<(Adt8, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m421 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f94(v0: u64, v1: Adt8) -> R<Option<Adt8>> {
    f107(v0, v1)
}

pub fn f95(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a426 = {
            let a424 = v0;
            let a425 = 6u64;
            nat_mul(a424, a425)?
        };
        let a427 = v1;
        nat_add(a426, a427)?
    };
    let a438 = {
        let a428 = f72(f92(), v2)?;
        let a429 = 65536u64;
        nat_mul(a428, a429)?
    };
    let a439 = {
        let a436 = {
            let a432 = f72(f92(), {
                let a430 = v2;
                let a431 = 1u64;
                nat_add(a430, a431)?
            })?;
            let a433 = 256u64;
            nat_mul(a432, a433)?
        };
        let a437 = f72(f92(), {
            let a434 = v2;
            let a435 = 2u64;
            nat_add(a434, a435)?
        })?;
        nat_add(a436, a437)?
    };
    nat_add(a438, a439)
}

pub fn f96(v0: u64) -> Bytes {
    f43(f43(f104(v0, 4096u64), f104(v0, 256u64)), f43(f104(v0, 16u64), f105(v0)))
}

pub fn f97(v0: List<Bytes>) -> R<Option<List<Bytes>>> {
    let m440 = v0.clone();
    match m440.uncons() {
        None => {
            Ok(None::<List<Bytes>>)
        }
        Some((_, v2)) => {
            let m441 = v2;
            match m441.uncons() {
                None => {
                    Ok(None::<List<Bytes>>)
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f108(Fn21::F109, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m443 = {
                        let (h442, _) = v5;
                        h442
                    };
                    match m443 {
                        None => {
                            Ok(Some(f62({
                                let (_, h445) = v5;
                                h445
                            })?))
                        }
                        Some(v6) => {
                            Ok(Some(f62(List::cons(v6, {
                                let (_, h444) = v5;
                                h444
                            }))?))
                        }
                    }
                }
            }
        }
    }
}

pub fn f98(v0: Bytes, v1: u64, v2: u8) -> R<Bytes> {
    let v4: u64 = {
        let v3: u8 = v2;
        let a490 = {
            let a466 = {
                let a454 = {
                    let a448 = {
                        let a446 = v3;
                        let a447 = 128u8;
                        fixed_u8::bit_and(a446, a447)
                    };
                    let a449 = 128u8;
                    if equal(a448, a449) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a455 = {
                    let a452 = {
                        let a450 = v3;
                        let a451 = 64u8;
                        fixed_u8::bit_and(a450, a451)
                    };
                    let a453 = 64u8;
                    if equal(a452, a453) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a454, a455)?
            };
            let a467 = {
                let a464 = {
                    let a458 = {
                        let a456 = v3;
                        let a457 = 32u8;
                        fixed_u8::bit_and(a456, a457)
                    };
                    let a459 = 32u8;
                    if equal(a458, a459) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a465 = {
                    let a462 = {
                        let a460 = v3;
                        let a461 = 16u8;
                        fixed_u8::bit_and(a460, a461)
                    };
                    let a463 = 16u8;
                    if equal(a462, a463) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a464, a465)?
            };
            nat_add(a466, a467)?
        };
        let a491 = {
            let a488 = {
                let a476 = {
                    let a470 = {
                        let a468 = v3;
                        let a469 = 8u8;
                        fixed_u8::bit_and(a468, a469)
                    };
                    let a471 = 8u8;
                    if equal(a470, a471) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a477 = {
                    let a474 = {
                        let a472 = v3;
                        let a473 = 4u8;
                        fixed_u8::bit_and(a472, a473)
                    };
                    let a475 = 4u8;
                    if equal(a474, a475) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a476, a477)?
            };
            let a489 = {
                let a486 = {
                    let a480 = {
                        let a478 = v3;
                        let a479 = 2u8;
                        fixed_u8::bit_and(a478, a479)
                    };
                    let a481 = 2u8;
                    if equal(a480, a481) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a487 = {
                    let a484 = {
                        let a482 = v3;
                        let a483 = 1u8;
                        fixed_u8::bit_and(a482, a483)
                    };
                    let a485 = 1u8;
                    if equal(a484, a485) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a486, a487)?
            };
            nat_add(a488, a489)?
        };
        nat_add(a490, a491)?
    };
    let a492 = v4;
    let a493 = 34u64;
    if nat_eq(a492, a493) {
        Ok(Bytes::lit(&[0x5c, 0x22]))
    } else {
        let a494 = v4;
        let a495 = 92u64;
        if nat_eq(a494, a495) {
            Ok(Bytes::lit(&[0x5c, 0x5c]))
        } else {
            let a496 = v4;
            let a497 = 8u64;
            if nat_eq(a496, a497) {
                Ok(Bytes::lit(&[0x5c, 0x62]))
            } else {
                let a498 = v4;
                let a499 = 12u64;
                if nat_eq(a498, a499) {
                    Ok(Bytes::lit(&[0x5c, 0x66]))
                } else {
                    let a500 = v4;
                    let a501 = 10u64;
                    if nat_eq(a500, a501) {
                        Ok(Bytes::lit(&[0x5c, 0x6e]))
                    } else {
                        let a502 = v4;
                        let a503 = 13u64;
                        if nat_eq(a502, a503) {
                            Ok(Bytes::lit(&[0x5c, 0x72]))
                        } else {
                            let a504 = v4;
                            let a505 = 9u64;
                            if nat_eq(a504, a505) {
                                Ok(Bytes::lit(&[0x5c, 0x74]))
                            } else {
                                let a506 = v4;
                                let a507 = 32u64;
                                if nat_lt(a506, a507) {
                                    let a508 = Bytes::lit(&[0x5c, 0x75, 0x30, 0x30]);
                                    let a509 = f110(v2)?;
                                    Ok(append_bytes(a508, a509))
                                } else {
                                    Ok(f47(v0, v1, 1u64))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f99(v0: List<List<(Bytes, Bytes)>>) -> List<List<(Bytes, Bytes)>> {
    f111(Fn22::F112, List::<List<(Bytes, Bytes)>>::nil(), v0)
}

pub fn f100(v0: Fn19, p513: List<List<(Bytes, Bytes)>>, p514: List<(Bytes, Bytes)>) -> List<List<(Bytes, Bytes)>> {
    let m512 = (p513, p514);
    {
        let mut m512 = m512;
        loop {
            let step = {
                let (v1, v2) = m512;
                let m510 = v2;
                match m510.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Bytes)>>, List<(Bytes, Bytes)>), List<List<(Bytes, Bytes)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Bytes)>>, List<(Bytes, Bytes)>), List<List<(Bytes, Bytes)>>>(({
                            let c511: Fn19 = v0.clone();
                            c511.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m512 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f101(v0: List<List<(Bytes, Bytes)>>, v1: (Bytes, Bytes)) -> List<List<(Bytes, Bytes)>> {
    List::cons(List::cons(v1, List::<(Bytes, Bytes)>::nil()), v0)
}

pub fn f102(v0: Fn20, p519: u64, p520: List<List<(Bytes, Bytes)>>) -> R<(List<List<(Bytes, Bytes)>>, bool)> {
    let m518 = (p519, p520);
    {
        let mut m518 = m518;
        loop {
            let step = {
                let (v1, v2) = m518;
                let m515 = v1;
                if m515 == 0 {
                    Err::<(u64, List<List<(Bytes, Bytes)>>), R<(List<List<(Bytes, Bytes)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m515 - 1;
                    let m517 = {
                        let c516: Fn20 = v0.clone();
                        c516.apply(v2.clone())?
                    };
                    match m517 {
                        None => {
                            Err::<(u64, List<List<(Bytes, Bytes)>>), R<(List<List<(Bytes, Bytes)>>, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<List<(Bytes, Bytes)>>), R<(List<List<(Bytes, Bytes)>>, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m518 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f103(v0: List<List<(Bytes, Bytes)>>) -> R<Option<List<List<(Bytes, Bytes)>>>> {
    f113(v0)
}

pub fn f104(v0: u64, v1: u64) -> Bytes {
    f105({
        let a521 = v0;
        let a522 = v1;
        let a523 = 0u64;
        nat_quot(a521, a522, a523)
    })
}

pub fn f105(v0: u64) -> Bytes {
    f47(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a524 = v0;
        let a525 = 16u64;
        let a526 = 0u64;
        nat_rem(a524, a525, a526)
    }, 1u64)
}

pub fn f106(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a527 = v2;
    let a528 = v1;
    if nat_lt(a527, a528) {
        if f114(f72(v0, v2)?) {
            Ok(Some({
                let a529 = v2;
                let a530 = 1u64;
                nat_add(a529, a530)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f107(v0: u64, v1: Adt8) -> R<Option<Adt8>> {
    let v2: u64 = match v1.clone() {
        Adt8::C0(h531, _) => {
            h531
        }
    };
    let v3: u64 = match v1 {
        Adt8::C0(_, h532) => {
            h532
        }
    };
    let a533 = v2;
    let a534 = v3;
    if nat_lt(a533, a534) {
        let v4: u64 = {
            let a537 = {
                let a535 = v2;
                let a536 = v3;
                nat_add(a535, a536)?
            };
            let a538 = 2u64;
            let a539 = 0u64;
            nat_quot(a537, a538, a539)
        };
        let a540 = f95(v4, 3u64)?;
        let a541 = v0;
        if nat_lt(a540, a541) {
            Ok(Some(Adt8::C0({
                let a542 = v4;
                let a543 = 1u64;
                nat_add(a542, a543)?
            }, v3)))
        } else {
            Ok(Some(Adt8::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt8>)
    }
}

pub fn f108(v0: Fn21, p547: (Option<Bytes>, List<Bytes>), p548: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m546 = (p547, p548);
    {
        let mut m546 = m546;
        loop {
            let step = {
                let (v1, v2) = m546;
                let m544 = v2;
                match m544.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c545: Fn21 = v0.clone();
                            c545.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m546 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f109(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f115(v0, v1)
}

pub fn f110(v0: u8) -> R<Bytes> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a593 = {
            let a569 = {
                let a557 = {
                    let a551 = {
                        let a549 = v1;
                        let a550 = 128u8;
                        fixed_u8::bit_and(a549, a550)
                    };
                    let a552 = 128u8;
                    if equal(a551, a552) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a558 = {
                    let a555 = {
                        let a553 = v1;
                        let a554 = 64u8;
                        fixed_u8::bit_and(a553, a554)
                    };
                    let a556 = 64u8;
                    if equal(a555, a556) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a557, a558)?
            };
            let a570 = {
                let a567 = {
                    let a561 = {
                        let a559 = v1;
                        let a560 = 32u8;
                        fixed_u8::bit_and(a559, a560)
                    };
                    let a562 = 32u8;
                    if equal(a561, a562) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a568 = {
                    let a565 = {
                        let a563 = v1;
                        let a564 = 16u8;
                        fixed_u8::bit_and(a563, a564)
                    };
                    let a566 = 16u8;
                    if equal(a565, a566) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a567, a568)?
            };
            nat_add(a569, a570)?
        };
        let a594 = {
            let a591 = {
                let a579 = {
                    let a573 = {
                        let a571 = v1;
                        let a572 = 8u8;
                        fixed_u8::bit_and(a571, a572)
                    };
                    let a574 = 8u8;
                    if equal(a573, a574) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a580 = {
                    let a577 = {
                        let a575 = v1;
                        let a576 = 4u8;
                        fixed_u8::bit_and(a575, a576)
                    };
                    let a578 = 4u8;
                    if equal(a577, a578) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a579, a580)?
            };
            let a592 = {
                let a589 = {
                    let a583 = {
                        let a581 = v1;
                        let a582 = 2u8;
                        fixed_u8::bit_and(a581, a582)
                    };
                    let a584 = 2u8;
                    if equal(a583, a584) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a590 = {
                    let a587 = {
                        let a585 = v1;
                        let a586 = 1u8;
                        fixed_u8::bit_and(a585, a586)
                    };
                    let a588 = 1u8;
                    if equal(a587, a588) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a589, a590)?
            };
            nat_add(a591, a592)?
        };
        nat_add(a593, a594)?
    };
    let a601 = f70(f116(), {
        let a595 = v2;
        let a596 = 16u64;
        let a597 = 0u64;
        nat_quot(a595, a596, a597)
    });
    let a602 = f70(f116(), {
        let a598 = v2;
        let a599 = 16u64;
        let a600 = 0u64;
        nat_rem(a598, a599, a600)
    });
    Ok(append_bytes(a601, a602))
}

pub fn f111(v0: Fn22, p606: List<List<(Bytes, Bytes)>>, p607: List<List<(Bytes, Bytes)>>) -> List<List<(Bytes, Bytes)>> {
    let m605 = (p606, p607);
    {
        let mut m605 = m605;
        loop {
            let step = {
                let (v1, v2) = m605;
                let m603 = v2;
                match m603.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>), List<List<(Bytes, Bytes)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>), List<List<(Bytes, Bytes)>>>(({
                            let c604: Fn22 = v0.clone();
                            c604.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m605 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f112(v0: List<List<(Bytes, Bytes)>>, v1: List<(Bytes, Bytes)>) -> List<List<(Bytes, Bytes)>> {
    List::cons(v1, v0)
}

pub fn f113(v0: List<List<(Bytes, Bytes)>>) -> R<Option<List<List<(Bytes, Bytes)>>>> {
    let a609 = {
        let a608 = v0.clone();
        length_list(a608)
    };
    let a610 = 1u64;
    if nat_le(a609, a610) {
        Ok(None::<List<List<(Bytes, Bytes)>>>)
    } else {
        Ok(Some(f117(v0)?))
    }
}

pub fn f114(v0: u64) -> bool {
    let a611 = v0;
    let a612 = 32u64;
    if nat_lt(a611, a612) {
        false
    } else {
        let a613 = v0;
        let a614 = 127u64;
        if nat_lt(a613, a614) {
            let a615 = v0;
            let a616 = 34u64;
            if nat_eq(a615, a616) {
                false
            } else {
                let a617 = v0;
                let a618 = 92u64;
                if nat_eq(a617, a618) {
                    false
                } else {
                    let a621 = {
                        let a619 = v0;
                        let a620 = 37u64;
                        nat_eq(a619, a620)
                    };
                    bool_not(a621)
                }
            }
        } else {
            false
        }
    }
}

pub fn f115(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m623 = {
        let (h622, _) = v0;
        h622
    };
    match m623 {
        None => {
            (Some(v1), {
                let (_, h624) = v0;
                h624
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a625 = v2;
                let a626 = v1;
                append_bytes(a625, a626)
            }, {
                let (_, h627) = v0;
                h627
            }))
        }
    }
}

pub fn f116() -> Bytes {
    Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66])
}

pub fn f117(v0: List<List<(Bytes, Bytes)>>) -> R<List<List<(Bytes, Bytes)>>> {
    Ok(f99({
        let (_, h628) = {
            let (h629, _) = f118(Fn23::F119, {
                let a631 = {
                    let a630 = v0.clone();
                    length_list(a630)
                };
                let a632 = 1u64;
                nat_add(a631, a632)?
            }, (v0, List::<List<(Bytes, Bytes)>>::nil()))?;
            h629
        };
        h628
    }))
}

pub fn f118(v0: Fn23, p637: u64, p638: (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)) -> R<((List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>), bool)> {
    let m636 = (p637, p638);
    {
        let mut m636 = m636;
        loop {
            let step = {
                let (v1, v2) = m636;
                let m633 = v1;
                if m633 == 0 {
                    Err::<(u64, (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)), R<((List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m633 - 1;
                    let m635 = {
                        let c634: Fn23 = v0.clone();
                        c634.apply(v2.clone())?
                    };
                    match m635 {
                        None => {
                            Err::<(u64, (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)), R<((List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)), R<((List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m636 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f119(v0: (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)) -> R<Option<(List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)>> {
    f120(v0)
}

pub fn f120(v0: (List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)) -> R<Option<(List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)>> {
    let v1: List<List<(Bytes, Bytes)>> = {
        let (h639, _) = v0;
        h639
    };
    let v2: List<List<(Bytes, Bytes)>> = {
        let (_, h640) = v0;
        h640
    };
    let m641 = v1;
    match m641.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Bytes)>>, List<List<(Bytes, Bytes)>>)>)
        }
        Some((v3, v4)) => {
            let m642 = v4;
            match m642.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Bytes)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f121(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f121(v0: List<(Bytes, Bytes)>, v1: List<(Bytes, Bytes)>) -> R<List<(Bytes, Bytes)>> {
    let v2: u64 = {
        let a647 = {
            let a645 = {
                let a643 = v0.clone();
                length_list(a643)
            };
            let a646 = {
                let a644 = v1.clone();
                length_list(a644)
            };
            nat_add(a645, a646)?
        };
        let a648 = 1u64;
        nat_add(a647, a648)?
    };
    Ok(f122({
        let (_, h649) = {
            let (_, h650) = {
                let (h651, _) = f123(Fn24::F124, v2, (v0, (v1, List::<(Bytes, Bytes)>::nil())));
                h651
            };
            h650
        };
        h649
    }))
}

pub fn f122(v0: List<(Bytes, Bytes)>) -> List<(Bytes, Bytes)> {
    f65(Fn13::F125, List::<(Bytes, Bytes)>::nil(), v0)
}

pub fn f123(v0: Fn24, p656: u64, p657: (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))) -> ((List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>)), bool) {
    let m655 = (p656, p657);
    {
        let mut m655 = m655;
        loop {
            let step = {
                let (v1, v2) = m655;
                let m652 = v1;
                if m652 == 0 {
                    Err::<(u64, (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))), ((List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>)), bool)>((v2, false))
                } else {
                    let v3 = m652 - 1;
                    let m654 = {
                        let c653: Fn24 = v0.clone();
                        c653.apply(v2.clone())
                    };
                    match m654 {
                        None => {
                            Err::<(u64, (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))), ((List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>)), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))), ((List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>)), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m655 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f124(v0: (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))) -> Option<(List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))> {
    f126(v0)
}

pub fn f125(v0: List<(Bytes, Bytes)>, v1: (Bytes, Bytes)) -> List<(Bytes, Bytes)> {
    List::cons(v1, v0)
}

pub fn f126(v0: (List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))) -> Option<(List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))> {
    let v1: List<(Bytes, Bytes)> = {
        let (h658, _) = v0.clone();
        h658
    };
    let v2: List<(Bytes, Bytes)> = {
        let (h659, _) = {
            let (_, h660) = v0.clone();
            h660
        };
        h659
    };
    let v3: List<(Bytes, Bytes)> = {
        let (_, h661) = {
            let (_, h662) = v0;
            h662
        };
        h661
    };
    let m663 = v1.clone();
    match m663.uncons() {
        None => {
            let m664 = v2;
            match m664.uncons() {
                None => {
                    None::<(List<(Bytes, Bytes)>, (List<(Bytes, Bytes)>, List<(Bytes, Bytes)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Bytes)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m665 = v2.clone();
            match m665.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Bytes)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f127({
                        let (h666, _) = v8.clone();
                        h666
                    }, {
                        let (h667, _) = v6.clone();
                        h667
                    }) {
                        Some((v1, (v9, List::cons(v8, v3))))
                    } else {
                        Some((v7, (v2, List::cons(v6, v3))))
                    }
                }
            }
        }
    }
}

pub fn f127(v0: Bytes, v1: Bytes) -> bool {
    let a672 = {
        let a668 = v0;
        let a669 = v1;
        compare_bytes(a668, a669)
    };
    let a673 = {
        let a670 = Bytes::lit(&[]);
        let a671 = Bytes::lit(&[0x01]);
        compare_bytes(a670, a671)
    };
    equal(a672, a673)
}

pub fn run(p0: Adt0) -> R<Bytes> {
    f0(p0)
}
