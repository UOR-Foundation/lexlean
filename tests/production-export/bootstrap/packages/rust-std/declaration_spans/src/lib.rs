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
    C0(u64, Bytes),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(u64, u64, List<(u64, u64)>, Option<Adt0>),
}

#[derive(Clone)]
pub enum Adt2 {
    C0(std::rc::Rc<Adt3>, u64, u64),
}

#[derive(Clone)]
pub enum Adt3 {
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    C10,
    C11(Bytes),
    C12(Bytes),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(u64, List<Adt2>, Option<Adt0>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(u64, List<Bytes>, bool, Option<Adt0>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(u64, u64, u64, List<Adt7>, std::rc::Rc<Adt8>, Option<Adt0>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(List<Adt8>),
    C1(Bytes, u64, List<(Bytes, Adt8)>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(bool),
    C1(bool, u64),
    C2(Bytes),
    C3(std::rc::Rc<Adt8>),
    C4(std::rc::Rc<Adt8>),
    C5,
    C6(std::rc::Rc<Adt8>, std::rc::Rc<Adt8>),
    C7(Bytes, std::rc::Rc<Adt8>, std::rc::Rc<Adt8>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(u64, List<Bytes>),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Fn0 {
    F3(u64, List<Adt2>),
}

impl Fn0 {
    pub fn apply(&self, p0: Adt1) -> R<Option<Adt1>> {
        match self {
            Fn0::F3(k0, k1) => f3(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F8(u64, Bytes),
}

impl Fn1 {
    pub fn apply(&self, p0: Adt4) -> R<Option<Adt4>> {
        match self {
            Fn1::F8(k0, k1) => f8(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F12,
}

impl Fn2 {
    pub fn apply(&self, p0: List<(u64, u64)>, p1: (u64, u64)) -> List<(u64, u64)> {
        match self {
            Fn2::F12 => f12(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F15,
}

impl Fn3 {
    pub fn apply(&self, p0: List<Adt2>, p1: Adt2) -> List<Adt2> {
        match self {
            Fn3::F15 => f15(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F46(u64, Bytes),
}

impl Fn4 {
    pub fn apply(&self, p0: Adt5) -> R<Option<Adt5>> {
        match self {
            Fn4::F46(k0, k1) => f46(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F50(u64, Bytes),
    F74(u64, Bytes),
    F133(Bytes),
    F134(Bytes),
    F138(Bytes),
    F153(Bytes),
    F165(u64, Bytes),
}

impl Fn5 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn5::F50(k0, k1) => f50(*k0, k1.clone(), p0),
            Fn5::F74(k0, k1) => f74(*k0, k1.clone(), p0),
            Fn5::F133(k0) => f133(k0.clone(), p0),
            Fn5::F134(k0) => f134(k0.clone(), p0),
            Fn5::F138(k0) => f138(k0.clone(), p0),
            Fn5::F153(k0) => f153(k0.clone(), p0),
            Fn5::F165(k0, k1) => f165(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F53(u64, List<Adt2>),
}

impl Fn6 {
    pub fn apply(&self, p0: Adt6) -> R<Option<Adt6>> {
        match self {
            Fn6::F53(k0, k1) => f53(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F56,
}

impl Fn7 {
    pub fn apply(&self, p0: List<Bytes>) -> Option<List<Bytes>> {
        match self {
            Fn7::F56 => f56(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F58,
}

impl Fn8 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> List<Bytes> {
        match self {
            Fn8::F58 => f58(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F76,
}

impl Fn9 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn9::F76 => f76(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F112(Bytes),
}

impl Fn10 {
    pub fn apply(&self, p0: bool, p1: (Bytes, Adt8)) -> bool {
        match self {
            Fn10::F112(k0) => f112(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F124,
}

impl Fn11 {
    pub fn apply(&self, p0: Adt8, p1: Adt8) -> Adt8 {
        match self {
            Fn11::F124 => f124(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F126,
}

impl Fn12 {
    pub fn apply(&self, p0: Adt8, p1: (Bytes, Adt8)) -> Adt8 {
        match self {
            Fn12::F126 => f126(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F130,
}

impl Fn13 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt8)>>, p1: (Bytes, Adt8)) -> List<List<(Bytes, Adt8)>> {
        match self {
            Fn13::F130 => f130(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F132,
}

impl Fn14 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt8)>>) -> R<Option<List<List<(Bytes, Adt8)>>>> {
        match self {
            Fn14::F132 => f132(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F137(Bytes),
}

impl Fn15 {
    pub fn apply(&self, p0: (u64, u64)) -> R<Option<(u64, u64)>> {
        match self {
            Fn15::F137(k0) => f137(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F140(u64, Bytes),
}

impl Fn16 {
    pub fn apply(&self, p0: Adt9) -> R<Option<Adt9>> {
        match self {
            Fn16::F140(k0, k1) => f140(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F142,
}

impl Fn17 {
    pub fn apply(&self, p0: List<(Bytes, Adt8)>, p1: (Bytes, Adt8)) -> List<(Bytes, Adt8)> {
        match self {
            Fn17::F142 => f142(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F144,
}

impl Fn18 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt8)>>, p1: List<(Bytes, Adt8)>) -> List<List<(Bytes, Adt8)>> {
        match self {
            Fn18::F144 => f144(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F162,
}

impl Fn19 {
    pub fn apply(&self, p0: (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)) -> R<Option<(List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)>> {
        match self {
            Fn19::F162 => f162(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn20 {
    F168(u64),
}

impl Fn20 {
    pub fn apply(&self, p0: Adt10) -> R<Option<Adt10>> {
        match self {
            Fn20::F168(k0) => f168(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn21 {
    F176,
}

impl Fn21 {
    pub fn apply(&self, p0: (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))) -> Option<(List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))> {
        match self {
            Fn21::F176 => f176(p0),
        }
    }
}

pub fn f0(v0: Bytes) -> R<Result<List<(u64, u64)>, Adt0>> {
    let m1 = f1(v0.clone())?;
    match m1 {
        Ok(v2) => {
            let v3: u64 = {
                let a2 = v0;
                length_bytes(a2)
            };
            let v4: Adt1 = {
                let (h3, _) = f2(Fn0::F3(v3, v2.clone()), {
                    let a7 = {
                        let a5 = {
                            let a4 = v2;
                            length_list(a4)
                        };
                        let a6 = 2u64;
                        nat_mul(a5, a6)?
                    };
                    let a8 = 4u64;
                    nat_add(a7, a8)?
                }, Adt1::C0(0u64, 0u64, List::<(u64, u64)>::nil(), None::<Adt0>))?;
                h3
            };
            let m10 = match v4.clone() {
                Adt1::C0(_, _, _, h9) => {
                    h9
                }
            };
            match m10 {
                None => {
                    let a12 = match v4.clone() {
                        Adt1::C0(_, h11, _, _) => {
                            h11
                        }
                    };
                    let a13 = 8u64;
                    if nat_eq(a12, a13) {
                        Ok(Ok::<List<(u64, u64)>, Adt0>(f4(match v4 {
                            Adt1::C0(_, _, h14, _) => {
                                h14
                            }
                        })))
                    } else {
                        Ok(Err::<List<(u64, u64)>, Adt0>(f5(v3, f6(Str::lit("the reader ran out of steps")))))
                    }
                }
                Some(v5) => {
                    Ok(Err::<List<(u64, u64)>, Adt0>(v5))
                }
            }
        }
        Err(v1) => {
            Ok(Err::<List<(u64, u64)>, Adt0>(v1))
        }
    }
}

pub fn f1(v0: Bytes) -> R<Result<List<Adt2>, Adt0>> {
    let v1: u64 = {
        let a15 = v0.clone();
        length_bytes(a15)
    };
    let v2: Adt4 = {
        let (h16, _) = f7(Fn1::F8(v1, v0), {
            let a17 = v1;
            let a18 = 1u64;
            nat_add(a17, a18)?
        }, Adt4::C0(0u64, List::<Adt2>::nil(), None::<Adt0>))?;
        h16
    };
    let m20 = match v2.clone() {
        Adt4::C0(_, _, h19) => {
            h19
        }
    };
    match m20 {
        None => {
            Ok(Ok::<List<Adt2>, Adt0>(f9(match v2 {
                Adt4::C0(_, h21, _) => {
                    h21
                }
            })))
        }
        Some(v3) => {
            Ok(Err::<List<Adt2>, Adt0>(v3))
        }
    }
}

pub fn f2(v0: Fn0, p26: u64, p27: Adt1) -> R<(Adt1, bool)> {
    let m25 = (p26, p27);
    {
        let mut m25 = m25;
        loop {
            let step = {
                let (v1, v2) = m25;
                let m22 = v1;
                if m22 == 0 {
                    Err::<(u64, Adt1), R<(Adt1, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m22 - 1;
                    let m24 = {
                        let c23: Fn0 = v0.clone();
                        c23.apply(v2.clone())?
                    };
                    match m24 {
                        None => {
                            Err::<(u64, Adt1), R<(Adt1, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt1), R<(Adt1, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m25 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f3(v0: u64, v1: List<Adt2>, v2: Adt1) -> R<Option<Adt1>> {
    f10(v1, v0, v2)
}

pub fn f4(v0: List<(u64, u64)>) -> List<(u64, u64)> {
    f11(Fn2::F12, List::<(u64, u64)>::nil(), v0)
}

pub fn f5(v0: u64, v1: Bytes) -> Adt0 {
    Adt0::C0(v0, v1)
}

pub fn f6(v0: Str) -> Bytes {
    let a28 = v0;
    utf8_encode(a28)
}

pub fn f7(v0: Fn1, p33: u64, p34: Adt4) -> R<(Adt4, bool)> {
    let m32 = (p33, p34);
    {
        let mut m32 = m32;
        loop {
            let step = {
                let (v1, v2) = m32;
                let m29 = v1;
                if m29 == 0 {
                    Err::<(u64, Adt4), R<(Adt4, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m29 - 1;
                    let m31 = {
                        let c30: Fn1 = v0.clone();
                        c30.apply(v2.clone())?
                    };
                    match m31 {
                        None => {
                            Err::<(u64, Adt4), R<(Adt4, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt4), R<(Adt4, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m32 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(v0: u64, v1: Bytes, v2: Adt4) -> R<Option<Adt4>> {
    f13(v1, v0, v2)
}

pub fn f9(v0: List<Adt2>) -> List<Adt2> {
    f14(Fn3::F15, List::<Adt2>::nil(), v0)
}

pub fn f10(v0: List<Adt2>, v1: u64, v2: Adt1) -> R<Option<Adt1>> {
    let a36 = match v2.clone() {
        Adt1::C0(_, h35, _, _) => {
            h35
        }
    };
    let a37 = 8u64;
    if nat_lt(a36, a37) {
        Ok(Some(f16(v0, v1, v2)?))
    } else {
        Ok(None::<Adt1>)
    }
}

pub fn f11(v0: Fn2, p41: List<(u64, u64)>, p42: List<(u64, u64)>) -> List<(u64, u64)> {
    let m40 = (p41, p42);
    {
        let mut m40 = m40;
        loop {
            let step = {
                let (v1, v2) = m40;
                let m38 = v2;
                match m38.uncons() {
                    None => {
                        Err::<(List<(u64, u64)>, List<(u64, u64)>), List<(u64, u64)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(u64, u64)>, List<(u64, u64)>), List<(u64, u64)>>(({
                            let c39: Fn2 = v0.clone();
                            c39.apply(v1, v3)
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

pub fn f12(v0: List<(u64, u64)>, v1: (u64, u64)) -> List<(u64, u64)> {
    List::cons(v1, v0)
}

pub fn f13(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let m44 = match v2.clone() {
        Adt4::C0(_, _, h43) => {
            h43
        }
    };
    match m44 {
        None => {
            let v4: u64 = match v2.clone() {
                Adt4::C0(h45, _, _) => {
                    h45
                }
            };
            let a46 = v4;
            let a47 = v1;
            if nat_lt(a46, a47) {
                let v5: u64 = f17(v0.clone(), v4)?;
                let a48 = 0u64;
                let a49 = v5;
                if nat_lt(a48, a49) {
                    Ok(Some(Adt4::C0({
                        let a50 = v4;
                        let a51 = v5;
                        nat_add(a50, a51)?
                    }, match v2 {
                        Adt4::C0(_, h52, _) => {
                            h52
                        }
                    }, None::<Adt0>)))
                } else {
                    if f18(v0.clone(), v4, 123u8) {
                        Ok(f19(v2, Adt3::C0, {
                            let a53 = v4;
                            let a54 = 1u64;
                            nat_add(a53, a54)?
                        }))
                    } else {
                        if f18(v0.clone(), v4, 125u8) {
                            Ok(f19(v2, Adt3::C1, {
                                let a55 = v4;
                                let a56 = 1u64;
                                nat_add(a55, a56)?
                            }))
                        } else {
                            if f18(v0.clone(), v4, 91u8) {
                                Ok(f19(v2, Adt3::C2, {
                                    let a57 = v4;
                                    let a58 = 1u64;
                                    nat_add(a57, a58)?
                                }))
                            } else {
                                if f18(v0.clone(), v4, 93u8) {
                                    Ok(f19(v2, Adt3::C3, {
                                        let a59 = v4;
                                        let a60 = 1u64;
                                        nat_add(a59, a60)?
                                    }))
                                } else {
                                    if f18(v0.clone(), v4, 40u8) {
                                        Ok(f19(v2, Adt3::C4, {
                                            let a61 = v4;
                                            let a62 = 1u64;
                                            nat_add(a61, a62)?
                                        }))
                                    } else {
                                        if f18(v0.clone(), v4, 41u8) {
                                            Ok(f19(v2, Adt3::C5, {
                                                let a63 = v4;
                                                let a64 = 1u64;
                                                nat_add(a63, a64)?
                                            }))
                                        } else {
                                            if f18(v0.clone(), v4, 44u8) {
                                                Ok(f19(v2, Adt3::C6, {
                                                    let a65 = v4;
                                                    let a66 = 1u64;
                                                    nat_add(a65, a66)?
                                                }))
                                            } else {
                                                if f18(v0.clone(), v4, 59u8) {
                                                    Ok(f19(v2, Adt3::C10, {
                                                        let a67 = v4;
                                                        let a68 = 1u64;
                                                        nat_add(a67, a68)?
                                                    }))
                                                } else {
                                                    if f18(v0.clone(), v4, 58u8) {
                                                        f20(v0, v2)
                                                    } else {
                                                        if f18(v0.clone(), v4, 34u8) {
                                                            f21(v0, v1, v2)
                                                        } else {
                                                            f22(v0, v1, v2)
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                Ok(None::<Adt4>)
            }
        }
        Some(_) => {
            Ok(None::<Adt4>)
        }
    }
}

pub fn f14(v0: Fn3, p72: List<Adt2>, p73: List<Adt2>) -> List<Adt2> {
    let m71 = (p72, p73);
    {
        let mut m71 = m71;
        loop {
            let step = {
                let (v1, v2) = m71;
                let m69 = v2;
                match m69.uncons() {
                    None => {
                        Err::<(List<Adt2>, List<Adt2>), List<Adt2>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt2>, List<Adt2>), List<Adt2>>(({
                            let c70: Fn3 = v0.clone();
                            c70.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m71 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15(v0: List<Adt2>, v1: Adt2) -> List<Adt2> {
    List::cons(v1, v0)
}

pub fn f16(v0: List<Adt2>, v1: u64, v2: Adt1) -> R<Adt1> {
    let v3: u64 = match v2.clone() {
        Adt1::C0(_, h74, _, _) => {
            h74
        }
    };
    let v4: u64 = match v2.clone() {
        Adt1::C0(h75, _, _, _) => {
            h75
        }
    };
    let a76 = v3;
    let a77 = 0u64;
    if nat_eq(a76, a77) {
        let a78 = f23(v0.clone(), v4);
        let a79 = 0u64;
        if nat_eq(a78, a79) {
            Ok(f24(v2, {
                let a80 = v4;
                let a81 = 1u64;
                nat_add(a80, a81)?
            }, 1u64))
        } else {
            Ok(f25(v2, f26(v0, v1, v4), f6(Str::lit("expected `{`"))))
        }
    } else {
        let a82 = v3;
        let a83 = 1u64;
        if nat_eq(a82, a83) {
            f27(v0, v1, v2)
        } else {
            let a84 = v3;
            let a85 = 2u64;
            if nat_eq(a84, a85) {
                let a86 = f23(v0.clone(), v4);
                let a87 = 3u64;
                if nat_eq(a86, a87) {
                    Ok(f24(v2, v4, 3u64))
                } else {
                    f28(v0, v1, v2, 2u64, true)
                }
            } else {
                let a88 = v3;
                let a89 = 3u64;
                if nat_eq(a88, a89) {
                    let a90 = f23(v0.clone(), v4);
                    let a91 = 3u64;
                    if nat_eq(a90, a91) {
                        Ok(f24(v2, {
                            let a92 = v4;
                            let a93 = 1u64;
                            nat_add(a92, a93)?
                        }, 4u64))
                    } else {
                        Ok(f25(v2, f26(v0, v1, v4), f6(Str::lit("expected `,` or `]`"))))
                    }
                } else {
                    let a94 = v3;
                    let a95 = 4u64;
                    if nat_eq(a94, a95) {
                        let a96 = f23(v0, v4);
                        let a97 = 6u64;
                        if nat_eq(a96, a97) {
                            Ok(f24(v2, {
                                let a98 = v4;
                                let a99 = 1u64;
                                nat_add(a98, a99)?
                            }, 1u64))
                        } else {
                            Ok(f24(v2, v4, 5u64))
                        }
                    } else {
                        f29(v0, v1, v2)
                    }
                }
            }
        }
    }
}

pub fn f17(v0: Bytes, v1: u64) -> R<u64> {
    if if f30(v0.clone(), v1, 9u8, 13u8) {
        true
    } else {
        f31(v0.clone(), v1, 32u8)
    } {
        Ok(1u64)
    } else {
        if f31(v0.clone(), v1, 194u8) {
            if if f31(v0.clone(), {
                let a100 = v1;
                let a101 = 1u64;
                nat_add(a100, a101)?
            }, 133u8) {
                true
            } else {
                f31(v0, {
                    let a102 = v1;
                    let a103 = 1u64;
                    nat_add(a102, a103)?
                }, 160u8)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            if f31(v0.clone(), v1, 225u8) {
                if if f31(v0.clone(), {
                    let a104 = v1;
                    let a105 = 1u64;
                    nat_add(a104, a105)?
                }, 154u8) {
                    f31(v0, {
                        let a106 = v1;
                        let a107 = 2u64;
                        nat_add(a106, a107)?
                    }, 128u8)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                if f31(v0.clone(), v1, 226u8) {
                    if f31(v0.clone(), {
                        let a108 = v1;
                        let a109 = 1u64;
                        nat_add(a108, a109)?
                    }, 128u8) {
                        if if f30(v0.clone(), {
                            let a110 = v1;
                            let a111 = 2u64;
                            nat_add(a110, a111)?
                        }, 128u8, 138u8) {
                            true
                        } else {
                            if f31(v0.clone(), {
                                let a112 = v1;
                                let a113 = 2u64;
                                nat_add(a112, a113)?
                            }, 168u8) {
                                true
                            } else {
                                if f31(v0.clone(), {
                                    let a114 = v1;
                                    let a115 = 2u64;
                                    nat_add(a114, a115)?
                                }, 169u8) {
                                    true
                                } else {
                                    f31(v0, {
                                        let a116 = v1;
                                        let a117 = 2u64;
                                        nat_add(a116, a117)?
                                    }, 175u8)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        if if f31(v0.clone(), {
                            let a118 = v1;
                            let a119 = 1u64;
                            nat_add(a118, a119)?
                        }, 129u8) {
                            f31(v0, {
                                let a120 = v1;
                                let a121 = 2u64;
                                nat_add(a120, a121)?
                            }, 159u8)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    }
                } else {
                    if f31(v0.clone(), v1, 227u8) {
                        if if f31(v0.clone(), {
                            let a122 = v1;
                            let a123 = 1u64;
                            nat_add(a122, a123)?
                        }, 128u8) {
                            f31(v0, {
                                let a124 = v1;
                                let a125 = 2u64;
                                nat_add(a124, a125)?
                            }, 128u8)
                        } else {
                            false
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        Ok(0u64)
                    }
                }
            }
        }
    }
}

pub fn f18(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m126 = f32(v0, v1);
    match m126 {
        None => {
            false
        }
        Some(v3) => {
            let a127 = v3;
            let a128 = v2;
            equal(a127, a128)
        }
    }
}

pub fn f19(v0: Adt4, v1: Adt3, v2: u64) -> Option<Adt4> {
    Some(Adt4::C0(v2, List::cons(Adt2::C0(std::rc::Rc::new(v1), match v0.clone() {
        Adt4::C0(h129, _, _) => {
            h129
        }
    }, v2), match v0 {
        Adt4::C0(_, h130, _) => {
            h130
        }
    }), None::<Adt0>))
}

pub fn f20(v0: Bytes, v1: Adt4) -> R<Option<Adt4>> {
    let v2: u64 = match v1.clone() {
        Adt4::C0(h131, _, _) => {
            h131
        }
    };
    if f18(v0.clone(), {
        let a132 = v2;
        let a133 = 1u64;
        nat_add(a132, a133)?
    }, 61u8) {
        Ok(f19(v1, Adt3::C8, {
            let a134 = v2;
            let a135 = 2u64;
            nat_add(a134, a135)?
        }))
    } else {
        if f18(v0, {
            let a136 = v2;
            let a137 = 1u64;
            nat_add(a136, a137)?
        }, 58u8) {
            Ok(f19(v1, Adt3::C9, {
                let a138 = v2;
                let a139 = 2u64;
                nat_add(a138, a139)?
            }))
        } else {
            Ok(f19(v1, Adt3::C7, {
                let a140 = v2;
                let a141 = 1u64;
                nat_add(a140, a141)?
            }))
        }
    }
}

pub fn f21(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let v3: u64 = match v2.clone() {
        Adt4::C0(h142, _, _) => {
            h142
        }
    };
    let v4: Adt5 = f33(v0, v1, v3)?;
    let m144 = match v4.clone() {
        Adt5::C0(_, _, _, h143) => {
            h143
        }
    };
    match m144 {
        None => {
            if match v4.clone() {
                Adt5::C0(_, _, h146, _) => {
                    h146
                }
            } {
                Ok(f19(v2, Adt3::C11(f34(match v4.clone() {
                    Adt5::C0(_, h147, _, _) => {
                        h147
                    }
                })), match v4 {
                    Adt5::C0(h148, _, _, _) => {
                        h148
                    }
                }))
            } else {
                Ok(Some(Adt4::C0(v3, match v2 {
                    Adt4::C0(_, h149, _) => {
                        h149
                    }
                }, Some(f35(v3, f36(Str::lit("unterminated string")))))))
            }
        }
        Some(v5) => {
            Ok(Some(Adt4::C0(v3, match v2 {
                Adt4::C0(_, h145, _) => {
                    h145
                }
            }, Some(v5))))
        }
    }
}

pub fn f22(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let v3: u64 = match v2.clone() {
        Adt4::C0(h150, _, _) => {
            h150
        }
    };
    let v4: u64 = f37(v0.clone(), v1, v3)?;
    Ok(f19(v2, Adt3::C12(f38(v0, v3, {
        let a151 = v4;
        let a152 = v3;
        nat_sub(a151, a152)
    })), v4))
}

pub fn f23(v0: List<Adt2>, v1: u64) -> u64 {
    let m153 = f39(v0, v1);
    match m153 {
        None => {
            99u64
        }
        Some(v2) => {
            f40(match v2 {
                Adt2::C0(h154, _, _) => {
                    (*h154).clone()
                }
            })
        }
    }
}

pub fn f24(v0: Adt1, v1: u64, v2: u64) -> Adt1 {
    Adt1::C0(v1, v2, match v0 {
        Adt1::C0(_, _, h155, _) => {
            h155
        }
    }, None::<Adt0>)
}

pub fn f25(v0: Adt1, v1: u64, v2: Bytes) -> Adt1 {
    Adt1::C0(match v0.clone() {
        Adt1::C0(h156, _, _, _) => {
            h156
        }
    }, 9u64, match v0 {
        Adt1::C0(_, _, h157, _) => {
            h157
        }
    }, Some(f5(v1, v2)))
}

pub fn f26(v0: List<Adt2>, v1: u64, v2: u64) -> u64 {
    let m158 = f39(v0, v2);
    match m158 {
        None => {
            v1
        }
        Some(v3) => {
            match v3 {
                Adt2::C0(_, h159, _) => {
                    h159
                }
            }
        }
    }
}

pub fn f27(v0: List<Adt2>, v1: u64, v2: Adt1) -> R<Adt1> {
    let v3: u64 = match v2.clone() {
        Adt1::C0(h160, _, _, _) => {
            h160
        }
    };
    let v4: u64 = f23(v0.clone(), v3);
    let a161 = v4;
    let a162 = 1u64;
    if nat_eq(a161, a162) {
        Ok(f24(v2, v3, 5u64))
    } else {
        let a163 = v4;
        let a164 = 11u64;
        if if nat_eq(a163, a164) {
            true
        } else {
            let a165 = v4;
            let a166 = 12u64;
            nat_eq(a165, a166)
        } {
            let a169 = f23(v0.clone(), {
                let a167 = v3;
                let a168 = 1u64;
                nat_add(a167, a168)?
            });
            let a170 = 7u64;
            if nat_eq(a169, a170) {
                let a171 = f41(v0.clone(), v3);
                let a172 = f6(Str::lit("declarations"));
                if equal(a171, a172) {
                    let a175 = f23(v0.clone(), {
                        let a173 = v3;
                        let a174 = 2u64;
                        nat_add(a173, a174)?
                    });
                    let a176 = 2u64;
                    if nat_eq(a175, a176) {
                        Ok(f24(v2, {
                            let a177 = v3;
                            let a178 = 3u64;
                            nat_add(a177, a178)?
                        }, 2u64))
                    } else {
                        Ok(f25(v2, f26(v0, v1, {
                            let a179 = v3;
                            let a180 = 2u64;
                            nat_add(a179, a180)?
                        }), f6(Str::lit("expected `[` after `declarations`"))))
                    }
                } else {
                    f28(v0, v1, f24(v2, {
                        let a181 = v3;
                        let a182 = 2u64;
                        nat_add(a181, a182)?
                    }, 1u64), 1u64, false)
                }
            } else {
                Ok(f25(v2, f26(v0, v1, {
                    let a183 = v3;
                    let a184 = 1u64;
                    nat_add(a183, a184)?
                }), f6(Str::lit("expected `:` after a member name"))))
            }
        } else {
            Ok(f25(v2, f26(v0, v1, v3), f6(Str::lit("expected a member name"))))
        }
    }
}

pub fn f28(v0: List<Adt2>, v1: u64, v2: Adt1, v3: u64, v4: bool) -> R<Adt1> {
    let v5: u64 = match v2.clone() {
        Adt1::C0(h185, _, _, _) => {
            h185
        }
    };
    let v6: Adt6 = f42(v0.clone(), v1, v5, v3)?;
    let m187 = match v6.clone() {
        Adt6::C0(_, _, _, _, _, h186) => {
            h186
        }
    };
    match m187 {
        None => {
            let v8: u64 = match v6 {
                Adt6::C0(h190, _, _, _, _, _) => {
                    h190
                }
            };
            if v4 {
                let v9: List<(u64, u64)> = List::cons((f26(v0.clone(), v1, v5), f43(v0.clone(), v8)), match v2 {
                    Adt1::C0(_, _, h191, _) => {
                        h191
                    }
                });
                let a192 = f23(v0, v8);
                let a193 = 6u64;
                if nat_eq(a192, a193) {
                    Ok(Adt1::C0({
                        let a194 = v8;
                        let a195 = 1u64;
                        nat_add(a194, a195)?
                    }, 2u64, v9, None::<Adt0>))
                } else {
                    Ok(Adt1::C0(v8, 3u64, v9, None::<Adt0>))
                }
            } else {
                Ok(f24(v2, v8, 4u64))
            }
        }
        Some(v7) => {
            Ok(Adt1::C0(match v2.clone() {
                Adt1::C0(h188, _, _, _) => {
                    h188
                }
            }, 9u64, match v2 {
                Adt1::C0(_, _, h189, _) => {
                    h189
                }
            }, Some(v7)))
        }
    }
}

pub fn f29(v0: List<Adt2>, v1: u64, v2: Adt1) -> R<Adt1> {
    let v3: u64 = match v2.clone() {
        Adt1::C0(h196, _, _, _) => {
            h196
        }
    };
    let a197 = f23(v0.clone(), v3);
    let a198 = 1u64;
    if nat_eq(a197, a198) {
        let a202 = {
            let a199 = v3;
            let a200 = 1u64;
            nat_add(a199, a200)?
        };
        let a203 = {
            let a201 = v0.clone();
            length_list(a201)
        };
        if nat_lt(a202, a203) {
            Ok(f25(v2, f26(v0, v1, {
                let a204 = v3;
                let a205 = 1u64;
                nat_add(a204, a205)?
            }), f6(Str::lit("unexpected text after the module"))))
        } else {
            Ok(f24(v2, {
                let a206 = v3;
                let a207 = 1u64;
                nat_add(a206, a207)?
            }, 8u64))
        }
    } else {
        Ok(f25(v2, f26(v0, v1, v3), f6(Str::lit("expected `,` or `}`"))))
    }
}

pub fn f30(v0: Bytes, v1: u64, v2: u8, v3: u8) -> bool {
    let m208 = f32(v0, v1);
    match m208 {
        None => {
            false
        }
        Some(v4) => {
            f44(v4, v2, v3)
        }
    }
}

pub fn f31(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m209 = f32(v0, v1);
    match m209 {
        None => {
            false
        }
        Some(v3) => {
            let a210 = v3;
            let a211 = v2;
            equal(a210, a211)
        }
    }
}

pub fn f32(v0: Bytes, v1: u64) -> Option<u8> {
    let a212 = v0;
    let a213 = v1;
    index_bytes(a212, a213)
}

pub fn f33(v0: Bytes, v1: u64, v2: u64) -> R<Adt5> {
    let (h214, _) = f45(Fn4::F46(v1, v0), {
        let a217 = {
            let a215 = v1;
            let a216 = v2;
            nat_sub(a215, a216)
        };
        let a218 = 1u64;
        nat_add(a217, a218)?
    }, Adt5::C0({
        let a219 = v2;
        let a220 = 1u64;
        nat_add(a219, a220)?
    }, List::<Bytes>::nil(), false, None::<Adt0>))?;
    Ok(h214)
}

pub fn f34(v0: List<Bytes>) -> Bytes {
    f47(f48(v0))
}

pub fn f35(v0: u64, v1: Bytes) -> Adt0 {
    Adt0::C0(v0, v1)
}

pub fn f36(v0: Str) -> Bytes {
    let a221 = v0;
    utf8_encode(a221)
}

pub fn f37(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h222, _) = f49(Fn5::F50(v1, v0), {
        let a223 = v1;
        let a224 = v2;
        nat_sub(a223, a224)
    }, v2)?;
    Ok(h222)
}

pub fn f38(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m228 = {
        let a225 = v0;
        let a226 = v1;
        let a227 = v2;
        slice_bytes(a225, a226, a227)
    };
    match m228 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f39(v0: List<Adt2>, v1: u64) -> Option<Adt2> {
    let a229 = v0;
    let a230 = v1;
    index_list(a229, a230)
}

pub fn f40(v0: Adt3) -> u64 {
    let m231 = v0;
    match m231 {
        Adt3::C0 => {
            0u64
        }
        Adt3::C1 => {
            1u64
        }
        Adt3::C2 => {
            2u64
        }
        Adt3::C3 => {
            3u64
        }
        Adt3::C4 => {
            4u64
        }
        Adt3::C5 => {
            5u64
        }
        Adt3::C6 => {
            6u64
        }
        Adt3::C7 => {
            7u64
        }
        Adt3::C8 => {
            8u64
        }
        Adt3::C9 => {
            9u64
        }
        Adt3::C10 => {
            10u64
        }
        Adt3::C11(_) => {
            11u64
        }
        Adt3::C12(_) => {
            12u64
        }
    }
}

pub fn f41(v0: List<Adt2>, v1: u64) -> Bytes {
    let m232 = f39(v0, v1);
    match m232 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            f51(match v2 {
                Adt2::C0(h233, _, _) => {
                    (*h233).clone()
                }
            })
        }
    }
}

pub fn f42(v0: List<Adt2>, v1: u64, v2: u64, v3: u64) -> R<Adt6> {
    let (h234, _) = f52(Fn6::F53(v1, v0.clone()), {
        let a238 = {
            let a236 = {
                let a235 = v0;
                length_list(a235)
            };
            let a237 = 4u64;
            nat_mul(a236, a237)?
        };
        let a239 = 8u64;
        nat_add(a238, a239)?
    }, Adt6::C0(v2, v3, 0u64, List::<Adt7>::nil(), std::rc::Rc::new(Adt8::C5), None::<Adt0>))?;
    Ok(h234)
}

pub fn f43(v0: List<Adt2>, v1: u64) -> u64 {
    let a240 = v1;
    let a241 = 0u64;
    if nat_eq(a240, a241) {
        0u64
    } else {
        let m246 = {
            let a244 = v0;
            let a245 = {
                let a242 = v1;
                let a243 = 1u64;
                nat_sub(a242, a243)
            };
            index_list(a244, a245)
        };
        match m246 {
            None => {
                0u64
            }
            Some(v2) => {
                match v2 {
                    Adt2::C0(_, _, h247) => {
                        h247
                    }
                }
            }
        }
    }
}

pub fn f44(v0: u8, v1: u8, v2: u8) -> bool {
    let m250 = {
        let a248 = v0;
        let a249 = v1;
        fixed_u8::checked_sub(a248, a249)
    };
    match m250 {
        None => {
            false
        }
        Some(_) => {
            let m253 = {
                let a251 = v2;
                let a252 = v0;
                fixed_u8::checked_sub(a251, a252)
            };
            match m253 {
                None => {
                    false
                }
                Some(_) => {
                    true
                }
            }
        }
    }
}

pub fn f45(v0: Fn4, p258: u64, p259: Adt5) -> R<(Adt5, bool)> {
    let m257 = (p258, p259);
    {
        let mut m257 = m257;
        loop {
            let step = {
                let (v1, v2) = m257;
                let m254 = v1;
                if m254 == 0 {
                    Err::<(u64, Adt5), R<(Adt5, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m254 - 1;
                    let m256 = {
                        let c255: Fn4 = v0.clone();
                        c255.apply(v2.clone())?
                    };
                    match m256 {
                        None => {
                            Err::<(u64, Adt5), R<(Adt5, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt5), R<(Adt5, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m257 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f46(v0: u64, v1: Bytes, v2: Adt5) -> R<Option<Adt5>> {
    f54(v1, v0, v2)
}

pub fn f47(v0: List<Bytes>) -> Bytes {
    let m262 = {
        let (h260, _) = f55(Fn7::F56, {
            let a261 = v0.clone();
            length_list(a261)
        }, v0);
        h260
    };
    match m262.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, _)) => {
            v1
        }
    }
}

pub fn f48(v0: List<Bytes>) -> List<Bytes> {
    f57(Fn8::F58, List::<Bytes>::nil(), v0)
}

pub fn f49(v0: Fn5, p267: u64, p268: u64) -> R<(u64, bool)> {
    let m266 = (p267, p268);
    {
        let mut m266 = m266;
        loop {
            let step = {
                let (v1, v2) = m266;
                let m263 = v1;
                if m263 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m263 - 1;
                    let m265 = {
                        let c264: Fn5 = v0.clone();
                        c264.apply(v2)?
                    };
                    match m265 {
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
                Ok(next) => { m266 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f50(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f59(v1, v0, v2)
}

pub fn f51(v0: Adt3) -> Bytes {
    let m269 = v0;
    match m269 {
        Adt3::C0 => {
            Bytes::lit(&[])
        }
        Adt3::C1 => {
            Bytes::lit(&[])
        }
        Adt3::C2 => {
            Bytes::lit(&[])
        }
        Adt3::C3 => {
            Bytes::lit(&[])
        }
        Adt3::C4 => {
            Bytes::lit(&[])
        }
        Adt3::C5 => {
            Bytes::lit(&[])
        }
        Adt3::C6 => {
            Bytes::lit(&[])
        }
        Adt3::C7 => {
            Bytes::lit(&[])
        }
        Adt3::C8 => {
            Bytes::lit(&[])
        }
        Adt3::C9 => {
            Bytes::lit(&[])
        }
        Adt3::C10 => {
            Bytes::lit(&[])
        }
        Adt3::C11(v1) => {
            v1
        }
        Adt3::C12(v2) => {
            v2
        }
    }
}

pub fn f52(v0: Fn6, p274: u64, p275: Adt6) -> R<(Adt6, bool)> {
    let m273 = (p274, p275);
    {
        let mut m273 = m273;
        loop {
            let step = {
                let (v1, v2) = m273;
                let m270 = v1;
                if m270 == 0 {
                    Err::<(u64, Adt6), R<(Adt6, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m270 - 1;
                    let m272 = {
                        let c271: Fn6 = v0.clone();
                        c271.apply(v2.clone())?
                    };
                    match m272 {
                        None => {
                            Err::<(u64, Adt6), R<(Adt6, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt6), R<(Adt6, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m273 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f53(v0: u64, v1: List<Adt2>, v2: Adt6) -> R<Option<Adt6>> {
    f60(v1, v0, v2)
}

pub fn f54(v0: Bytes, v1: u64, v2: Adt5) -> R<Option<Adt5>> {
    let m277 = match v2.clone() {
        Adt5::C0(_, _, _, h276) => {
            h276
        }
    };
    match m277 {
        None => {
            if match v2.clone() {
                Adt5::C0(_, _, h278, _) => {
                    h278
                }
            } {
                Ok(None::<Adt5>)
            } else {
                let v4: u64 = match v2.clone() {
                    Adt5::C0(h279, _, _, _) => {
                        h279
                    }
                };
                let a280 = v4;
                let a281 = v1;
                if nat_lt(a280, a281) {
                    if f18(v0.clone(), v4, 34u8) {
                        Ok(Some(Adt5::C0({
                            let a282 = v4;
                            let a283 = 1u64;
                            nat_add(a282, a283)?
                        }, match v2 {
                            Adt5::C0(_, h284, _, _) => {
                                h284
                            }
                        }, true, None::<Adt0>)))
                    } else {
                        if f18(v0.clone(), v4, 92u8) {
                            Ok(Some(f61(v0, v1, v2)?))
                        } else {
                            let a285 = f62(v0.clone(), v4)?;
                            let a286 = 32u64;
                            if nat_lt(a285, a286) {
                                Ok(Some(f63(v2, v4, f36(Str::lit("a control character must be escaped in a string")))))
                            } else {
                                let v5: u64 = f64(v0.clone(), v1, v4)?;
                                Ok(Some(f65(v2, v5, f38(v0, v4, {
                                    let a287 = v5;
                                    let a288 = v4;
                                    nat_sub(a287, a288)
                                }))))
                            }
                        }
                    }
                } else {
                    Ok(None::<Adt5>)
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt5>)
        }
    }
}

pub fn f55(v0: Fn7, p293: u64, p294: List<Bytes>) -> (List<Bytes>, bool) {
    let m292 = (p293, p294);
    {
        let mut m292 = m292;
        loop {
            let step = {
                let (v1, v2) = m292;
                let m289 = v1;
                if m289 == 0 {
                    Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, false))
                } else {
                    let v3 = m289 - 1;
                    let m291 = {
                        let c290: Fn7 = v0.clone();
                        c290.apply(v2.clone())
                    };
                    match m291 {
                        None => {
                            Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<Bytes>), (List<Bytes>, bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m292 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f56(v0: List<Bytes>) -> Option<List<Bytes>> {
    f66(v0)
}

pub fn f57(v0: Fn8, p298: List<Bytes>, p299: List<Bytes>) -> List<Bytes> {
    let m297 = (p298, p299);
    {
        let mut m297 = m297;
        loop {
            let step = {
                let (v1, v2) = m297;
                let m295 = v2;
                match m295.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), List<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), List<Bytes>>(({
                            let c296: Fn8 = v0.clone();
                            c296.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m297 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f58(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f59(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a300 = v2;
    let a301 = v1;
    if nat_lt(a300, a301) {
        if f67(v0, v2)? {
            Ok(None::<u64>)
        } else {
            Ok(Some({
                let a302 = v2;
                let a303 = 1u64;
                nat_add(a302, a303)?
            }))
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f60(v0: List<Adt2>, v1: u64, v2: Adt6) -> R<Option<Adt6>> {
    let m305 = match v2.clone() {
        Adt6::C0(_, _, _, _, _, h304) => {
            h304
        }
    };
    match m305 {
        None => {
            let a307 = match v2.clone() {
                Adt6::C0(_, _, h306, _, _, _) => {
                    h306
                }
            };
            let a308 = 9u64;
            if nat_eq(a307, a308) {
                Ok(None::<Adt6>)
            } else {
                Ok(Some(f68(v0, v1, v2)?))
            }
        }
        Some(_) => {
            Ok(None::<Adt6>)
        }
    }
}

pub fn f61(v0: Bytes, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h309, _, _, _) => {
            h309
        }
    };
    let m312 = f32(v0.clone(), {
        let a310 = v3;
        let a311 = 1u64;
        nat_add(a310, a311)?
    });
    match m312 {
        None => {
            Ok(Adt5::C0(v1, match v2 {
                Adt5::C0(_, h313, _, _) => {
                    h313
                }
            }, false, None::<Adt0>))
        }
        Some(v4) => {
            let a314 = v4;
            let a315 = 34u8;
            if equal(a314, a315) {
                Ok(f65(v2, {
                    let a316 = v3;
                    let a317 = 2u64;
                    nat_add(a316, a317)?
                }, f36(Str::lit("\""))))
            } else {
                let a318 = v4;
                let a319 = 92u8;
                if equal(a318, a319) {
                    Ok(f65(v2, {
                        let a320 = v3;
                        let a321 = 2u64;
                        nat_add(a320, a321)?
                    }, f36(Str::lit("\\"))))
                } else {
                    let a322 = v4;
                    let a323 = 47u8;
                    if equal(a322, a323) {
                        Ok(f65(v2, {
                            let a324 = v3;
                            let a325 = 2u64;
                            nat_add(a324, a325)?
                        }, f36(Str::lit("/"))))
                    } else {
                        let a326 = v4;
                        let a327 = 98u8;
                        if equal(a326, a327) {
                            Ok(f65(v2, {
                                let a328 = v3;
                                let a329 = 2u64;
                                nat_add(a328, a329)?
                            }, f69(8u64)))
                        } else {
                            let a330 = v4;
                            let a331 = 102u8;
                            if equal(a330, a331) {
                                Ok(f65(v2, {
                                    let a332 = v3;
                                    let a333 = 2u64;
                                    nat_add(a332, a333)?
                                }, f69(12u64)))
                            } else {
                                let a334 = v4;
                                let a335 = 110u8;
                                if equal(a334, a335) {
                                    Ok(f65(v2, {
                                        let a336 = v3;
                                        let a337 = 2u64;
                                        nat_add(a336, a337)?
                                    }, f69(10u64)))
                                } else {
                                    let a338 = v4;
                                    let a339 = 114u8;
                                    if equal(a338, a339) {
                                        Ok(f65(v2, {
                                            let a340 = v3;
                                            let a341 = 2u64;
                                            nat_add(a340, a341)?
                                        }, f69(13u64)))
                                    } else {
                                        let a342 = v4;
                                        let a343 = 116u8;
                                        if equal(a342, a343) {
                                            Ok(f65(v2, {
                                                let a344 = v3;
                                                let a345 = 2u64;
                                                nat_add(a344, a345)?
                                            }, f69(9u64)))
                                        } else {
                                            let a346 = v4;
                                            let a347 = 117u8;
                                            if equal(a346, a347) {
                                                f70(v0, v2)
                                            } else {
                                                let a348 = v4;
                                                let a349 = 85u8;
                                                if equal(a348, a349) {
                                                    f71(v0, v2)
                                                } else {
                                                    Ok(f63(v2, v3, f72(f72(f36(Str::lit("`\\")), f38(v0.clone(), {
                                                        let a350 = v3;
                                                        let a351 = 1u64;
                                                        nat_add(a350, a351)?
                                                    }, f73(v0, {
                                                        let a352 = v3;
                                                        let a353 = 1u64;
                                                        nat_add(a352, a353)?
                                                    })?)), f36(Str::lit("` is not an escape")))))
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f62(v0: Bytes, v1: u64) -> R<u64> {
    let m354 = f32(v0, v1);
    match m354 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a399 = {
                let a375 = {
                    let a363 = {
                        let a357 = {
                            let a355 = v3;
                            let a356 = 128u8;
                            fixed_u8::bit_and(a355, a356)
                        };
                        let a358 = 128u8;
                        if equal(a357, a358) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a364 = {
                        let a361 = {
                            let a359 = v3;
                            let a360 = 64u8;
                            fixed_u8::bit_and(a359, a360)
                        };
                        let a362 = 64u8;
                        if equal(a361, a362) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a363, a364)?
                };
                let a376 = {
                    let a373 = {
                        let a367 = {
                            let a365 = v3;
                            let a366 = 32u8;
                            fixed_u8::bit_and(a365, a366)
                        };
                        let a368 = 32u8;
                        if equal(a367, a368) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a374 = {
                        let a371 = {
                            let a369 = v3;
                            let a370 = 16u8;
                            fixed_u8::bit_and(a369, a370)
                        };
                        let a372 = 16u8;
                        if equal(a371, a372) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a373, a374)?
                };
                nat_add(a375, a376)?
            };
            let a400 = {
                let a397 = {
                    let a385 = {
                        let a379 = {
                            let a377 = v3;
                            let a378 = 8u8;
                            fixed_u8::bit_and(a377, a378)
                        };
                        let a380 = 8u8;
                        if equal(a379, a380) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a386 = {
                        let a383 = {
                            let a381 = v3;
                            let a382 = 4u8;
                            fixed_u8::bit_and(a381, a382)
                        };
                        let a384 = 4u8;
                        if equal(a383, a384) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a385, a386)?
                };
                let a398 = {
                    let a395 = {
                        let a389 = {
                            let a387 = v3;
                            let a388 = 2u8;
                            fixed_u8::bit_and(a387, a388)
                        };
                        let a390 = 2u8;
                        if equal(a389, a390) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a396 = {
                        let a393 = {
                            let a391 = v3;
                            let a392 = 1u8;
                            fixed_u8::bit_and(a391, a392)
                        };
                        let a394 = 1u8;
                        if equal(a393, a394) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a395, a396)?
                };
                nat_add(a397, a398)?
            };
            nat_add(a399, a400)
        }
    }
}

pub fn f63(v0: Adt5, v1: u64, v2: Bytes) -> Adt5 {
    Adt5::C0(match v0.clone() {
        Adt5::C0(h401, _, _, _) => {
            h401
        }
    }, match v0 {
        Adt5::C0(_, h402, _, _) => {
            h402
        }
    }, false, Some(f35(v1, v2)))
}

pub fn f64(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h403, _) = f49(Fn5::F74(v1, v0), {
        let a404 = v1;
        let a405 = v2;
        nat_sub(a404, a405)
    }, v2)?;
    Ok(h403)
}

pub fn f65(v0: Adt5, v1: u64, v2: Bytes) -> Adt5 {
    Adt5::C0(v1, List::cons(v2, match v0 {
        Adt5::C0(_, h406, _, _) => {
            h406
        }
    }), false, None::<Adt0>)
}

pub fn f66(v0: List<Bytes>) -> Option<List<Bytes>> {
    let m407 = v0.clone();
    match m407.uncons() {
        None => {
            None::<List<Bytes>>
        }
        Some((_, v2)) => {
            let m408 = v2;
            match m408.uncons() {
                None => {
                    None::<List<Bytes>>
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f75(Fn9::F76, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m410 = {
                        let (h409, _) = v5;
                        h409
                    };
                    match m410 {
                        None => {
                            Some(f48({
                                let (_, h412) = v5;
                                h412
                            }))
                        }
                        Some(v6) => {
                            Some(f48(List::cons(v6, {
                                let (_, h411) = v5;
                                h411
                            })))
                        }
                    }
                }
            }
        }
    }
}

pub fn f67(v0: Bytes, v1: u64) -> R<bool> {
    let a413 = 0u64;
    let a414 = f17(v0.clone(), v1)?;
    if nat_lt(a413, a414) {
        Ok(true)
    } else {
        Ok(f77(v0, v1))
    }
}

pub fn f68(v0: List<Adt2>, v1: u64, v2: Adt6) -> R<Adt6> {
    let v3: u64 = match v2.clone() {
        Adt6::C0(_, _, h415, _, _, _) => {
            h415
        }
    };
    let a416 = v3;
    let a417 = 0u64;
    if nat_eq(a416, a417) {
        f78(v0, v1, v2)
    } else {
        let a418 = v3;
        let a419 = 1u64;
        if nat_eq(a418, a419) {
            f79(v0, v2)
        } else {
            let a420 = v3;
            let a421 = 2u64;
            if nat_eq(a420, a421) {
                f80(v0, v1, v2)
            } else {
                let a422 = v3;
                let a423 = 3u64;
                if nat_eq(a422, a423) {
                    f81(v0, v2)
                } else {
                    let a424 = v3;
                    let a425 = 4u64;
                    if nat_eq(a424, a425) {
                        f82(v0, v1, v2, 3u64, f83(Str::lit("expected `,` or `]`")))
                    } else {
                        f82(v0, v1, v2, 1u64, f83(Str::lit("expected `,` or `}`")))
                    }
                }
            }
        }
    }
}

pub fn f69(v0: u64) -> Bytes {
    f38(Bytes::lit(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xff]), v0, 1u64)
}

pub fn f70(v0: Bytes, v1: Adt5) -> R<Adt5> {
    let v2: u64 = match v1.clone() {
        Adt5::C0(h426, _, _, _) => {
            h426
        }
    };
    let m429 = f84(v0, {
        let a427 = v2;
        let a428 = 2u64;
        nat_add(a427, a428)?
    })?;
    match m429 {
        None => {
            Ok(f63(v1, v2, f36(Str::lit("a `\\u` escape takes four hexadecimal digits"))))
        }
        Some(v3) => {
            let a430 = 55296u64;
            let a431 = v3;
            if nat_le(a430, a431) {
                let a432 = v3;
                let a433 = 57343u64;
                if nat_le(a432, a433) {
                    Ok(f63(v1, v2, f72(f72(f36(Str::lit("`\\u")), f85(v3)), f36(Str::lit("` is not a Unicode scalar value")))))
                } else {
                    Ok(f65(v1, {
                        let a434 = v2;
                        let a435 = 6u64;
                        nat_add(a434, a435)?
                    }, f86(v3)?))
                }
            } else {
                Ok(f65(v1, {
                    let a436 = v2;
                    let a437 = 6u64;
                    nat_add(a436, a437)?
                }, f86(v3)?))
            }
        }
    }
}

pub fn f71(v0: Bytes, v1: Adt5) -> R<Adt5> {
    let v2: u64 = match v1.clone() {
        Adt5::C0(h438, _, _, _) => {
            h438
        }
    };
    let m441 = f84(v0.clone(), {
        let a439 = v2;
        let a440 = 2u64;
        nat_add(a439, a440)?
    })?;
    match m441 {
        None => {
            Ok(f63(v1, v2, f36(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
        }
        Some(v3) => {
            let m444 = f84(v0, {
                let a442 = v2;
                let a443 = 6u64;
                nat_add(a442, a443)?
            })?;
            match m444 {
                None => {
                    Ok(f63(v1, v2, f36(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
                }
                Some(v4) => {
                    let v5: u64 = {
                        let a447 = {
                            let a445 = v3;
                            let a446 = 65536u64;
                            nat_mul(a445, a446)?
                        };
                        let a448 = v4;
                        nat_add(a447, a448)?
                    };
                    let a449 = v5;
                    let a450 = 55296u64;
                    if nat_lt(a449, a450) {
                        Ok(f65(v1, {
                            let a451 = v2;
                            let a452 = 10u64;
                            nat_add(a451, a452)?
                        }, f86(v5)?))
                    } else {
                        let a453 = v5;
                        let a454 = 57344u64;
                        if nat_lt(a453, a454) {
                            Ok(f63(v1, v2, f87(v5)))
                        } else {
                            let a455 = v5;
                            let a456 = 1114112u64;
                            if nat_lt(a455, a456) {
                                Ok(f65(v1, {
                                    let a457 = v2;
                                    let a458 = 10u64;
                                    nat_add(a457, a458)?
                                }, f86(v5)?))
                            } else {
                                Ok(f63(v1, v2, f87(v5)))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f72(v0: Bytes, v1: Bytes) -> Bytes {
    let a459 = v0;
    let a460 = v1;
    append_bytes(a459, a460)
}

pub fn f73(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f62(v0, v1)?;
    let a461 = v2;
    let a462 = 128u64;
    if nat_lt(a461, a462) {
        Ok(1u64)
    } else {
        let a463 = v2;
        let a464 = 224u64;
        if nat_lt(a463, a464) {
            Ok(2u64)
        } else {
            let a465 = v2;
            let a466 = 240u64;
            if nat_lt(a465, a466) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f74(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f88(v1, v0, v2)
}

pub fn f75(v0: Fn9, p470: (Option<Bytes>, List<Bytes>), p471: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m469 = (p470, p471);
    {
        let mut m469 = m469;
        loop {
            let step = {
                let (v1, v2) = m469;
                let m467 = v2;
                match m467.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c468: Fn9 = v0.clone();
                            c468.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m469 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f76(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f89(v0, v1)
}

pub fn f77(v0: Bytes, v1: u64) -> bool {
    if f18(v0.clone(), v1, 123u8) {
        true
    } else {
        if f18(v0.clone(), v1, 125u8) {
            true
        } else {
            if f18(v0.clone(), v1, 91u8) {
                true
            } else {
                if f18(v0.clone(), v1, 93u8) {
                    true
                } else {
                    if f18(v0.clone(), v1, 40u8) {
                        true
                    } else {
                        if f18(v0.clone(), v1, 41u8) {
                            true
                        } else {
                            if f18(v0.clone(), v1, 44u8) {
                                true
                            } else {
                                if f18(v0.clone(), v1, 58u8) {
                                    true
                                } else {
                                    if f18(v0.clone(), v1, 59u8) {
                                        true
                                    } else {
                                        f18(v0, v1, 34u8)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f78(v0: List<Adt2>, v1: u64, v2: Adt6) -> R<Adt6> {
    let v3: u64 = match v2.clone() {
        Adt6::C0(h472, _, _, _, _, _) => {
            h472
        }
    };
    let a474 = 256u64;
    let a475 = match v2.clone() {
        Adt6::C0(_, h473, _, _, _, _) => {
            h473
        }
    };
    if nat_lt(a474, a475) {
        Ok(f90(v2, f26(v0, v1, v3), f83(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v4: u64 = f23(v0.clone(), v3);
        let a476 = v4;
        let a477 = 99u64;
        if nat_eq(a476, a477) {
            Ok(f90(v2, v1, f83(Str::lit("expected a value, found the end of the text"))))
        } else {
            let a478 = v4;
            let a479 = 11u64;
            if nat_eq(a478, a479) {
                Ok(f91(v2, {
                    let a480 = v3;
                    let a481 = 1u64;
                    nat_add(a480, a481)?
                }, Adt8::C2(f41(v0, v3))))
            } else {
                let a482 = v4;
                let a483 = 2u64;
                if nat_eq(a482, a483) {
                    f92(v2, {
                        let a484 = v3;
                        let a485 = 1u64;
                        nat_add(a484, a485)?
                    }, Adt7::C0(List::<Adt8>::nil()), 1u64)
                } else {
                    let a486 = v4;
                    let a487 = 0u64;
                    if nat_eq(a486, a487) {
                        f92(v2, {
                            let a488 = v3;
                            let a489 = 1u64;
                            nat_add(a488, a489)?
                        }, Adt7::C1(Bytes::lit(&[]), 0u64, List::<(Bytes, Adt8)>::nil()), 2u64)
                    } else {
                        let a490 = v4;
                        let a491 = 12u64;
                        if nat_eq(a490, a491) {
                            f93(v0.clone(), v1, v2, f26(v0, v1, v3))
                        } else {
                            Ok(f90(v2, f26(v0.clone(), v1, v3), f94(f83(Str::lit("expected a value, found ")), f95(v0, v3)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f79(v0: List<Adt2>, v1: Adt6) -> R<Adt6> {
    let a493 = f23(v0, match v1.clone() {
        Adt6::C0(h492, _, _, _, _, _) => {
            h492
        }
    });
    let a494 = 3u64;
    if nat_eq(a493, a494) {
        f96(v1)
    } else {
        Ok(Adt6::C0(match v1.clone() {
            Adt6::C0(h495, _, _, _, _, _) => {
                h495
            }
        }, match v1.clone() {
            Adt6::C0(_, h496, _, _, _, _) => {
                h496
            }
        }, 0u64, match v1 {
            Adt6::C0(_, _, _, h497, _, _) => {
                h497
            }
        }, std::rc::Rc::new(Adt8::C5), None::<Adt0>))
    }
}

pub fn f80(v0: List<Adt2>, v1: u64, v2: Adt6) -> R<Adt6> {
    let m499 = match v2.clone() {
        Adt6::C0(_, _, _, h498, _, _) => {
            h498
        }
    };
    match m499.uncons() {
        None => {
            Ok(f90(v2, 0u64, f83(Str::lit("no object is open"))))
        }
        Some((v3, v4)) => {
            let m500 = v3;
            match m500 {
                Adt7::C0(_) => {
                    Ok(f90(v2, 0u64, f83(Str::lit("no object is open"))))
                }
                Adt7::C1(_, _, v8) => {
                    let a502 = f23(v0.clone(), match v2.clone() {
                        Adt6::C0(h501, _, _, _, _, _) => {
                            h501
                        }
                    });
                    let a503 = 1u64;
                    if nat_eq(a502, a503) {
                        f96(v2)
                    } else {
                        f97(v0, v1, v2, v8, v4)
                    }
                }
            }
        }
    }
}

pub fn f81(v0: List<Adt2>, v1: Adt6) -> R<Adt6> {
    let m505 = match v1.clone() {
        Adt6::C0(_, _, _, h504, _, _) => {
            h504
        }
    };
    match m505.uncons() {
        None => {
            Ok(Adt6::C0(match v1.clone() {
                Adt6::C0(h506, _, _, _, _, _) => {
                    h506
                }
            }, match v1.clone() {
                Adt6::C0(_, h507, _, _, _, _) => {
                    h507
                }
            }, 9u64, List::<Adt7>::nil(), std::rc::Rc::new(match v1 {
                Adt6::C0(_, _, _, _, h508, _) => {
                    (*h508).clone()
                }
            }), None::<Adt0>))
        }
        Some((v2, v3)) => {
            let m509 = v2;
            match m509 {
                Adt7::C0(v4) => {
                    f98(v0, v1.clone(), List::cons(Adt7::C0(List::cons(match v1 {
                        Adt6::C0(_, _, _, _, h510, _) => {
                            (*h510).clone()
                        }
                    }, v4)), v3), 1u64, 4u64)
                }
                Adt7::C1(v5, v6, v7) => {
                    if f99(v7.clone(), v5.clone()) {
                        Ok(f90(v1, v6, f94(f94(f83(Str::lit("the member `")), v5), f83(Str::lit("` is written twice")))))
                    } else {
                        f98(v0, v1.clone(), List::cons(Adt7::C1(Bytes::lit(&[]), 0u64, List::cons((v5, match v1 {
                            Adt6::C0(_, _, _, _, h511, _) => {
                                (*h511).clone()
                            }
                        }), v7)), v3), 2u64, 5u64)
                    }
                }
            }
        }
    }
}

pub fn f82(v0: List<Adt2>, v1: u64, v2: Adt6, v3: u64, v4: Bytes) -> R<Adt6> {
    let a513 = f23(v0.clone(), match v2.clone() {
        Adt6::C0(h512, _, _, _, _, _) => {
            h512
        }
    });
    let a514 = v3;
    if nat_eq(a513, a514) {
        f96(v2)
    } else {
        Ok(f90(v2.clone(), f26(v0, v1, match v2 {
            Adt6::C0(h515, _, _, _, _, _) => {
                h515
            }
        }), v4))
    }
}

pub fn f83(v0: Str) -> Bytes {
    let a516 = v0;
    utf8_encode(a516)
}

pub fn f84(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m517 = f100(v0.clone(), v1)?;
    match m517 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let m520 = f100(v0.clone(), {
                let a518 = v1;
                let a519 = 1u64;
                nat_add(a518, a519)?
            })?;
            match m520 {
                None => {
                    Ok(None::<u64>)
                }
                Some(v3) => {
                    let m523 = f100(v0.clone(), {
                        let a521 = v1;
                        let a522 = 2u64;
                        nat_add(a521, a522)?
                    })?;
                    match m523 {
                        None => {
                            Ok(None::<u64>)
                        }
                        Some(v4) => {
                            let m526 = f100(v0, {
                                let a524 = v1;
                                let a525 = 3u64;
                                nat_add(a524, a525)?
                            })?;
                            match m526 {
                                None => {
                                    Ok(None::<u64>)
                                }
                                Some(v5) => {
                                    Ok(Some({
                                        let a537 = {
                                            let a535 = {
                                                let a533 = {
                                                    let a531 = {
                                                        let a529 = {
                                                            let a527 = v2;
                                                            let a528 = 16u64;
                                                            nat_mul(a527, a528)?
                                                        };
                                                        let a530 = v3;
                                                        nat_add(a529, a530)?
                                                    };
                                                    let a532 = 16u64;
                                                    nat_mul(a531, a532)?
                                                };
                                                let a534 = v4;
                                                nat_add(a533, a534)?
                                            };
                                            let a536 = 16u64;
                                            nat_mul(a535, a536)?
                                        };
                                        let a538 = v5;
                                        nat_add(a537, a538)?
                                    }))
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f85(v0: u64) -> Bytes {
    f72(f72(f101(v0, 4096u64), f101(v0, 256u64)), f72(f101(v0, 16u64), f102(v0)))
}

pub fn f86(v0: u64) -> R<Bytes> {
    let a539 = v0;
    let a540 = 128u64;
    if nat_lt(a539, a540) {
        Ok(f69(v0))
    } else {
        let a541 = v0;
        let a542 = 2048u64;
        if nat_lt(a541, a542) {
            Ok(f72(f69({
                let a546 = 192u64;
                let a547 = {
                    let a543 = v0;
                    let a544 = 64u64;
                    let a545 = 0u64;
                    nat_quot(a543, a544, a545)
                };
                nat_add(a546, a547)?
            }), f69({
                let a551 = 128u64;
                let a552 = {
                    let a548 = v0;
                    let a549 = 64u64;
                    let a550 = 0u64;
                    nat_rem(a548, a549, a550)
                };
                nat_add(a551, a552)?
            })))
        } else {
            let a553 = v0;
            let a554 = 65536u64;
            if nat_lt(a553, a554) {
                Ok(f72(f69({
                    let a558 = 224u64;
                    let a559 = {
                        let a555 = v0;
                        let a556 = 4096u64;
                        let a557 = 0u64;
                        nat_quot(a555, a556, a557)
                    };
                    nat_add(a558, a559)?
                }), f72(f69({
                    let a566 = 128u64;
                    let a567 = {
                        let a563 = {
                            let a560 = v0;
                            let a561 = 64u64;
                            let a562 = 0u64;
                            nat_quot(a560, a561, a562)
                        };
                        let a564 = 64u64;
                        let a565 = 0u64;
                        nat_rem(a563, a564, a565)
                    };
                    nat_add(a566, a567)?
                }), f69({
                    let a571 = 128u64;
                    let a572 = {
                        let a568 = v0;
                        let a569 = 64u64;
                        let a570 = 0u64;
                        nat_rem(a568, a569, a570)
                    };
                    nat_add(a571, a572)?
                }))))
            } else {
                Ok(f72(f69({
                    let a576 = 240u64;
                    let a577 = {
                        let a573 = v0;
                        let a574 = 262144u64;
                        let a575 = 0u64;
                        nat_quot(a573, a574, a575)
                    };
                    nat_add(a576, a577)?
                }), f72(f69({
                    let a584 = 128u64;
                    let a585 = {
                        let a581 = {
                            let a578 = v0;
                            let a579 = 4096u64;
                            let a580 = 0u64;
                            nat_quot(a578, a579, a580)
                        };
                        let a582 = 64u64;
                        let a583 = 0u64;
                        nat_rem(a581, a582, a583)
                    };
                    nat_add(a584, a585)?
                }), f72(f69({
                    let a592 = 128u64;
                    let a593 = {
                        let a589 = {
                            let a586 = v0;
                            let a587 = 64u64;
                            let a588 = 0u64;
                            nat_quot(a586, a587, a588)
                        };
                        let a590 = 64u64;
                        let a591 = 0u64;
                        nat_rem(a589, a590, a591)
                    };
                    nat_add(a592, a593)?
                }), f69({
                    let a597 = 128u64;
                    let a598 = {
                        let a594 = v0;
                        let a595 = 64u64;
                        let a596 = 0u64;
                        nat_rem(a594, a595, a596)
                    };
                    nat_add(a597, a598)?
                })))))
            }
        }
    }
}

pub fn f87(v0: u64) -> Bytes {
    f72(f72(f36(Str::lit("`\\U")), f72(f85({
        let a599 = v0;
        let a600 = 65536u64;
        let a601 = 0u64;
        nat_quot(a599, a600, a601)
    }), f85(v0))), f36(Str::lit("` is not a Unicode scalar value")))
}

pub fn f88(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a602 = v2;
    let a603 = v1;
    if nat_lt(a602, a603) {
        let v3: u64 = f62(v0, v2)?;
        let a604 = v3;
        let a605 = 32u64;
        if nat_lt(a604, a605) {
            Ok(None::<u64>)
        } else {
            let a606 = v3;
            let a607 = 34u64;
            if nat_eq(a606, a607) {
                Ok(None::<u64>)
            } else {
                let a608 = v3;
                let a609 = 92u64;
                if nat_eq(a608, a609) {
                    Ok(None::<u64>)
                } else {
                    Ok(Some({
                        let a610 = v2;
                        let a611 = 1u64;
                        nat_add(a610, a611)?
                    }))
                }
            }
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f89(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m613 = {
        let (h612, _) = v0;
        h612
    };
    match m613 {
        None => {
            (Some(v1), {
                let (_, h614) = v0;
                h614
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a615 = v2;
                let a616 = v1;
                append_bytes(a615, a616)
            }, {
                let (_, h617) = v0;
                h617
            }))
        }
    }
}

pub fn f90(v0: Adt6, v1: u64, v2: Bytes) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h618, _, _, _, _, _) => {
            h618
        }
    }, match v0.clone() {
        Adt6::C0(_, h619, _, _, _, _) => {
            h619
        }
    }, 9u64, match v0.clone() {
        Adt6::C0(_, _, _, h620, _, _) => {
            h620
        }
    }, std::rc::Rc::new(match v0 {
        Adt6::C0(_, _, _, _, h621, _) => {
            (*h621).clone()
        }
    }), Some(f103(v1, v2)))
}

pub fn f91(v0: Adt6, v1: u64, v2: Adt8) -> Adt6 {
    Adt6::C0(v1, match v0.clone() {
        Adt6::C0(_, h622, _, _, _, _) => {
            h622
        }
    }, 3u64, match v0 {
        Adt6::C0(_, _, _, h623, _, _) => {
            h623
        }
    }, std::rc::Rc::new(v2), None::<Adt0>)
}

pub fn f92(v0: Adt6, v1: u64, v2: Adt7, v3: u64) -> R<Adt6> {
    Ok(Adt6::C0(v1, {
        let a625 = match v0.clone() {
            Adt6::C0(_, h624, _, _, _, _) => {
                h624
            }
        };
        let a626 = 1u64;
        nat_add(a625, a626)?
    }, v3, List::cons(v2, match v0 {
        Adt6::C0(_, _, _, h627, _, _) => {
            h627
        }
    }), std::rc::Rc::new(Adt8::C5), None::<Adt0>))
}

pub fn f93(v0: List<Adt2>, _: u64, v2: Adt6, v3: u64) -> R<Adt6> {
    let v4: u64 = match v2.clone() {
        Adt6::C0(h628, _, _, _, _, _) => {
            h628
        }
    };
    let v5: Bytes = f41(v0.clone(), v4);
    let a629 = v5.clone();
    let a630 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a629, a630) {
        Ok(f91(v2, {
            let a631 = v4;
            let a632 = 1u64;
            nat_add(a631, a632)?
        }, Adt8::C0(true)))
    } else {
        let a633 = v5.clone();
        let a634 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        if equal(a633, a634) {
            Ok(f91(v2, {
                let a635 = v4;
                let a636 = 1u64;
                nat_add(a635, a636)?
            }, Adt8::C0(false)))
        } else {
            if f104(v5.clone())? {
                let m637 = f105(v5.clone())?;
                match m637 {
                    None => {
                        Ok(f90(v2, v3, f94(f94(f83(Str::lit("`")), v5), f83(Str::lit("` does not fit a 64-bit integer")))))
                    }
                    Some(v6) => {
                        Ok(f91(v2, {
                            let a638 = v4;
                            let a639 = 1u64;
                            nat_add(a638, a639)?
                        }, v6))
                    }
                }
            } else {
                if f106(v5.clone())? {
                    let a642 = f23(v0, {
                        let a640 = v4;
                        let a641 = 1u64;
                        nat_add(a640, a641)?
                    });
                    let a643 = 0u64;
                    if nat_eq(a642, a643) {
                        f92(v2, {
                            let a644 = v4;
                            let a645 = 2u64;
                            nat_add(a644, a645)?
                        }, Adt7::C1(Bytes::lit(&[]), 0u64, List::cons((f83(Str::lit("kind")), Adt8::C2(v5)), List::<(Bytes, Adt8)>::nil())), 2u64)
                    } else {
                        Ok(f91(v2, {
                            let a646 = v4;
                            let a647 = 1u64;
                            nat_add(a646, a647)?
                        }, Adt8::C2(v5)))
                    }
                } else {
                    Ok(f90(v2, v3, f94(f94(f83(Str::lit("`")), v5), f83(Str::lit("` is not a name; quote it to write a string")))))
                }
            }
        }
    }
}

pub fn f94(v0: Bytes, v1: Bytes) -> Bytes {
    let a648 = v0;
    let a649 = v1;
    append_bytes(a648, a649)
}

pub fn f95(v0: List<Adt2>, v1: u64) -> R<Bytes> {
    let m650 = f39(v0, v1);
    match m650 {
        None => {
            Ok(f83(Str::lit("the end of the text")))
        }
        Some(v2) => {
            f107(match v2 {
                Adt2::C0(h651, _, _) => {
                    (*h651).clone()
                }
            })
        }
    }
}

pub fn f96(v0: Adt6) -> R<Adt6> {
    let m653 = match v0.clone() {
        Adt6::C0(_, _, _, h652, _, _) => {
            h652
        }
    };
    match m653.uncons() {
        None => {
            Ok(f90(v0, 0u64, f83(Str::lit("nothing to close"))))
        }
        Some((v1, v2)) => {
            let m654 = v1;
            match m654 {
                Adt7::C0(v3) => {
                    Ok(Adt6::C0({
                        let a656 = match v0.clone() {
                            Adt6::C0(h655, _, _, _, _, _) => {
                                h655
                            }
                        };
                        let a657 = 1u64;
                        nat_add(a656, a657)?
                    }, {
                        let a659 = match v0 {
                            Adt6::C0(_, h658, _, _, _, _) => {
                                h658
                            }
                        };
                        let a660 = 1u64;
                        nat_sub(a659, a660)
                    }, 3u64, v2, std::rc::Rc::new(Adt8::C3(std::rc::Rc::new(f108(v3)))), None::<Adt0>))
                }
                Adt7::C1(_, _, v6) => {
                    Ok(Adt6::C0({
                        let a662 = match v0.clone() {
                            Adt6::C0(h661, _, _, _, _, _) => {
                                h661
                            }
                        };
                        let a663 = 1u64;
                        nat_add(a662, a663)?
                    }, {
                        let a665 = match v0 {
                            Adt6::C0(_, h664, _, _, _, _) => {
                                h664
                            }
                        };
                        let a666 = 1u64;
                        nat_sub(a665, a666)
                    }, 3u64, v2, std::rc::Rc::new(Adt8::C4(std::rc::Rc::new(f109(f110(v6)?)))), None::<Adt0>))
                }
            }
        }
    }
}

pub fn f97(v0: List<Adt2>, v1: u64, v2: Adt6, v3: List<(Bytes, Adt8)>, v4: List<Adt7>) -> R<Adt6> {
    let v5: u64 = match v2.clone() {
        Adt6::C0(h667, _, _, _, _, _) => {
            h667
        }
    };
    let v6: u64 = f23(v0.clone(), v5);
    let v7: Bytes = f41(v0.clone(), v5);
    let a668 = v6;
    let a669 = 11u64;
    if if nat_eq(a668, a669) {
        true
    } else {
        let a670 = v6;
        let a671 = 12u64;
        if nat_eq(a670, a671) {
            f106(v7.clone())?
        } else {
            false
        }
    } {
        let a674 = f23(v0.clone(), {
            let a672 = v5;
            let a673 = 1u64;
            nat_add(a672, a673)?
        });
        let a675 = 7u64;
        if nat_eq(a674, a675) {
            Ok(Adt6::C0({
                let a676 = v5;
                let a677 = 2u64;
                nat_add(a676, a677)?
            }, match v2 {
                Adt6::C0(_, h678, _, _, _, _) => {
                    h678
                }
            }, 0u64, List::cons(Adt7::C1(v7, f26(v0, v1, v5), v3), v4), std::rc::Rc::new(Adt8::C5), None::<Adt0>))
        } else {
            Ok(f90(v2, f26(v0, v1, {
                let a679 = v5;
                let a680 = 1u64;
                nat_add(a679, a680)?
            }), f83(Str::lit("expected `:` after a member name"))))
        }
    } else {
        Ok(f90(v2, f26(v0, v1, v5), f83(Str::lit("expected a member name"))))
    }
}

pub fn f98(v0: List<Adt2>, v1: Adt6, v2: List<Adt7>, v3: u64, v4: u64) -> R<Adt6> {
    let a682 = f23(v0, match v1.clone() {
        Adt6::C0(h681, _, _, _, _, _) => {
            h681
        }
    });
    let a683 = 6u64;
    if nat_eq(a682, a683) {
        Ok(Adt6::C0({
            let a685 = match v1.clone() {
                Adt6::C0(h684, _, _, _, _, _) => {
                    h684
                }
            };
            let a686 = 1u64;
            nat_add(a685, a686)?
        }, match v1 {
            Adt6::C0(_, h687, _, _, _, _) => {
                h687
            }
        }, v3, v2, std::rc::Rc::new(Adt8::C5), None::<Adt0>))
    } else {
        Ok(Adt6::C0(match v1.clone() {
            Adt6::C0(h688, _, _, _, _, _) => {
                h688
            }
        }, match v1 {
            Adt6::C0(_, h689, _, _, _, _) => {
                h689
            }
        }, v4, v2, std::rc::Rc::new(Adt8::C5), None::<Adt0>))
    }
}

pub fn f99(v0: List<(Bytes, Adt8)>, v1: Bytes) -> bool {
    f111(Fn10::F112(v1), false, v0)
}

pub fn f100(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m690 = f32(v0, v1);
    match m690 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            f113(v2)
        }
    }
}

pub fn f101(v0: u64, v1: u64) -> Bytes {
    f102({
        let a691 = v0;
        let a692 = v1;
        let a693 = 0u64;
        nat_quot(a691, a692, a693)
    })
}

pub fn f102(v0: u64) -> Bytes {
    f38(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a694 = v0;
        let a695 = 16u64;
        let a696 = 0u64;
        nat_rem(a694, a695, a696)
    }, 1u64)
}

pub fn f103(v0: u64, v1: Bytes) -> Adt0 {
    Adt0::C0(v0, v1)
}

pub fn f104(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a697 = f114(v0.clone(), 0u64)?;
        let a698 = 45u64;
        if nat_eq(a697, a698) {
            1u64
        } else {
            0u64
        }
    };
    let a700 = v1;
    let a701 = {
        let a699 = v0.clone();
        length_bytes(a699)
    };
    if nat_lt(a700, a701) {
        let a703 = f115(v0.clone(), v1)?;
        let a704 = {
            let a702 = v0;
            length_bytes(a702)
        };
        Ok(nat_eq(a703, a704))
    } else {
        Ok(false)
    }
}

pub fn f105(v0: Bytes) -> R<Option<Adt8>> {
    let v1: bool = {
        let a705 = f114(v0.clone(), 0u64)?;
        let a706 = 45u64;
        nat_eq(a705, a706)
    };
    let v2: u64 = if v1 {
        1u64
    } else {
        0u64
    };
    let v3: u64 = f116(v0.clone(), v2)?;
    let v4: Bytes = f38(v0.clone(), v3, {
        let a708 = {
            let a707 = v0;
            length_bytes(a707)
        };
        let a709 = v3;
        nat_sub(a708, a709)
    });
    let a711 = {
        let a710 = v4.clone();
        length_bytes(a710)
    };
    let a712 = 0u64;
    if nat_eq(a711, a712) {
        Ok(Some(Adt8::C1(false, 0u64)))
    } else {
        let a714 = 19u64;
        let a715 = {
            let a713 = v4.clone();
            length_bytes(a713)
        };
        if nat_lt(a714, a715) {
            Ok(None::<Adt8>)
        } else {
            let m716 = f117(v4)?;
            match m716 {
                None => {
                    Ok(None::<Adt8>)
                }
                Some(v5) => {
                    if f118(v1, v5) {
                        Ok(Some(Adt8::C1(v1, v5)))
                    } else {
                        Ok(None::<Adt8>)
                    }
                }
            }
        }
    }
}

pub fn f106(v0: Bytes) -> R<bool> {
    let a718 = {
        let a717 = v0.clone();
        length_bytes(a717)
    };
    let a719 = 0u64;
    if nat_eq(a718, a719) {
        Ok(false)
    } else {
        if f119(f114(v0.clone(), 0u64)?) {
            let a721 = f120(v0.clone(), 1u64)?;
            let a722 = {
                let a720 = v0.clone();
                length_bytes(a720)
            };
            if nat_eq(a721, a722) {
                let a723 = f121(v0);
                Ok(bool_not(a723))
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

pub fn f107(v0: Adt3) -> R<Bytes> {
    let m724 = v0;
    match m724 {
        Adt3::C0 => {
            Ok(f83(Str::lit("`{`")))
        }
        Adt3::C1 => {
            Ok(f83(Str::lit("`}`")))
        }
        Adt3::C2 => {
            Ok(f83(Str::lit("`[`")))
        }
        Adt3::C3 => {
            Ok(f83(Str::lit("`]`")))
        }
        Adt3::C4 => {
            Ok(f83(Str::lit("`(`")))
        }
        Adt3::C5 => {
            Ok(f83(Str::lit("`)`")))
        }
        Adt3::C6 => {
            Ok(f83(Str::lit("`,`")))
        }
        Adt3::C7 => {
            Ok(f83(Str::lit("`:`")))
        }
        Adt3::C8 => {
            Ok(f83(Str::lit("`:=`")))
        }
        Adt3::C9 => {
            Ok(f83(Str::lit("`::`")))
        }
        Adt3::C10 => {
            Ok(f83(Str::lit("`;`")))
        }
        Adt3::C11(v1) => {
            Ok(f94(f83(Str::lit("the string ")), f122(v1)?))
        }
        Adt3::C12(v2) => {
            Ok(f94(f94(f83(Str::lit("`")), v2), f83(Str::lit("`"))))
        }
    }
}

pub fn f108(v0: List<Adt8>) -> Adt8 {
    f123(Fn11::F124, Adt8::C5, v0)
}

pub fn f109(v0: List<(Bytes, Adt8)>) -> Adt8 {
    f125(Fn12::F126, Adt8::C5, f127(v0))
}

pub fn f110(v0: List<(Bytes, Adt8)>) -> R<List<(Bytes, Adt8)>> {
    let v1: List<List<(Bytes, Adt8)>> = f128(f129(Fn13::F130, List::<List<(Bytes, Adt8)>>::nil(), v0.clone()));
    let m729 = {
        let (h725, _) = f131(Fn14::F132, {
            let a727 = {
                let a726 = v0;
                length_list(a726)
            };
            let a728 = 1u64;
            nat_add(a727, a728)?
        }, v1)?;
        h725
    };
    match m729.uncons() {
        None => {
            Ok(List::<(Bytes, Adt8)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f111(v0: Fn10, p733: bool, p734: List<(Bytes, Adt8)>) -> bool {
    let m732 = (p733, p734);
    {
        let mut m732 = m732;
        loop {
            let step = {
                let (v1, v2) = m732;
                let m730 = v2;
                match m730.uncons() {
                    None => {
                        Err::<(bool, List<(Bytes, Adt8)>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<(Bytes, Adt8)>), bool>(({
                            let c731: Fn10 = v0.clone();
                            c731.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m732 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f112(v0: Bytes, v1: bool, v2: (Bytes, Adt8)) -> bool {
    if v1 {
        true
    } else {
        let a736 = {
            let (h735, _) = v2;
            h735
        };
        let a737 = v0;
        equal(a736, a737)
    }
}

pub fn f113(v0: u8) -> R<Option<u64>> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a782 = {
            let a758 = {
                let a746 = {
                    let a740 = {
                        let a738 = v1;
                        let a739 = 128u8;
                        fixed_u8::bit_and(a738, a739)
                    };
                    let a741 = 128u8;
                    if equal(a740, a741) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a747 = {
                    let a744 = {
                        let a742 = v1;
                        let a743 = 64u8;
                        fixed_u8::bit_and(a742, a743)
                    };
                    let a745 = 64u8;
                    if equal(a744, a745) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a746, a747)?
            };
            let a759 = {
                let a756 = {
                    let a750 = {
                        let a748 = v1;
                        let a749 = 32u8;
                        fixed_u8::bit_and(a748, a749)
                    };
                    let a751 = 32u8;
                    if equal(a750, a751) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a757 = {
                    let a754 = {
                        let a752 = v1;
                        let a753 = 16u8;
                        fixed_u8::bit_and(a752, a753)
                    };
                    let a755 = 16u8;
                    if equal(a754, a755) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a756, a757)?
            };
            nat_add(a758, a759)?
        };
        let a783 = {
            let a780 = {
                let a768 = {
                    let a762 = {
                        let a760 = v1;
                        let a761 = 8u8;
                        fixed_u8::bit_and(a760, a761)
                    };
                    let a763 = 8u8;
                    if equal(a762, a763) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a769 = {
                    let a766 = {
                        let a764 = v1;
                        let a765 = 4u8;
                        fixed_u8::bit_and(a764, a765)
                    };
                    let a767 = 4u8;
                    if equal(a766, a767) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a768, a769)?
            };
            let a781 = {
                let a778 = {
                    let a772 = {
                        let a770 = v1;
                        let a771 = 2u8;
                        fixed_u8::bit_and(a770, a771)
                    };
                    let a773 = 2u8;
                    if equal(a772, a773) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a779 = {
                    let a776 = {
                        let a774 = v1;
                        let a775 = 1u8;
                        fixed_u8::bit_and(a774, a775)
                    };
                    let a777 = 1u8;
                    if equal(a776, a777) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a778, a779)?
            };
            nat_add(a780, a781)?
        };
        nat_add(a782, a783)?
    };
    let a784 = v2;
    let a785 = 48u64;
    if nat_lt(a784, a785) {
        Ok(None::<u64>)
    } else {
        let a786 = v2;
        let a787 = 57u64;
        if nat_le(a786, a787) {
            Ok(Some({
                let a788 = v2;
                let a789 = 48u64;
                nat_sub(a788, a789)
            }))
        } else {
            let a790 = v2;
            let a791 = 65u64;
            if nat_lt(a790, a791) {
                Ok(None::<u64>)
            } else {
                let a792 = v2;
                let a793 = 70u64;
                if nat_le(a792, a793) {
                    Ok(Some({
                        let a794 = v2;
                        let a795 = 55u64;
                        nat_sub(a794, a795)
                    }))
                } else {
                    let a796 = v2;
                    let a797 = 97u64;
                    if nat_lt(a796, a797) {
                        Ok(None::<u64>)
                    } else {
                        let a798 = v2;
                        let a799 = 102u64;
                        if nat_le(a798, a799) {
                            Ok(Some({
                                let a800 = v2;
                                let a801 = 87u64;
                                nat_sub(a800, a801)
                            }))
                        } else {
                            Ok(None::<u64>)
                        }
                    }
                }
            }
        }
    }
}

pub fn f114(v0: Bytes, v1: u64) -> R<u64> {
    let m802 = f32(v0, v1);
    match m802 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a847 = {
                let a823 = {
                    let a811 = {
                        let a805 = {
                            let a803 = v3;
                            let a804 = 128u8;
                            fixed_u8::bit_and(a803, a804)
                        };
                        let a806 = 128u8;
                        if equal(a805, a806) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a812 = {
                        let a809 = {
                            let a807 = v3;
                            let a808 = 64u8;
                            fixed_u8::bit_and(a807, a808)
                        };
                        let a810 = 64u8;
                        if equal(a809, a810) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a811, a812)?
                };
                let a824 = {
                    let a821 = {
                        let a815 = {
                            let a813 = v3;
                            let a814 = 32u8;
                            fixed_u8::bit_and(a813, a814)
                        };
                        let a816 = 32u8;
                        if equal(a815, a816) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a822 = {
                        let a819 = {
                            let a817 = v3;
                            let a818 = 16u8;
                            fixed_u8::bit_and(a817, a818)
                        };
                        let a820 = 16u8;
                        if equal(a819, a820) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a821, a822)?
                };
                nat_add(a823, a824)?
            };
            let a848 = {
                let a845 = {
                    let a833 = {
                        let a827 = {
                            let a825 = v3;
                            let a826 = 8u8;
                            fixed_u8::bit_and(a825, a826)
                        };
                        let a828 = 8u8;
                        if equal(a827, a828) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a834 = {
                        let a831 = {
                            let a829 = v3;
                            let a830 = 4u8;
                            fixed_u8::bit_and(a829, a830)
                        };
                        let a832 = 4u8;
                        if equal(a831, a832) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a833, a834)?
                };
                let a846 = {
                    let a843 = {
                        let a837 = {
                            let a835 = v3;
                            let a836 = 2u8;
                            fixed_u8::bit_and(a835, a836)
                        };
                        let a838 = 2u8;
                        if equal(a837, a838) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a844 = {
                        let a841 = {
                            let a839 = v3;
                            let a840 = 1u8;
                            fixed_u8::bit_and(a839, a840)
                        };
                        let a842 = 1u8;
                        if equal(a841, a842) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a843, a844)?
                };
                nat_add(a845, a846)?
            };
            nat_add(a847, a848)
        }
    }
}

pub fn f115(v0: Bytes, v1: u64) -> R<u64> {
    let (h849, _) = f49(Fn5::F133(v0.clone()), {
        let a851 = {
            let a850 = v0;
            length_bytes(a850)
        };
        let a852 = 1u64;
        nat_add(a851, a852)?
    }, v1)?;
    Ok(h849)
}

pub fn f116(v0: Bytes, v1: u64) -> R<u64> {
    let (h853, _) = f49(Fn5::F134(v0.clone()), {
        let a855 = {
            let a854 = v0;
            length_bytes(a854)
        };
        let a856 = 1u64;
        nat_add(a855, a856)?
    }, v1)?;
    Ok(h853)
}

pub fn f117(v0: Bytes) -> R<Option<u64>> {
    if f135(v0.clone())? {
        Ok(Some({
            let (_, h857) = {
                let (h858, _) = f136(Fn15::F137(v0.clone()), {
                    let a859 = v0;
                    length_bytes(a859)
                }, (0u64, 0u64))?;
                h858
            };
            h857
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f118(v0: bool, v1: u64) -> bool {
    if v0 {
        let a860 = 0u64;
        let a861 = v1;
        if nat_lt(a860, a861) {
            let a862 = v1;
            let a863 = 9223372036854775808u64;
            nat_le(a862, a863)
        } else {
            false
        }
    } else {
        let a864 = v1;
        let a865 = 9223372036854775807u64;
        nat_le(a864, a865)
    }
}

pub fn f119(v0: u64) -> bool {
    let a866 = 64u64;
    let a867 = v0;
    if if nat_lt(a866, a867) {
        let a868 = v0;
        let a869 = 91u64;
        nat_lt(a868, a869)
    } else {
        false
    } {
        true
    } else {
        let a870 = 96u64;
        let a871 = v0;
        if if nat_lt(a870, a871) {
            let a872 = v0;
            let a873 = 123u64;
            nat_lt(a872, a873)
        } else {
            false
        } {
            true
        } else {
            let a874 = v0;
            let a875 = 95u64;
            nat_eq(a874, a875)
        }
    }
}

pub fn f120(v0: Bytes, v1: u64) -> R<u64> {
    let (h876, _) = f49(Fn5::F138(v0.clone()), {
        let a878 = {
            let a877 = v0;
            length_bytes(a877)
        };
        let a879 = 1u64;
        nat_add(a878, a879)?
    }, v1)?;
    Ok(h876)
}

pub fn f121(v0: Bytes) -> bool {
    let a880 = v0.clone();
    let a881 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a880, a881) {
        true
    } else {
        let a882 = v0;
        let a883 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        equal(a882, a883)
    }
}

pub fn f122(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a884 = v0.clone();
        length_bytes(a884)
    };
    let v2: Adt9 = {
        let (h885, _) = f139(Fn16::F140(v1, v0), {
            let a886 = v1;
            let a887 = 1u64;
            nat_add(a886, a887)?
        }, Adt9::C0(0u64, List::<Bytes>::nil()))?;
        h885
    };
    Ok(f72(f72(f36(Str::lit("\"")), f34(match v2 {
        Adt9::C0(_, h888) => {
            h888
        }
    })), f36(Str::lit("\""))))
}

pub fn f123(v0: Fn11, p892: Adt8, p893: List<Adt8>) -> Adt8 {
    let m891 = (p892, p893);
    {
        let mut m891 = m891;
        loop {
            let step = {
                let (v1, v2) = m891;
                let m889 = v2;
                match m889.uncons() {
                    None => {
                        Err::<(Adt8, List<Adt8>), Adt8>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt8, List<Adt8>), Adt8>(({
                            let c890: Fn11 = v0.clone();
                            c890.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m891 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f124(v0: Adt8, v1: Adt8) -> Adt8 {
    Adt8::C6(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f125(v0: Fn12, p897: Adt8, p898: List<(Bytes, Adt8)>) -> Adt8 {
    let m896 = (p897, p898);
    {
        let mut m896 = m896;
        loop {
            let step = {
                let (v1, v2) = m896;
                let m894 = v2;
                match m894.uncons() {
                    None => {
                        Err::<(Adt8, List<(Bytes, Adt8)>), Adt8>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt8, List<(Bytes, Adt8)>), Adt8>(({
                            let c895: Fn12 = v0.clone();
                            c895.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m896 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f126(v0: Adt8, v1: (Bytes, Adt8)) -> Adt8 {
    Adt8::C7({
        let (h899, _) = v1;
        h899
    }, std::rc::Rc::new({
        let (_, h900) = v1;
        h900
    }), std::rc::Rc::new(v0))
}

pub fn f127(v0: List<(Bytes, Adt8)>) -> List<(Bytes, Adt8)> {
    f141(Fn17::F142, List::<(Bytes, Adt8)>::nil(), v0)
}

pub fn f128(v0: List<List<(Bytes, Adt8)>>) -> List<List<(Bytes, Adt8)>> {
    f143(Fn18::F144, List::<List<(Bytes, Adt8)>>::nil(), v0)
}

pub fn f129(v0: Fn13, p904: List<List<(Bytes, Adt8)>>, p905: List<(Bytes, Adt8)>) -> List<List<(Bytes, Adt8)>> {
    let m903 = (p904, p905);
    {
        let mut m903 = m903;
        loop {
            let step = {
                let (v1, v2) = m903;
                let m901 = v2;
                match m901.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt8)>>, List<(Bytes, Adt8)>), List<List<(Bytes, Adt8)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt8)>>, List<(Bytes, Adt8)>), List<List<(Bytes, Adt8)>>>(({
                            let c902: Fn13 = v0.clone();
                            c902.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m903 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f130(v0: List<List<(Bytes, Adt8)>>, v1: (Bytes, Adt8)) -> List<List<(Bytes, Adt8)>> {
    List::cons(List::cons(v1, List::<(Bytes, Adt8)>::nil()), v0)
}

pub fn f131(v0: Fn14, p910: u64, p911: List<List<(Bytes, Adt8)>>) -> R<(List<List<(Bytes, Adt8)>>, bool)> {
    let m909 = (p910, p911);
    {
        let mut m909 = m909;
        loop {
            let step = {
                let (v1, v2) = m909;
                let m906 = v1;
                if m906 == 0 {
                    Err::<(u64, List<List<(Bytes, Adt8)>>), R<(List<List<(Bytes, Adt8)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m906 - 1;
                    let m908 = {
                        let c907: Fn14 = v0.clone();
                        c907.apply(v2.clone())?
                    };
                    match m908 {
                        None => {
                            Err::<(u64, List<List<(Bytes, Adt8)>>), R<(List<List<(Bytes, Adt8)>>, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<List<(Bytes, Adt8)>>), R<(List<List<(Bytes, Adt8)>>, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m909 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f132(v0: List<List<(Bytes, Adt8)>>) -> R<Option<List<List<(Bytes, Adt8)>>>> {
    f145(v0)
}

pub fn f133(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f146(v0, v1)
}

pub fn f134(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f147(v0, v1)
}

pub fn f135(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a912 = v0.clone();
        length_bytes(a912)
    };
    let a913 = 0u64;
    let a914 = v1;
    if nat_lt(a913, a914) {
        let a915 = f148(v0.clone())?;
        let a916 = v1;
        if nat_eq(a915, a916) {
            let a917 = 1u64;
            let a918 = v1;
            if nat_lt(a917, a918) {
                let m921 = {
                    let a919 = v0;
                    let a920 = 0u64;
                    index_bytes(a919, a920)
                };
                match m921 {
                    None => {
                        Ok(false)
                    }
                    Some(v2) => {
                        let a922 = v2;
                        let a923 = 48u8;
                        Ok(!equal(a922, a923))
                    }
                }
            } else {
                Ok(true)
            }
        } else {
            Ok(false)
        }
    } else {
        Ok(false)
    }
}

pub fn f136(v0: Fn15, p928: u64, p929: (u64, u64)) -> R<((u64, u64), bool)> {
    let m927 = (p928, p929);
    {
        let mut m927 = m927;
        loop {
            let step = {
                let (v1, v2) = m927;
                let m924 = v1;
                if m924 == 0 {
                    Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m924 - 1;
                    let m926 = {
                        let c925: Fn15 = v0.clone();
                        c925.apply(v2)?
                    };
                    match m926 {
                        None => {
                            Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (u64, u64)), R<((u64, u64), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m927 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f137(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    f149(v0, v1)
}

pub fn f138(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f150(v0, v1)
}

pub fn f139(v0: Fn16, p934: u64, p935: Adt9) -> R<(Adt9, bool)> {
    let m933 = (p934, p935);
    {
        let mut m933 = m933;
        loop {
            let step = {
                let (v1, v2) = m933;
                let m930 = v1;
                if m930 == 0 {
                    Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m930 - 1;
                    let m932 = {
                        let c931: Fn16 = v0.clone();
                        c931.apply(v2.clone())?
                    };
                    match m932 {
                        None => {
                            Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt9), R<(Adt9, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m933 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f140(v0: u64, v1: Bytes, v2: Adt9) -> R<Option<Adt9>> {
    f151(v1, v0, v2)
}

pub fn f141(v0: Fn17, p939: List<(Bytes, Adt8)>, p940: List<(Bytes, Adt8)>) -> List<(Bytes, Adt8)> {
    let m938 = (p939, p940);
    {
        let mut m938 = m938;
        loop {
            let step = {
                let (v1, v2) = m938;
                let m936 = v2;
                match m936.uncons() {
                    None => {
                        Err::<(List<(Bytes, Adt8)>, List<(Bytes, Adt8)>), List<(Bytes, Adt8)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Adt8)>, List<(Bytes, Adt8)>), List<(Bytes, Adt8)>>(({
                            let c937: Fn17 = v0.clone();
                            c937.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m938 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f142(v0: List<(Bytes, Adt8)>, v1: (Bytes, Adt8)) -> List<(Bytes, Adt8)> {
    List::cons(v1, v0)
}

pub fn f143(v0: Fn18, p944: List<List<(Bytes, Adt8)>>, p945: List<List<(Bytes, Adt8)>>) -> List<List<(Bytes, Adt8)>> {
    let m943 = (p944, p945);
    {
        let mut m943 = m943;
        loop {
            let step = {
                let (v1, v2) = m943;
                let m941 = v2;
                match m941.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>), List<List<(Bytes, Adt8)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>), List<List<(Bytes, Adt8)>>>(({
                            let c942: Fn18 = v0.clone();
                            c942.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m943 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f144(v0: List<List<(Bytes, Adt8)>>, v1: List<(Bytes, Adt8)>) -> List<List<(Bytes, Adt8)>> {
    List::cons(v1, v0)
}

pub fn f145(v0: List<List<(Bytes, Adt8)>>) -> R<Option<List<List<(Bytes, Adt8)>>>> {
    let a947 = {
        let a946 = v0.clone();
        length_list(a946)
    };
    let a948 = 1u64;
    if nat_le(a947, a948) {
        Ok(None::<List<List<(Bytes, Adt8)>>>)
    } else {
        Ok(Some(f152(v0)?))
    }
}

pub fn f146(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let v2: u64 = f114(v0, v1)?;
    let a949 = 47u64;
    let a950 = v2;
    if nat_lt(a949, a950) {
        let a951 = v2;
        let a952 = 58u64;
        if nat_lt(a951, a952) {
            Ok(Some({
                let a953 = v1;
                let a954 = 1u64;
                nat_add(a953, a954)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f147(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let a955 = f114(v0, v1)?;
    let a956 = 48u64;
    if nat_eq(a955, a956) {
        Ok(Some({
            let a957 = v1;
            let a958 = 1u64;
            nat_add(a957, a958)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f148(v0: Bytes) -> R<u64> {
    let (h959, _) = f49(Fn5::F153(v0.clone()), {
        let a960 = v0;
        length_bytes(a960)
    }, 0u64)?;
    Ok(h959)
}

pub fn f149(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    let m964 = {
        let a962 = v0;
        let a963 = {
            let (h961, _) = v1;
            h961
        };
        index_bytes(a962, a963)
    };
    match m964 {
        None => {
            Ok(None::<(u64, u64)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a966 = {
                    let (h965, _) = v1;
                    h965
                };
                let a967 = 1u64;
                nat_add(a966, a967)?
            }, {
                let a971 = {
                    let a969 = {
                        let (_, h968) = v1;
                        h968
                    };
                    let a970 = 10u64;
                    nat_mul(a969, a970)?
                };
                let a972 = f154(v2)?;
                nat_add(a971, a972)?
            })))
        }
    }
}

pub fn f150(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f155(f114(v0, v1)?) {
        Ok(Some({
            let a973 = v1;
            let a974 = 1u64;
            nat_add(a973, a974)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f151(v0: Bytes, v1: u64, v2: Adt9) -> R<Option<Adt9>> {
    let v3: u64 = match v2.clone() {
        Adt9::C0(h975, _) => {
            h975
        }
    };
    let a976 = v3;
    let a977 = v1;
    if nat_lt(a976, a977) {
        let v4: u64 = f62(v0.clone(), v3)?;
        let a978 = v4;
        let a979 = 32u64;
        if if nat_lt(a978, a979) {
            true
        } else {
            let a980 = v4;
            let a981 = 34u64;
            if nat_eq(a980, a981) {
                true
            } else {
                let a982 = v4;
                let a983 = 92u64;
                if nat_eq(a982, a983) {
                    true
                } else {
                    let a984 = v4;
                    let a985 = 37u64;
                    if nat_eq(a984, a985) {
                        true
                    } else {
                        let a986 = v4;
                        let a987 = 127u64;
                        nat_eq(a986, a987)
                    }
                }
            }
        } {
            Ok(Some(Adt9::C0({
                let a988 = v3;
                let a989 = 1u64;
                nat_add(a988, a989)?
            }, List::cons(f156(v4), match v2 {
                Adt9::C0(_, h990) => {
                    h990
                }
            }))))
        } else {
            let a991 = v4;
            let a992 = 128u64;
            if nat_lt(a991, a992) {
                let v5: u64 = f157(v0.clone(), v1, v3)?;
                Ok(Some(Adt9::C0(v5, List::cons(f38(v0, v3, {
                    let a993 = v5;
                    let a994 = v3;
                    nat_sub(a993, a994)
                }), match v2 {
                    Adt9::C0(_, h995) => {
                        h995
                    }
                }))))
            } else {
                let v6: u64 = f73(v0.clone(), v3)?;
                let v7: u64 = f158(v0.clone(), v3)?;
                Ok(Some(Adt9::C0({
                    let a996 = v3;
                    let a997 = v6;
                    nat_add(a996, a997)?
                }, List::cons(if f159(v7)? {
                    f160(v7)
                } else {
                    f38(v0, v3, v6)
                }, match v2 {
                    Adt9::C0(_, h998) => {
                        h998
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt9>)
    }
}

pub fn f152(v0: List<List<(Bytes, Adt8)>>) -> R<List<List<(Bytes, Adt8)>>> {
    Ok(f128({
        let (_, h999) = {
            let (h1000, _) = f161(Fn19::F162, {
                let a1002 = {
                    let a1001 = v0.clone();
                    length_list(a1001)
                };
                let a1003 = 1u64;
                nat_add(a1002, a1003)?
            }, (v0, List::<List<(Bytes, Adt8)>>::nil()))?;
            h1000
        };
        h999
    }))
}

pub fn f153(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1006 = {
        let a1004 = v0;
        let a1005 = v1;
        index_bytes(a1004, a1005)
    };
    match m1006 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            if f163(v2)? {
                Ok(Some({
                    let a1007 = v1;
                    let a1008 = 1u64;
                    nat_add(a1007, a1008)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f154(v0: u8) -> R<u64> {
    let a1055 = {
        let v1: u8 = v0;
        let a1053 = {
            let a1029 = {
                let a1017 = {
                    let a1011 = {
                        let a1009 = v1;
                        let a1010 = 128u8;
                        fixed_u8::bit_and(a1009, a1010)
                    };
                    let a1012 = 128u8;
                    if equal(a1011, a1012) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a1018 = {
                    let a1015 = {
                        let a1013 = v1;
                        let a1014 = 64u8;
                        fixed_u8::bit_and(a1013, a1014)
                    };
                    let a1016 = 64u8;
                    if equal(a1015, a1016) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1017, a1018)?
            };
            let a1030 = {
                let a1027 = {
                    let a1021 = {
                        let a1019 = v1;
                        let a1020 = 32u8;
                        fixed_u8::bit_and(a1019, a1020)
                    };
                    let a1022 = 32u8;
                    if equal(a1021, a1022) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a1028 = {
                    let a1025 = {
                        let a1023 = v1;
                        let a1024 = 16u8;
                        fixed_u8::bit_and(a1023, a1024)
                    };
                    let a1026 = 16u8;
                    if equal(a1025, a1026) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1027, a1028)?
            };
            nat_add(a1029, a1030)?
        };
        let a1054 = {
            let a1051 = {
                let a1039 = {
                    let a1033 = {
                        let a1031 = v1;
                        let a1032 = 8u8;
                        fixed_u8::bit_and(a1031, a1032)
                    };
                    let a1034 = 8u8;
                    if equal(a1033, a1034) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a1040 = {
                    let a1037 = {
                        let a1035 = v1;
                        let a1036 = 4u8;
                        fixed_u8::bit_and(a1035, a1036)
                    };
                    let a1038 = 4u8;
                    if equal(a1037, a1038) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1039, a1040)?
            };
            let a1052 = {
                let a1049 = {
                    let a1043 = {
                        let a1041 = v1;
                        let a1042 = 2u8;
                        fixed_u8::bit_and(a1041, a1042)
                    };
                    let a1044 = 2u8;
                    if equal(a1043, a1044) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a1050 = {
                    let a1047 = {
                        let a1045 = v1;
                        let a1046 = 1u8;
                        fixed_u8::bit_and(a1045, a1046)
                    };
                    let a1048 = 1u8;
                    if equal(a1047, a1048) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1049, a1050)?
            };
            nat_add(a1051, a1052)?
        };
        nat_add(a1053, a1054)?
    };
    let a1056 = 48u64;
    Ok(nat_sub(a1055, a1056))
}

pub fn f155(v0: u64) -> bool {
    if f119(v0) {
        true
    } else {
        let a1057 = 47u64;
        let a1058 = v0;
        if if nat_lt(a1057, a1058) {
            let a1059 = v0;
            let a1060 = 58u64;
            nat_lt(a1059, a1060)
        } else {
            false
        } {
            true
        } else {
            let a1061 = v0;
            let a1062 = 46u64;
            if nat_eq(a1061, a1062) {
                true
            } else {
                let a1063 = v0;
                let a1064 = 39u64;
                if nat_eq(a1063, a1064) {
                    true
                } else {
                    let a1065 = v0;
                    let a1066 = 47u64;
                    if nat_eq(a1065, a1066) {
                        true
                    } else {
                        let a1067 = v0;
                        let a1068 = 45u64;
                        nat_eq(a1067, a1068)
                    }
                }
            }
        }
    }
}

pub fn f156(v0: u64) -> Bytes {
    let a1069 = v0;
    let a1070 = 34u64;
    if nat_eq(a1069, a1070) {
        f36(Str::lit("\\\""))
    } else {
        let a1071 = v0;
        let a1072 = 92u64;
        if nat_eq(a1071, a1072) {
            f36(Str::lit("\\\\"))
        } else {
            let a1073 = v0;
            let a1074 = 8u64;
            if nat_eq(a1073, a1074) {
                f36(Str::lit("\\b"))
            } else {
                let a1075 = v0;
                let a1076 = 12u64;
                if nat_eq(a1075, a1076) {
                    f36(Str::lit("\\f"))
                } else {
                    let a1077 = v0;
                    let a1078 = 10u64;
                    if nat_eq(a1077, a1078) {
                        f36(Str::lit("\\n"))
                    } else {
                        let a1079 = v0;
                        let a1080 = 13u64;
                        if nat_eq(a1079, a1080) {
                            f36(Str::lit("\\r"))
                        } else {
                            let a1081 = v0;
                            let a1082 = 9u64;
                            if nat_eq(a1081, a1082) {
                                f36(Str::lit("\\t"))
                            } else {
                                f72(f36(Str::lit("\\u00")), f164(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f157(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1083, _) = f49(Fn5::F165(v1, v0), {
        let a1084 = v1;
        let a1085 = v2;
        nat_sub(a1084, a1085)
    }, v2)?;
    Ok(h1083)
}

pub fn f158(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f62(v0.clone(), v1)?;
    let v3: u64 = {
        let a1088 = f62(v0.clone(), {
            let a1086 = v1;
            let a1087 = 1u64;
            nat_add(a1086, a1087)?
        })?;
        let a1089 = 128u64;
        nat_sub(a1088, a1089)
    };
    let v4: u64 = {
        let a1092 = f62(v0.clone(), {
            let a1090 = v1;
            let a1091 = 2u64;
            nat_add(a1090, a1091)?
        })?;
        let a1093 = 128u64;
        nat_sub(a1092, a1093)
    };
    let a1094 = v2;
    let a1095 = 128u64;
    if nat_lt(a1094, a1095) {
        Ok(v2)
    } else {
        let a1096 = v2;
        let a1097 = 224u64;
        if nat_lt(a1096, a1097) {
            let a1102 = {
                let a1100 = {
                    let a1098 = v2;
                    let a1099 = 192u64;
                    nat_sub(a1098, a1099)
                };
                let a1101 = 64u64;
                nat_mul(a1100, a1101)?
            };
            let a1103 = v3;
            nat_add(a1102, a1103)
        } else {
            let a1104 = v2;
            let a1105 = 240u64;
            if nat_lt(a1104, a1105) {
                let a1114 = {
                    let a1108 = {
                        let a1106 = v2;
                        let a1107 = 224u64;
                        nat_sub(a1106, a1107)
                    };
                    let a1109 = 4096u64;
                    nat_mul(a1108, a1109)?
                };
                let a1115 = {
                    let a1112 = {
                        let a1110 = v3;
                        let a1111 = 64u64;
                        nat_mul(a1110, a1111)?
                    };
                    let a1113 = v4;
                    nat_add(a1112, a1113)?
                };
                nat_add(a1114, a1115)
            } else {
                let a1132 = {
                    let a1118 = {
                        let a1116 = v2;
                        let a1117 = 240u64;
                        nat_sub(a1116, a1117)
                    };
                    let a1119 = 262144u64;
                    nat_mul(a1118, a1119)?
                };
                let a1133 = {
                    let a1130 = {
                        let a1120 = v3;
                        let a1121 = 4096u64;
                        nat_mul(a1120, a1121)?
                    };
                    let a1131 = {
                        let a1128 = {
                            let a1122 = v4;
                            let a1123 = 64u64;
                            nat_mul(a1122, a1123)?
                        };
                        let a1129 = {
                            let a1126 = f62(v0, {
                                let a1124 = v1;
                                let a1125 = 3u64;
                                nat_add(a1124, a1125)?
                            })?;
                            let a1127 = 128u64;
                            nat_sub(a1126, a1127)
                        };
                        nat_add(a1128, a1129)?
                    };
                    nat_add(a1130, a1131)?
                };
                nat_add(a1132, a1133)
            }
        }
    }
}

pub fn f159(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a1135 = {
            let a1134 = f166();
            length_bytes(a1134)
        };
        let a1136 = 6u64;
        let a1137 = 0u64;
        nat_quot(a1135, a1136, a1137)
    };
    let v2: u64 = {
        let m1140 = {
            let (h1139, _) = f167(Fn20::F168(v0), 32u64, Adt10::C0(0u64, v1))?;
            h1139
        };
        match m1140 {
            Adt10::C0(h1138, _) => {
                h1138
            }
        }
    };
    let a1141 = v2;
    let a1142 = v1;
    if nat_lt(a1141, a1142) {
        let a1143 = f169(v2, 0u64)?;
        let a1144 = v0;
        Ok(nat_le(a1143, a1144))
    } else {
        Ok(false)
    }
}

pub fn f160(v0: u64) -> Bytes {
    let a1145 = v0;
    let a1146 = 65536u64;
    if nat_lt(a1145, a1146) {
        f72(f36(Str::lit("\\u")), f85(v0))
    } else {
        f72(f36(Str::lit("\\U")), f72(f85({
            let a1147 = v0;
            let a1148 = 65536u64;
            let a1149 = 0u64;
            nat_quot(a1147, a1148, a1149)
        }), f85(v0)))
    }
}

pub fn f161(v0: Fn19, p1154: u64, p1155: (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)) -> R<((List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>), bool)> {
    let m1153 = (p1154, p1155);
    {
        let mut m1153 = m1153;
        loop {
            let step = {
                let (v1, v2) = m1153;
                let m1150 = v1;
                if m1150 == 0 {
                    Err::<(u64, (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)), R<((List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1150 - 1;
                    let m1152 = {
                        let c1151: Fn19 = v0.clone();
                        c1151.apply(v2.clone())?
                    };
                    match m1152 {
                        None => {
                            Err::<(u64, (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)), R<((List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)), R<((List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1153 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f162(v0: (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)) -> R<Option<(List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)>> {
    f170(v0)
}

pub fn f163(v0: u8) -> R<bool> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a1200 = {
            let a1176 = {
                let a1164 = {
                    let a1158 = {
                        let a1156 = v1;
                        let a1157 = 128u8;
                        fixed_u8::bit_and(a1156, a1157)
                    };
                    let a1159 = 128u8;
                    if equal(a1158, a1159) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a1165 = {
                    let a1162 = {
                        let a1160 = v1;
                        let a1161 = 64u8;
                        fixed_u8::bit_and(a1160, a1161)
                    };
                    let a1163 = 64u8;
                    if equal(a1162, a1163) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1164, a1165)?
            };
            let a1177 = {
                let a1174 = {
                    let a1168 = {
                        let a1166 = v1;
                        let a1167 = 32u8;
                        fixed_u8::bit_and(a1166, a1167)
                    };
                    let a1169 = 32u8;
                    if equal(a1168, a1169) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a1175 = {
                    let a1172 = {
                        let a1170 = v1;
                        let a1171 = 16u8;
                        fixed_u8::bit_and(a1170, a1171)
                    };
                    let a1173 = 16u8;
                    if equal(a1172, a1173) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1174, a1175)?
            };
            nat_add(a1176, a1177)?
        };
        let a1201 = {
            let a1198 = {
                let a1186 = {
                    let a1180 = {
                        let a1178 = v1;
                        let a1179 = 8u8;
                        fixed_u8::bit_and(a1178, a1179)
                    };
                    let a1181 = 8u8;
                    if equal(a1180, a1181) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a1187 = {
                    let a1184 = {
                        let a1182 = v1;
                        let a1183 = 4u8;
                        fixed_u8::bit_and(a1182, a1183)
                    };
                    let a1185 = 4u8;
                    if equal(a1184, a1185) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1186, a1187)?
            };
            let a1199 = {
                let a1196 = {
                    let a1190 = {
                        let a1188 = v1;
                        let a1189 = 2u8;
                        fixed_u8::bit_and(a1188, a1189)
                    };
                    let a1191 = 2u8;
                    if equal(a1190, a1191) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a1197 = {
                    let a1194 = {
                        let a1192 = v1;
                        let a1193 = 1u8;
                        fixed_u8::bit_and(a1192, a1193)
                    };
                    let a1195 = 1u8;
                    if equal(a1194, a1195) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1196, a1197)?
            };
            nat_add(a1198, a1199)?
        };
        nat_add(a1200, a1201)?
    };
    let a1202 = 48u64;
    let a1203 = v2;
    if nat_le(a1202, a1203) {
        let a1204 = v2;
        let a1205 = 57u64;
        Ok(nat_le(a1204, a1205))
    } else {
        Ok(false)
    }
}

pub fn f164(v0: u64) -> Bytes {
    f72(f101(v0, 16u64), f102(v0))
}

pub fn f165(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f171(v1, v0, v2)
}

pub fn f166() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f167(v0: Fn20, p1210: u64, p1211: Adt10) -> R<(Adt10, bool)> {
    let m1209 = (p1210, p1211);
    {
        let mut m1209 = m1209;
        loop {
            let step = {
                let (v1, v2) = m1209;
                let m1206 = v1;
                if m1206 == 0 {
                    Err::<(u64, Adt10), R<(Adt10, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1206 - 1;
                    let m1208 = {
                        let c1207: Fn20 = v0.clone();
                        c1207.apply(v2.clone())?
                    };
                    match m1208 {
                        None => {
                            Err::<(u64, Adt10), R<(Adt10, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt10), R<(Adt10, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1209 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f168(v0: u64, v1: Adt10) -> R<Option<Adt10>> {
    f172(v0, v1)
}

pub fn f169(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a1214 = {
            let a1212 = v0;
            let a1213 = 6u64;
            nat_mul(a1212, a1213)?
        };
        let a1215 = v1;
        nat_add(a1214, a1215)?
    };
    let a1226 = {
        let a1216 = f62(f166(), v2)?;
        let a1217 = 65536u64;
        nat_mul(a1216, a1217)?
    };
    let a1227 = {
        let a1224 = {
            let a1220 = f62(f166(), {
                let a1218 = v2;
                let a1219 = 1u64;
                nat_add(a1218, a1219)?
            })?;
            let a1221 = 256u64;
            nat_mul(a1220, a1221)?
        };
        let a1225 = f62(f166(), {
            let a1222 = v2;
            let a1223 = 2u64;
            nat_add(a1222, a1223)?
        })?;
        nat_add(a1224, a1225)?
    };
    nat_add(a1226, a1227)
}

pub fn f170(v0: (List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)) -> R<Option<(List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)>> {
    let v1: List<List<(Bytes, Adt8)>> = {
        let (h1228, _) = v0;
        h1228
    };
    let v2: List<List<(Bytes, Adt8)>> = {
        let (_, h1229) = v0;
        h1229
    };
    let m1230 = v1;
    match m1230.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Adt8)>>, List<List<(Bytes, Adt8)>>)>)
        }
        Some((v3, v4)) => {
            let m1231 = v4;
            match m1231.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Adt8)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f173(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f171(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1232 = v2;
    let a1233 = v1;
    if nat_lt(a1232, a1233) {
        if f174(f62(v0, v2)?) {
            Ok(Some({
                let a1234 = v2;
                let a1235 = 1u64;
                nat_add(a1234, a1235)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f172(v0: u64, v1: Adt10) -> R<Option<Adt10>> {
    let v2: u64 = match v1.clone() {
        Adt10::C0(h1236, _) => {
            h1236
        }
    };
    let v3: u64 = match v1 {
        Adt10::C0(_, h1237) => {
            h1237
        }
    };
    let a1238 = v2;
    let a1239 = v3;
    if nat_lt(a1238, a1239) {
        let v4: u64 = {
            let a1242 = {
                let a1240 = v2;
                let a1241 = v3;
                nat_add(a1240, a1241)?
            };
            let a1243 = 2u64;
            let a1244 = 0u64;
            nat_quot(a1242, a1243, a1244)
        };
        let a1245 = f169(v4, 3u64)?;
        let a1246 = v0;
        if nat_lt(a1245, a1246) {
            Ok(Some(Adt10::C0({
                let a1247 = v4;
                let a1248 = 1u64;
                nat_add(a1247, a1248)?
            }, v3)))
        } else {
            Ok(Some(Adt10::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt10>)
    }
}

pub fn f173(v0: List<(Bytes, Adt8)>, v1: List<(Bytes, Adt8)>) -> R<List<(Bytes, Adt8)>> {
    let v2: u64 = {
        let a1253 = {
            let a1251 = {
                let a1249 = v0.clone();
                length_list(a1249)
            };
            let a1252 = {
                let a1250 = v1.clone();
                length_list(a1250)
            };
            nat_add(a1251, a1252)?
        };
        let a1254 = 1u64;
        nat_add(a1253, a1254)?
    };
    Ok(f127({
        let (_, h1255) = {
            let (_, h1256) = {
                let (h1257, _) = f175(Fn21::F176, v2, (v0, (v1, List::<(Bytes, Adt8)>::nil())));
                h1257
            };
            h1256
        };
        h1255
    }))
}

pub fn f174(v0: u64) -> bool {
    let a1258 = v0;
    let a1259 = 32u64;
    if nat_lt(a1258, a1259) {
        false
    } else {
        let a1260 = v0;
        let a1261 = 127u64;
        if nat_lt(a1260, a1261) {
            let a1262 = v0;
            let a1263 = 34u64;
            if nat_eq(a1262, a1263) {
                false
            } else {
                let a1264 = v0;
                let a1265 = 92u64;
                if nat_eq(a1264, a1265) {
                    false
                } else {
                    let a1268 = {
                        let a1266 = v0;
                        let a1267 = 37u64;
                        nat_eq(a1266, a1267)
                    };
                    bool_not(a1268)
                }
            }
        } else {
            false
        }
    }
}

pub fn f175(v0: Fn21, p1273: u64, p1274: (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))) -> ((List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>)), bool) {
    let m1272 = (p1273, p1274);
    {
        let mut m1272 = m1272;
        loop {
            let step = {
                let (v1, v2) = m1272;
                let m1269 = v1;
                if m1269 == 0 {
                    Err::<(u64, (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))), ((List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>)), bool)>((v2, false))
                } else {
                    let v3 = m1269 - 1;
                    let m1271 = {
                        let c1270: Fn21 = v0.clone();
                        c1270.apply(v2.clone())
                    };
                    match m1271 {
                        None => {
                            Err::<(u64, (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))), ((List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>)), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))), ((List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>)), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1272 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f176(v0: (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))) -> Option<(List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))> {
    f177(v0)
}

pub fn f177(v0: (List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))) -> Option<(List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))> {
    let v1: List<(Bytes, Adt8)> = {
        let (h1275, _) = v0.clone();
        h1275
    };
    let v2: List<(Bytes, Adt8)> = {
        let (h1276, _) = {
            let (_, h1277) = v0.clone();
            h1277
        };
        h1276
    };
    let v3: List<(Bytes, Adt8)> = {
        let (_, h1278) = {
            let (_, h1279) = v0;
            h1279
        };
        h1278
    };
    let m1280 = v1.clone();
    match m1280.uncons() {
        None => {
            let m1281 = v2;
            match m1281.uncons() {
                None => {
                    None::<(List<(Bytes, Adt8)>, (List<(Bytes, Adt8)>, List<(Bytes, Adt8)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Adt8)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m1282 = v2.clone();
            match m1282.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Adt8)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f178({
                        let (h1283, _) = v8.clone();
                        h1283
                    }, {
                        let (h1284, _) = v6.clone();
                        h1284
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

pub fn f178(v0: Bytes, v1: Bytes) -> bool {
    let a1289 = {
        let a1285 = v0;
        let a1286 = v1;
        compare_bytes(a1285, a1286)
    };
    let a1290 = {
        let a1287 = Bytes::lit(&[]);
        let a1288 = Bytes::lit(&[0x01]);
        compare_bytes(a1287, a1288)
    };
    equal(a1289, a1290)
}

pub fn run(p0: Bytes) -> R<Result<List<(u64, u64)>, Adt0>> {
    f0(p0)
}
