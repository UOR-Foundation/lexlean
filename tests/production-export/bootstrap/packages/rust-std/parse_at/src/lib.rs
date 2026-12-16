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
    C0(bool),
    C1(bool, u64),
    C2(Bytes),
    C3(std::rc::Rc<Adt0>),
    C4(std::rc::Rc<Adt0>),
    C5,
    C6(std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
    C7(Bytes, std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
}

#[derive(Clone)]
pub enum Adt1 {
    C0(u64, Bytes),
}

#[derive(Clone)]
pub enum Adt2 {
    C0,
    C1,
    C2,
    C3,
    C4(std::rc::Rc<Adt0>),
    C5,
}

#[derive(Clone)]
pub enum Adt3 {
    C0(std::rc::Rc<Adt4>, u64, u64),
}

#[derive(Clone)]
pub enum Adt4 {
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
pub enum Adt5 {
    C0(u64, List<Adt3>, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(u64, List<Adt7>, std::rc::Rc<Adt0>, u64, u64, std::rc::Rc<Adt2>, u64, Option<Adt1>, List<(u64, u64)>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(u64, u64, u64, u64, Bytes, std::rc::Rc<Adt2>, Option<Adt0>, List<Adt0>, List<(Bytes, Adt0)>, std::rc::Rc<Adt0>, std::rc::Rc<Adt0>, List<(u64, u64)>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(std::rc::Rc<Adt0>, Option<Adt0>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(u64, List<Bytes>, bool, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt10 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(Bytes, std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(std::rc::Rc<Adt0>, u64, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(u64, u64, u64, List<Adt14>, std::rc::Rc<Adt0>, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(List<Adt0>),
    C1(Bytes, u64, List<(Bytes, Adt0)>),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(List<Adt0>, u64, bool, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt16 {
    C0(std::rc::Rc<Adt0>, List<Adt0>),
}

#[derive(Clone)]
pub enum Adt17 {
    C0(u64, List<Bytes>),
}

#[derive(Clone)]
pub enum Adt18 {
    C0(std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
}

#[derive(Clone)]
pub enum Adt19 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Fn0 {
    F8(u64, Bytes),
}

impl Fn0 {
    pub fn apply(&self, p0: Adt5) -> R<Option<Adt5>> {
        match self {
            Fn0::F8(k0, k1) => f8(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F15(std::rc::Rc<Adt0>, u64, List<Adt3>),
}

impl Fn1 {
    pub fn apply(&self, p0: Adt6) -> R<Option<Adt6>> {
        match self {
            Fn1::F15(k0, k1, k2) => f15((**k0).clone(), *k1, k2.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F18,
}

impl Fn2 {
    pub fn apply(&self, p0: List<Adt3>, p1: Adt3) -> List<Adt3> {
        match self {
            Fn2::F18 => f18(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F21(Bytes),
}

impl Fn3 {
    pub fn apply(&self, p0: Adt8) -> Option<Adt8> {
        match self {
            Fn3::F21(k0) => f21(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F33(std::rc::Rc<Adt0>),
}

impl Fn4 {
    pub fn apply(&self, p0: Adt0) -> R<Option<Adt0>> {
        match self {
            Fn4::F33(k0) => f33((**k0).clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F52(Bytes),
}

impl Fn5 {
    pub fn apply(&self, p0: Adt10) -> R<Option<Adt10>> {
        match self {
            Fn5::F52(k0) => f52(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F67(u64, Bytes),
}

impl Fn6 {
    pub fn apply(&self, p0: Adt9) -> R<Option<Adt9>> {
        match self {
            Fn6::F67(k0, k1) => f67(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F71(u64, Bytes),
    F180(Bytes),
    F181(Bytes),
    F194(Bytes),
    F210(u64, Bytes),
    F270(u64, Bytes),
    F286(Bytes),
    F296(Bytes),
}

impl Fn7 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn7::F71(k0, k1) => f71(*k0, k1.clone(), p0),
            Fn7::F180(k0) => f180(k0.clone(), p0),
            Fn7::F181(k0) => f181(k0.clone(), p0),
            Fn7::F194(k0) => f194(k0.clone(), p0),
            Fn7::F210(k0, k1) => f210(*k0, k1.clone(), p0),
            Fn7::F270(k0, k1) => f270(*k0, k1.clone(), p0),
            Fn7::F286(k0) => f286(k0.clone(), p0),
            Fn7::F296(k0) => f296(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F130,
}

impl Fn8 {
    pub fn apply(&self, p0: List<Bytes>) -> Option<List<Bytes>> {
        match self {
            Fn8::F130 => f130(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F132,
}

impl Fn9 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> List<Bytes> {
        match self {
            Fn9::F132 => f132(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F146(Bytes),
}

impl Fn10 {
    pub fn apply(&self, p0: bool, p1: Bytes) -> bool {
        match self {
            Fn10::F146(k0) => f146(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F159(u64, List<Adt3>),
}

impl Fn11 {
    pub fn apply(&self, p0: Adt13) -> R<Option<Adt13>> {
        match self {
            Fn11::F159(k0, k1) => f159(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F161(Bytes),
}

impl Fn12 {
    pub fn apply(&self, p0: bool, p1: (Bytes, Adt0)) -> bool {
        match self {
            Fn12::F161(k0) => f161(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F168(u64, List<Adt3>),
    F223(u64, List<Adt3>, Bytes),
}

impl Fn13 {
    pub fn apply(&self, p0: Adt15) -> R<Option<Adt15>> {
        match self {
            Fn13::F168(k0, k1) => f168(*k0, k1.clone(), p0),
            Fn13::F223(k0, k1, k2) => f223(*k0, k1.clone(), k2.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F178,
}

impl Fn14 {
    pub fn apply(&self, p0: Adt0, p1: Adt0) -> Adt0 {
        match self {
            Fn14::F178 => f178(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F184(Bytes, std::rc::Rc<Adt0>),
}

impl Fn15 {
    pub fn apply(&self, p0: Option<Adt0>, p1: Adt0) -> R<Option<Adt0>> {
        match self {
            Fn15::F184(k0, k1) => f184(k0.clone(), (**k1).clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F187(std::rc::Rc<Adt0>),
    F238(Bytes),
}

impl Fn16 {
    pub fn apply(&self, p0: bool, p1: Adt0) -> R<bool> {
        match self {
            Fn16::F187(k0) => f187((**k0).clone(), p0, p1),
            Fn16::F238(k0) => Ok(f238(k0.clone(), p0, p1)),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F197,
}

impl Fn17 {
    pub fn apply(&self, p0: Adt0, p1: (Bytes, Adt0)) -> Adt0 {
        match self {
            Fn17::F197 => f197(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F201,
}

impl Fn18 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>, p1: (Bytes, Adt0)) -> List<List<(Bytes, Adt0)>> {
        match self {
            Fn18::F201 => f201(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F203,
}

impl Fn19 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
        match self {
            Fn19::F203 => f203(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn20 {
    F212,
}

impl Fn20 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn20::F212 => f212(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn21 {
    F219,
}

impl Fn21 {
    pub fn apply(&self, p0: Adt16) -> Option<Adt16> {
        match self {
            Fn21::F219 => f219(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn22 {
    F222(u64, Bytes),
}

impl Fn22 {
    pub fn apply(&self, p0: Adt17) -> R<Option<Adt17>> {
        match self {
            Fn22::F222(k0, k1) => f222(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn23 {
    F227,
}

impl Fn23 {
    pub fn apply(&self, p0: List<(Bytes, Adt0)>, p1: (Bytes, Adt0)) -> List<(Bytes, Adt0)> {
        match self {
            Fn23::F227 => f227(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn24 {
    F229,
}

impl Fn24 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>, p1: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
        match self {
            Fn24::F229 => f229(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn25 {
    F240,
}

impl Fn25 {
    pub fn apply(&self, p0: List<Adt0>, p1: Adt0) -> List<Adt0> {
        match self {
            Fn25::F240 => f240(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn26 {
    F267,
}

impl Fn26 {
    pub fn apply(&self, p0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
        match self {
            Fn26::F267 => f267(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn27 {
    F273(u64),
}

impl Fn27 {
    pub fn apply(&self, p0: Adt19) -> R<Option<Adt19>> {
        match self {
            Fn27::F273(k0) => f273(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn28 {
    F289(Bytes),
}

impl Fn28 {
    pub fn apply(&self, p0: (u64, u64)) -> R<Option<(u64, u64)>> {
        match self {
            Fn28::F289(k0) => f289(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn29 {
    F291,
}

impl Fn29 {
    pub fn apply(&self, p0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
        match self {
            Fn29::F291 => f291(p0),
        }
    }
}

pub fn f0(v0: Adt0, v1: Bytes, v2: u64) -> R<Result<Adt0, Adt1>> {
    let m1 = f1(v1.clone())?;
    match m1 {
        Ok(v3) => {
            let v4: Adt2 = f2(v0.clone(), v2)?;
            Ok(f3(f4(v3, {
                let a2 = v1;
                length_bytes(a2)
            }, v0, f5(f6(0u64, 1u64), v4.clone(), None::<Adt0>, List::<(Bytes, Adt0)>::nil()), v4)?))
        }
        Err(v5) => {
            Ok(Err::<Adt0, Adt1>(v5))
        }
    }
}

pub fn f1(v0: Bytes) -> R<Result<List<Adt3>, Adt1>> {
    let v1: u64 = {
        let a3 = v0.clone();
        length_bytes(a3)
    };
    let v2: Adt5 = {
        let (h4, _) = f7(Fn0::F8(v1, v0), {
            let a5 = v1;
            let a6 = 1u64;
            nat_add(a5, a6)?
        }, Adt5::C0(0u64, List::<Adt3>::nil(), None::<Adt1>))?;
        h4
    };
    let m8 = match v2.clone() {
        Adt5::C0(_, _, h7) => {
            h7
        }
    };
    match m8 {
        None => {
            Ok(Ok::<List<Adt3>, Adt1>(f9(match v2 {
                Adt5::C0(_, h9, _) => {
                    h9
                }
            })))
        }
        Some(v3) => {
            Ok(Err::<List<Adt3>, Adt1>(v3))
        }
    }
}

pub fn f2(v0: Adt0, v1: u64) -> R<Adt2> {
    let a10 = v1;
    let a11 = 0u64;
    if nat_eq(a10, a11) {
        let m12 = f10(v0.clone(), f11(Str::lit("properties")));
        match m12 {
            None => {
                Ok(Adt2::C5)
            }
            Some(v2) => {
                let m13 = f10(v2, f11(Str::lit("declarations")));
                match m13 {
                    None => {
                        Ok(Adt2::C5)
                    }
                    Some(v3) => {
                        f12(v0, v3)
                    }
                }
            }
        }
    } else {
        let a14 = v1;
        let a15 = 1u64;
        if nat_eq(a14, a15) {
            Ok(Adt2::C0)
        } else {
            let a16 = v1;
            let a17 = 2u64;
            if nat_eq(a16, a17) {
                Ok(Adt2::C1)
            } else {
                let m18 = f13(v0, f11(Str::lit("proof")));
                match m18 {
                    None => {
                        Ok(Adt2::C5)
                    }
                    Some(v4) => {
                        Ok(Adt2::C4(std::rc::Rc::new(v4)))
                    }
                }
            }
        }
    }
}

pub fn f3(v0: Adt6) -> Result<Adt0, Adt1> {
    let m20 = match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h19, _) => {
            h19
        }
    };
    match m20 {
        None => {
            let a22 = match v0.clone() {
                Adt6::C0(_, _, _, h21, _, _, _, _, _) => {
                    h21
                }
            };
            let a23 = 9u64;
            if nat_eq(a22, a23) {
                Ok::<Adt0, Adt1>(match v0 {
                    Adt6::C0(_, _, h24, _, _, _, _, _, _) => {
                        (*h24).clone()
                    }
                })
            } else {
                Err::<Adt0, Adt1>(Adt1::C0(0u64, f11(Str::lit("the reader ran out of steps"))))
            }
        }
        Some(v1) => {
            Err::<Adt0, Adt1>(v1)
        }
    }
}

pub fn f4(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt7, v4: Adt2) -> R<Adt6> {
    let v5: Adt6 = Adt6::C0(0u64, List::cons(v3, List::<Adt7>::nil()), std::rc::Rc::new(Adt0::C5), 0u64, 0u64, std::rc::Rc::new(v4), 1u64, None::<Adt1>, List::<(u64, u64)>::nil());
    let (h25, _) = f14(Fn1::F15(std::rc::Rc::new(v2), v1, v0.clone()), {
        let a29 = {
            let a27 = {
                let a26 = v0;
                length_list(a26)
            };
            let a28 = 16u64;
            nat_mul(a27, a28)?
        };
        let a30 = 64u64;
        nat_add(a29, a30)?
    }, v5)?;
    Ok(h25)
}

pub fn f5(v0: Adt7, v1: Adt2, v2: Option<Adt0>, v3: List<(Bytes, Adt0)>) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h31, _, _, _, _, _, _, _, _, _, _, _) => {
            h31
        }
    }, match v0.clone() {
        Adt7::C0(_, h32, _, _, _, _, _, _, _, _, _, _) => {
            h32
        }
    }, match v0.clone() {
        Adt7::C0(_, _, h33, _, _, _, _, _, _, _, _, _) => {
            h33
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, h34, _, _, _, _, _, _, _, _) => {
            h34
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, h35, _, _, _, _, _, _, _) => {
            h35
        }
    }, std::rc::Rc::new(v1), v2, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h36, _, _, _, _) => {
            h36
        }
    }, v3, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, h37, _, _) => {
            (*h37).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, h38, _) => {
            (*h38).clone()
        }
    }), match v0 {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h39) => {
            h39
        }
    })
}

pub fn f6(v0: u64, v1: u64) -> Adt7 {
    Adt7::C0(v0, 0u64, v1, 0u64, f11(Str::lit("")), std::rc::Rc::new(Adt2::C5), None::<Adt0>, List::<Adt0>::nil(), List::<(Bytes, Adt0)>::nil(), std::rc::Rc::new(Adt0::C5), std::rc::Rc::new(Adt0::C5), List::<(u64, u64)>::nil())
}

pub fn f7(v0: Fn0, p44: u64, p45: Adt5) -> R<(Adt5, bool)> {
    let m43 = (p44, p45);
    {
        let mut m43 = m43;
        loop {
            let step = {
                let (v1, v2) = m43;
                let m40 = v1;
                if m40 == 0 {
                    Err::<(u64, Adt5), R<(Adt5, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m40 - 1;
                    let m42 = {
                        let c41: Fn0 = v0.clone();
                        c41.apply(v2.clone())?
                    };
                    match m42 {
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
                Ok(next) => { m43 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(v0: u64, v1: Bytes, v2: Adt5) -> R<Option<Adt5>> {
    f16(v1, v0, v2)
}

pub fn f9(v0: List<Adt3>) -> List<Adt3> {
    f17(Fn2::F18, List::<Adt3>::nil(), v0)
}

pub fn f10(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m46 = f19(v0);
    match m46 {
        None => {
            None::<Adt0>
        }
        Some(v2) => {
            let m49 = {
                let (h48, _) = f20(Fn3::F21(v1), 1000000u64, Adt8::C0(std::rc::Rc::new(v2), None::<Adt0>));
                h48
            };
            match m49 {
                Adt8::C0(_, h47) => {
                    h47
                }
            }
        }
    }
}

pub fn f11(v0: Str) -> Bytes {
    let a50 = v0;
    utf8_encode(a50)
}

pub fn f12(v0: Adt0, v1: Adt0) -> R<Adt2> {
    let m51 = f10(f22(v0.clone(), v1)?, f11(Str::lit("items")));
    match m51 {
        None => {
            Ok(Adt2::C5)
        }
        Some(v2) => {
            f23(v0, v2)
        }
    }
}

pub fn f13(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m52 = f10(v0, f11(Str::lit("$defs")));
    match m52 {
        None => {
            None::<Adt0>
        }
        Some(v2) => {
            f10(v2, v1)
        }
    }
}

pub fn f14(v0: Fn1, p57: u64, p58: Adt6) -> R<(Adt6, bool)> {
    let m56 = (p57, p58);
    {
        let mut m56 = m56;
        loop {
            let step = {
                let (v1, v2) = m56;
                let m53 = v1;
                if m53 == 0 {
                    Err::<(u64, Adt6), R<(Adt6, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m53 - 1;
                    let m55 = {
                        let c54: Fn1 = v0.clone();
                        c54.apply(v2.clone())?
                    };
                    match m55 {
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
                Ok(next) => { m56 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f15(v0: Adt0, v1: u64, v2: List<Adt3>, v3: Adt6) -> R<Option<Adt6>> {
    f24(v2, v1, v0, v3)
}

pub fn f16(v0: Bytes, v1: u64, v2: Adt5) -> R<Option<Adt5>> {
    let m60 = match v2.clone() {
        Adt5::C0(_, _, h59) => {
            h59
        }
    };
    match m60 {
        None => {
            let v4: u64 = match v2.clone() {
                Adt5::C0(h61, _, _) => {
                    h61
                }
            };
            let a62 = v4;
            let a63 = v1;
            if nat_lt(a62, a63) {
                let v5: u64 = f25(v0.clone(), v4)?;
                let a64 = 0u64;
                let a65 = v5;
                if nat_lt(a64, a65) {
                    Ok(Some(Adt5::C0({
                        let a66 = v4;
                        let a67 = v5;
                        nat_add(a66, a67)?
                    }, match v2 {
                        Adt5::C0(_, h68, _) => {
                            h68
                        }
                    }, None::<Adt1>)))
                } else {
                    if f26(v0.clone(), v4, 123u8) {
                        Ok(f27(v2, Adt4::C0, {
                            let a69 = v4;
                            let a70 = 1u64;
                            nat_add(a69, a70)?
                        }))
                    } else {
                        if f26(v0.clone(), v4, 125u8) {
                            Ok(f27(v2, Adt4::C1, {
                                let a71 = v4;
                                let a72 = 1u64;
                                nat_add(a71, a72)?
                            }))
                        } else {
                            if f26(v0.clone(), v4, 91u8) {
                                Ok(f27(v2, Adt4::C2, {
                                    let a73 = v4;
                                    let a74 = 1u64;
                                    nat_add(a73, a74)?
                                }))
                            } else {
                                if f26(v0.clone(), v4, 93u8) {
                                    Ok(f27(v2, Adt4::C3, {
                                        let a75 = v4;
                                        let a76 = 1u64;
                                        nat_add(a75, a76)?
                                    }))
                                } else {
                                    if f26(v0.clone(), v4, 40u8) {
                                        Ok(f27(v2, Adt4::C4, {
                                            let a77 = v4;
                                            let a78 = 1u64;
                                            nat_add(a77, a78)?
                                        }))
                                    } else {
                                        if f26(v0.clone(), v4, 41u8) {
                                            Ok(f27(v2, Adt4::C5, {
                                                let a79 = v4;
                                                let a80 = 1u64;
                                                nat_add(a79, a80)?
                                            }))
                                        } else {
                                            if f26(v0.clone(), v4, 44u8) {
                                                Ok(f27(v2, Adt4::C6, {
                                                    let a81 = v4;
                                                    let a82 = 1u64;
                                                    nat_add(a81, a82)?
                                                }))
                                            } else {
                                                if f26(v0.clone(), v4, 59u8) {
                                                    Ok(f27(v2, Adt4::C10, {
                                                        let a83 = v4;
                                                        let a84 = 1u64;
                                                        nat_add(a83, a84)?
                                                    }))
                                                } else {
                                                    if f26(v0.clone(), v4, 58u8) {
                                                        f28(v0, v2)
                                                    } else {
                                                        if f26(v0.clone(), v4, 34u8) {
                                                            f29(v0, v1, v2)
                                                        } else {
                                                            f30(v0, v1, v2)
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
                Ok(None::<Adt5>)
            }
        }
        Some(_) => {
            Ok(None::<Adt5>)
        }
    }
}

pub fn f17(v0: Fn2, p88: List<Adt3>, p89: List<Adt3>) -> List<Adt3> {
    let m87 = (p88, p89);
    {
        let mut m87 = m87;
        loop {
            let step = {
                let (v1, v2) = m87;
                let m85 = v2;
                match m85.uncons() {
                    None => {
                        Err::<(List<Adt3>, List<Adt3>), List<Adt3>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt3>, List<Adt3>), List<Adt3>>(({
                            let c86: Fn2 = v0.clone();
                            c86.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m87 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f18(v0: List<Adt3>, v1: Adt3) -> List<Adt3> {
    List::cons(v1, v0)
}

pub fn f19(v0: Adt0) -> Option<Adt0> {
    let m90 = v0;
    match m90 {
        Adt0::C0(_) => {
            None::<Adt0>
        }
        Adt0::C1(_, _) => {
            None::<Adt0>
        }
        Adt0::C2(_) => {
            None::<Adt0>
        }
        Adt0::C3(_) => {
            None::<Adt0>
        }
        Adt0::C4(r91) => {
            let v1 = (*r91).clone();
            Some(v1)
        }
        Adt0::C5 => {
            None::<Adt0>
        }
        Adt0::C6(_, _) => {
            None::<Adt0>
        }
        Adt0::C7(_, _, _) => {
            None::<Adt0>
        }
    }
}

pub fn f20(v0: Fn3, p96: u64, p97: Adt8) -> (Adt8, bool) {
    let m95 = (p96, p97);
    {
        let mut m95 = m95;
        loop {
            let step = {
                let (v1, v2) = m95;
                let m92 = v1;
                if m92 == 0 {
                    Err::<(u64, Adt8), (Adt8, bool)>((v2, false))
                } else {
                    let v3 = m92 - 1;
                    let m94 = {
                        let c93: Fn3 = v0.clone();
                        c93.apply(v2.clone())
                    };
                    match m94 {
                        None => {
                            Err::<(u64, Adt8), (Adt8, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt8), (Adt8, bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m95 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f21(v0: Bytes, v1: Adt8) -> Option<Adt8> {
    f31(v0, v1)
}

pub fn f22(v0: Adt0, v1: Adt0) -> R<Adt0> {
    let (h98, _) = f32(Fn4::F33(std::rc::Rc::new(v0)), 4096u64, v1)?;
    Ok(h98)
}

pub fn f23(v0: Adt0, v1: Adt0) -> R<Adt2> {
    let m99 = f34(f10(v1.clone(), f11(Str::lit("$ref"))));
    match m99 {
        None => {
            Ok(Adt2::C4(std::rc::Rc::new(v1)))
        }
        Some(v2) => {
            let v3: Bytes = f35(v2)?;
            if f36(v3.clone(), f11(Str::lit("term"))) {
                Ok(Adt2::C0)
            } else {
                if f36(v3.clone(), f11(Str::lit("type"))) {
                    Ok(Adt2::C1)
                } else {
                    if f36(v3.clone(), f11(Str::lit("member"))) {
                        Ok(Adt2::C2)
                    } else {
                        if f36(v3, f11(Str::lit("parameter"))) {
                            Ok(Adt2::C3)
                        } else {
                            Ok(Adt2::C4(std::rc::Rc::new(f22(v0, v1)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f24(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt6) -> R<Option<Adt6>> {
    let m101 = match v3.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h100, _) => {
            h100
        }
    };
    match m101 {
        None => {
            let v5: u64 = match v3.clone() {
                Adt6::C0(_, _, _, h102, _, _, _, _, _) => {
                    h102
                }
            };
            let a103 = v5;
            let a104 = 9u64;
            if nat_eq(a103, a104) {
                Ok(None::<Adt6>)
            } else {
                Ok(Some({
                    let a105 = v5;
                    let a106 = 0u64;
                    if nat_eq(a105, a106) {
                        f37(v0, v1, v2, v3)?
                    } else {
                        f38(v0, v1, v2, v3)?
                    }
                }))
            }
        }
        Some(_) => {
            Ok(None::<Adt6>)
        }
    }
}

pub fn f25(v0: Bytes, v1: u64) -> R<u64> {
    if if f39(v0.clone(), v1, 9u8, 13u8) {
        true
    } else {
        f40(v0.clone(), v1, 32u8)
    } {
        Ok(1u64)
    } else {
        if f40(v0.clone(), v1, 194u8) {
            if if f40(v0.clone(), {
                let a107 = v1;
                let a108 = 1u64;
                nat_add(a107, a108)?
            }, 133u8) {
                true
            } else {
                f40(v0, {
                    let a109 = v1;
                    let a110 = 1u64;
                    nat_add(a109, a110)?
                }, 160u8)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            if f40(v0.clone(), v1, 225u8) {
                if if f40(v0.clone(), {
                    let a111 = v1;
                    let a112 = 1u64;
                    nat_add(a111, a112)?
                }, 154u8) {
                    f40(v0, {
                        let a113 = v1;
                        let a114 = 2u64;
                        nat_add(a113, a114)?
                    }, 128u8)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                if f40(v0.clone(), v1, 226u8) {
                    if f40(v0.clone(), {
                        let a115 = v1;
                        let a116 = 1u64;
                        nat_add(a115, a116)?
                    }, 128u8) {
                        if if f39(v0.clone(), {
                            let a117 = v1;
                            let a118 = 2u64;
                            nat_add(a117, a118)?
                        }, 128u8, 138u8) {
                            true
                        } else {
                            if f40(v0.clone(), {
                                let a119 = v1;
                                let a120 = 2u64;
                                nat_add(a119, a120)?
                            }, 168u8) {
                                true
                            } else {
                                if f40(v0.clone(), {
                                    let a121 = v1;
                                    let a122 = 2u64;
                                    nat_add(a121, a122)?
                                }, 169u8) {
                                    true
                                } else {
                                    f40(v0, {
                                        let a123 = v1;
                                        let a124 = 2u64;
                                        nat_add(a123, a124)?
                                    }, 175u8)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        if if f40(v0.clone(), {
                            let a125 = v1;
                            let a126 = 1u64;
                            nat_add(a125, a126)?
                        }, 129u8) {
                            f40(v0, {
                                let a127 = v1;
                                let a128 = 2u64;
                                nat_add(a127, a128)?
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
                    if f40(v0.clone(), v1, 227u8) {
                        if if f40(v0.clone(), {
                            let a129 = v1;
                            let a130 = 1u64;
                            nat_add(a129, a130)?
                        }, 128u8) {
                            f40(v0, {
                                let a131 = v1;
                                let a132 = 2u64;
                                nat_add(a131, a132)?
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

pub fn f26(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m133 = f41(v0, v1);
    match m133 {
        None => {
            false
        }
        Some(v3) => {
            let a134 = v3;
            let a135 = v2;
            equal(a134, a135)
        }
    }
}

pub fn f27(v0: Adt5, v1: Adt4, v2: u64) -> Option<Adt5> {
    Some(Adt5::C0(v2, List::cons(Adt3::C0(std::rc::Rc::new(v1), match v0.clone() {
        Adt5::C0(h136, _, _) => {
            h136
        }
    }, v2), match v0 {
        Adt5::C0(_, h137, _) => {
            h137
        }
    }), None::<Adt1>))
}

pub fn f28(v0: Bytes, v1: Adt5) -> R<Option<Adt5>> {
    let v2: u64 = match v1.clone() {
        Adt5::C0(h138, _, _) => {
            h138
        }
    };
    if f26(v0.clone(), {
        let a139 = v2;
        let a140 = 1u64;
        nat_add(a139, a140)?
    }, 61u8) {
        Ok(f27(v1, Adt4::C8, {
            let a141 = v2;
            let a142 = 2u64;
            nat_add(a141, a142)?
        }))
    } else {
        if f26(v0, {
            let a143 = v2;
            let a144 = 1u64;
            nat_add(a143, a144)?
        }, 58u8) {
            Ok(f27(v1, Adt4::C9, {
                let a145 = v2;
                let a146 = 2u64;
                nat_add(a145, a146)?
            }))
        } else {
            Ok(f27(v1, Adt4::C7, {
                let a147 = v2;
                let a148 = 1u64;
                nat_add(a147, a148)?
            }))
        }
    }
}

pub fn f29(v0: Bytes, v1: u64, v2: Adt5) -> R<Option<Adt5>> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h149, _, _) => {
            h149
        }
    };
    let v4: Adt9 = f42(v0, v1, v3)?;
    let m151 = match v4.clone() {
        Adt9::C0(_, _, _, h150) => {
            h150
        }
    };
    match m151 {
        None => {
            if match v4.clone() {
                Adt9::C0(_, _, h153, _) => {
                    h153
                }
            } {
                Ok(f27(v2, Adt4::C11(f43(match v4.clone() {
                    Adt9::C0(_, h154, _, _) => {
                        h154
                    }
                })), match v4 {
                    Adt9::C0(h155, _, _, _) => {
                        h155
                    }
                }))
            } else {
                Ok(Some(Adt5::C0(v3, match v2 {
                    Adt5::C0(_, h156, _) => {
                        h156
                    }
                }, Some(f44(v3, f45(Str::lit("unterminated string")))))))
            }
        }
        Some(v5) => {
            Ok(Some(Adt5::C0(v3, match v2 {
                Adt5::C0(_, h152, _) => {
                    h152
                }
            }, Some(v5))))
        }
    }
}

pub fn f30(v0: Bytes, v1: u64, v2: Adt5) -> R<Option<Adt5>> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h157, _, _) => {
            h157
        }
    };
    let v4: u64 = f46(v0.clone(), v1, v3)?;
    Ok(f27(v2, Adt4::C12(f47(v0, v3, {
        let a158 = v4;
        let a159 = v3;
        nat_sub(a158, a159)
    })), v4))
}

pub fn f31(v0: Bytes, v1: Adt8) -> Option<Adt8> {
    let m161 = match v1.clone() {
        Adt8::C0(_, h160) => {
            h160
        }
    };
    match m161 {
        None => {
            let m163 = f48(match v1 {
                Adt8::C0(h162, _) => {
                    (*h162).clone()
                }
            });
            match m163 {
                None => {
                    None::<Adt8>
                }
                Some(v3) => {
                    if f36(match v3.clone() {
                        Adt11::C0(h164, _, _) => {
                            h164
                        }
                    }, v0) {
                        Some(Adt8::C0(std::rc::Rc::new(Adt0::C5), Some(match v3 {
                            Adt11::C0(_, h165, _) => {
                                (*h165).clone()
                            }
                        })))
                    } else {
                        Some(Adt8::C0(std::rc::Rc::new(match v3 {
                            Adt11::C0(_, _, h166) => {
                                (*h166).clone()
                            }
                        }), None::<Adt0>))
                    }
                }
            }
        }
        Some(_) => {
            None::<Adt8>
        }
    }
}

pub fn f32(v0: Fn4, p171: u64, p172: Adt0) -> R<(Adt0, bool)> {
    let m170 = (p171, p172);
    {
        let mut m170 = m170;
        loop {
            let step = {
                let (v1, v2) = m170;
                let m167 = v1;
                if m167 == 0 {
                    Err::<(u64, Adt0), R<(Adt0, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m167 - 1;
                    let m169 = {
                        let c168: Fn4 = v0.clone();
                        c168.apply(v2.clone())?
                    };
                    match m169 {
                        None => {
                            Err::<(u64, Adt0), R<(Adt0, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt0), R<(Adt0, bool)>>((v3, v4))
                        }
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

pub fn f33(v0: Adt0, v1: Adt0) -> R<Option<Adt0>> {
    f49(v0, v1)
}

pub fn f34(v0: Option<Adt0>) -> Option<Bytes> {
    let m173 = v0;
    match m173 {
        None => {
            None::<Bytes>
        }
        Some(v1) => {
            f50(v1)
        }
    }
}

pub fn f35(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let m179 = {
            let (h175, _) = f51(Fn5::F52(v0.clone()), {
                let a177 = {
                    let a176 = v0.clone();
                    length_bytes(a176)
                };
                let a178 = 1u64;
                nat_add(a177, a178)?
            }, Adt10::C0(0u64, 0u64))?;
            h175
        };
        match m179 {
            Adt10::C0(_, h174) => {
                h174
            }
        }
    };
    Ok(f47(v0.clone(), v1, {
        let a181 = {
            let a180 = v0;
            length_bytes(a180)
        };
        let a182 = v1;
        nat_sub(a181, a182)
    }))
}

pub fn f36(v0: Bytes, v1: Bytes) -> bool {
    let a183 = v0;
    let a184 = v1;
    equal(a183, a184)
}

pub fn f37(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt6) -> R<Adt6> {
    let v4: u64 = match v3.clone() {
        Adt6::C0(_, _, _, _, h185, _, _, _, _) => {
            h185
        }
    };
    let a186 = v4;
    let a187 = 0u64;
    if nat_eq(a186, a187) {
        f53(v0, v1, v2, v3)
    } else {
        let a188 = v4;
        let a189 = 1u64;
        if nat_eq(a188, a189) {
            f54(v0, v1, v2, v3)
        } else {
            let a190 = v4;
            let a191 = 2u64;
            if nat_eq(a190, a191) {
                f55(v0, v1, v3)
            } else {
                let a192 = v4;
                let a193 = 3u64;
                if nat_eq(a192, a193) {
                    f56(v0, v1, v3)
                } else {
                    let a194 = v4;
                    let a195 = 4u64;
                    if nat_eq(a194, a195) {
                        f57(v0, v1, v3)
                    } else {
                        let a196 = v4;
                        let a197 = 5u64;
                        if nat_eq(a196, a197) {
                            f58(v0, v1, v3.clone(), match v3 {
                                Adt6::C0(_, _, _, _, _, _, h198, _, _) => {
                                    h198
                                }
                            })
                        } else {
                            f59(v0, v1, v3)
                        }
                    }
                }
            }
        }
    }
}

pub fn f38(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt6) -> R<Adt6> {
    let m200 = match v3.clone() {
        Adt6::C0(_, h199, _, _, _, _, _, _, _) => {
            h199
        }
    };
    match m200.uncons() {
        None => {
            Ok(f60(v3.clone(), match v3 {
                Adt6::C0(_, _, h201, _, _, _, _, _, _) => {
                    (*h201).clone()
                }
            }, List::<(u64, u64)>::nil()))
        }
        Some((v4, v5)) => {
            let v6: Adt6 = Adt6::C0(match v3.clone() {
                Adt6::C0(h202, _, _, _, _, _, _, _, _) => {
                    h202
                }
            }, v5, std::rc::Rc::new(match v3.clone() {
                Adt6::C0(_, _, h203, _, _, _, _, _, _) => {
                    (*h203).clone()
                }
            }), 1u64, match v3.clone() {
                Adt6::C0(_, _, _, _, h204, _, _, _, _) => {
                    h204
                }
            }, std::rc::Rc::new(match v3.clone() {
                Adt6::C0(_, _, _, _, _, h205, _, _, _) => {
                    (*h205).clone()
                }
            }), match v3.clone() {
                Adt6::C0(_, _, _, _, _, _, h206, _, _) => {
                    h206
                }
            }, None::<Adt1>, match v3 {
                Adt6::C0(_, _, _, _, _, _, _, _, h207) => {
                    h207
                }
            });
            let v7: u64 = match v4.clone() {
                Adt7::C0(h208, _, _, _, _, _, _, _, _, _, _, _) => {
                    h208
                }
            };
            let a209 = v7;
            let a210 = 0u64;
            if nat_eq(a209, a210) {
                Ok(f61(v0, v1, v2, v6, v4))
            } else {
                let a211 = v7;
                let a212 = 10u64;
                if nat_lt(a211, a212) {
                    f62(v0, v1, v2, v6, v4)
                } else {
                    let a213 = v7;
                    let a214 = 30u64;
                    if nat_lt(a213, a214) {
                        f63(v0, v1, v6, v4)
                    } else {
                        f64(v0, v1, v6, v4)
                    }
                }
            }
        }
    }
}

pub fn f39(v0: Bytes, v1: u64, v2: u8, v3: u8) -> bool {
    let m215 = f41(v0, v1);
    match m215 {
        None => {
            false
        }
        Some(v4) => {
            f65(v4, v2, v3)
        }
    }
}

pub fn f40(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m216 = f41(v0, v1);
    match m216 {
        None => {
            false
        }
        Some(v3) => {
            let a217 = v3;
            let a218 = v2;
            equal(a217, a218)
        }
    }
}

pub fn f41(v0: Bytes, v1: u64) -> Option<u8> {
    let a219 = v0;
    let a220 = v1;
    index_bytes(a219, a220)
}

pub fn f42(v0: Bytes, v1: u64, v2: u64) -> R<Adt9> {
    let (h221, _) = f66(Fn6::F67(v1, v0), {
        let a224 = {
            let a222 = v1;
            let a223 = v2;
            nat_sub(a222, a223)
        };
        let a225 = 1u64;
        nat_add(a224, a225)?
    }, Adt9::C0({
        let a226 = v2;
        let a227 = 1u64;
        nat_add(a226, a227)?
    }, List::<Bytes>::nil(), false, None::<Adt1>))?;
    Ok(h221)
}

pub fn f43(v0: List<Bytes>) -> Bytes {
    f68(f69(v0))
}

pub fn f44(v0: u64, v1: Bytes) -> Adt1 {
    Adt1::C0(v0, v1)
}

pub fn f45(v0: Str) -> Bytes {
    let a228 = v0;
    utf8_encode(a228)
}

pub fn f46(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h229, _) = f70(Fn7::F71(v1, v0), {
        let a230 = v1;
        let a231 = v2;
        nat_sub(a230, a231)
    }, v2)?;
    Ok(h229)
}

pub fn f47(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m235 = {
        let a232 = v0;
        let a233 = v1;
        let a234 = v2;
        slice_bytes(a232, a233, a234)
    };
    match m235 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f48(v0: Adt0) -> Option<Adt11> {
    let m236 = v0;
    match m236 {
        Adt0::C0(_) => {
            None::<Adt11>
        }
        Adt0::C1(_, _) => {
            None::<Adt11>
        }
        Adt0::C2(_) => {
            None::<Adt11>
        }
        Adt0::C3(_) => {
            None::<Adt11>
        }
        Adt0::C4(_) => {
            None::<Adt11>
        }
        Adt0::C5 => {
            None::<Adt11>
        }
        Adt0::C6(_, _) => {
            None::<Adt11>
        }
        Adt0::C7(v1, r237, r238) => {
            let v2 = (*r237).clone();
            let v3 = (*r238).clone();
            Some(Adt11::C0(v1, std::rc::Rc::new(v2), std::rc::Rc::new(v3)))
        }
    }
}

pub fn f49(v0: Adt0, v1: Adt0) -> R<Option<Adt0>> {
    let m239 = f34(f10(v1, f11(Str::lit("$ref"))));
    match m239 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v2) => {
            Ok(f13(v0, f35(v2)?))
        }
    }
}

pub fn f50(v0: Adt0) -> Option<Bytes> {
    let m240 = v0;
    match m240 {
        Adt0::C0(_) => {
            None::<Bytes>
        }
        Adt0::C1(_, _) => {
            None::<Bytes>
        }
        Adt0::C2(v1) => {
            Some(v1)
        }
        Adt0::C3(_) => {
            None::<Bytes>
        }
        Adt0::C4(_) => {
            None::<Bytes>
        }
        Adt0::C5 => {
            None::<Bytes>
        }
        Adt0::C6(_, _) => {
            None::<Bytes>
        }
        Adt0::C7(_, _, _) => {
            None::<Bytes>
        }
    }
}

pub fn f51(v0: Fn5, p245: u64, p246: Adt10) -> R<(Adt10, bool)> {
    let m244 = (p245, p246);
    {
        let mut m244 = m244;
        loop {
            let step = {
                let (v1, v2) = m244;
                let m241 = v1;
                if m241 == 0 {
                    Err::<(u64, Adt10), R<(Adt10, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m241 - 1;
                    let m243 = {
                        let c242: Fn5 = v0.clone();
                        c242.apply(v2.clone())?
                    };
                    match m243 {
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
                Ok(next) => { m244 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f52(v0: Bytes, v1: Adt10) -> R<Option<Adt10>> {
    f72(v0, v1)
}

pub fn f53(v0: List<Adt3>, v1: u64, _: Adt0, v3: Adt6) -> R<Adt6> {
    let v4: u64 = match v3.clone() {
        Adt6::C0(h247, _, _, _, _, _, _, _, _) => {
            h247
        }
    };
    let v5: u64 = match v3.clone() {
        Adt6::C0(_, _, _, _, _, _, h248, _, _) => {
            h248
        }
    };
    let a249 = 256u64;
    let a250 = v5;
    if nat_lt(a249, a250) {
        Ok(f73(v0, v1, v3, v4, f11(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let m252 = match v3.clone() {
            Adt6::C0(_, _, _, _, _, h251, _, _, _) => {
                (*h251).clone()
            }
        };
        match m252 {
            Adt2::C0 => {
                Ok(f74(v3, v4, 3u64, Adt2::C0, v5))
            }
            Adt2::C1 => {
                Ok(f74(v3, v4, 2u64, Adt2::C1, v5))
            }
            Adt2::C2 => {
                let a253 = f75(v0.clone(), v4);
                let a254 = 0u64;
                if nat_eq(a253, a254) {
                    f58(v0, v1, v3, 0u64)
                } else {
                    let v6: Adt12 = f76(v0, v1, v4)?;
                    let m256 = match v6.clone() {
                        Adt12::C0(_, _, h255) => {
                            h255
                        }
                    };
                    match m256 {
                        None => {
                            Ok(f78(v3, match v6.clone() {
                                Adt12::C0(_, h258, _) => {
                                    h258
                                }
                            }, match v6 {
                                Adt12::C0(h259, _, _) => {
                                    (*h259).clone()
                                }
                            }))
                        }
                        Some(_) => {
                            Ok(f77(v3, match v6 {
                                Adt12::C0(_, _, h257) => {
                                    h257
                                }
                            }))
                        }
                    }
                }
            }
            Adt2::C3 => {
                Ok(f74(v3, v4, 4u64, Adt2::C3, v5))
            }
            Adt2::C4(_) => {
                Ok(f74(v3.clone(), v4, 1u64, match v3 {
                    Adt6::C0(_, _, _, _, _, h260, _, _, _) => {
                        (*h260).clone()
                    }
                }, v5))
            }
            Adt2::C5 => {
                Ok(f74(v3, v4, 5u64, Adt2::C5, v5))
            }
        }
    }
}

pub fn f54(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt6) -> R<Adt6> {
    let v4: u64 = match v3.clone() {
        Adt6::C0(h261, _, _, _, _, _, _, _, _) => {
            h261
        }
    };
    let v5: u64 = match v3.clone() {
        Adt6::C0(_, _, _, _, _, _, h262, _, _) => {
            h262
        }
    };
    let v6: Adt2 = match v3.clone() {
        Adt6::C0(_, _, _, _, _, h263, _, _, _) => {
            (*h263).clone()
        }
    };
    let v7: u64 = f75(v0.clone(), v4);
    let a264 = v7;
    let a265 = 2u64;
    if nat_eq(a264, a265) {
        let a268 = f75(v0, {
            let a266 = v4;
            let a267 = 1u64;
            nat_add(a266, a267)?
        });
        let a269 = 3u64;
        if nat_eq(a268, a269) {
            Ok(f78(v3, {
                let a270 = v4;
                let a271 = 2u64;
                nat_add(a270, a271)?
            }, f79(List::<Adt0>::nil())))
        } else {
            let v8: Adt2 = f80(v2, v6)?;
            Ok(f81(v3, f5(f6(1u64, v5), v8.clone(), None::<Adt0>, List::<(Bytes, Adt0)>::nil()), {
                let a272 = v4;
                let a273 = 1u64;
                nat_add(a272, a273)?
            }, 0u64, v8, {
                let a274 = v5;
                let a275 = 1u64;
                nat_add(a274, a275)?
            }))
        }
    } else {
        let a276 = v7;
        let a277 = 0u64;
        if nat_eq(a276, a277) {
            f82(v0, v1, v2.clone(), v3, f5(f6(2u64, v5), v6.clone(), f83(v2, v6), List::<(Bytes, Adt0)>::nil()), {
                let a278 = v4;
                let a279 = 1u64;
                nat_add(a278, a279)?
            })
        } else {
            let v9: Bytes = f84(v0.clone(), v4);
            if f85({
                let a280 = v7;
                let a281 = 12u64;
                nat_eq(a280, a281)
            }, f85({
                let a284 = f75(v0.clone(), {
                    let a282 = v4;
                    let a283 = 1u64;
                    nat_add(a282, a283)?
                });
                let a285 = 0u64;
                nat_eq(a284, a285)
            }, f85(f86(v9.clone())?, !f87(v9.clone())?))) {
                f82(v0, v1, v2.clone(), v3, f5(f6(2u64, v5), v6.clone(), f88(v2, v6, v9.clone())?, List::cons((f11(Str::lit("kind")), f89(v9)), List::<(Bytes, Adt0)>::nil())), {
                    let a286 = v4;
                    let a287 = 2u64;
                    nat_add(a286, a287)?
                })
            } else {
                Ok(f74(v3, v4, 5u64, v6, v5))
            }
        }
    }
}

pub fn f55(v0: List<Adt3>, v1: u64, v2: Adt6) -> R<Adt6> {
    let v3: u64 = match v2.clone() {
        Adt6::C0(h288, _, _, _, _, _, _, _, _) => {
            h288
        }
    };
    let v4: u64 = match v2.clone() {
        Adt6::C0(_, _, _, _, _, _, h289, _, _) => {
            h289
        }
    };
    let a290 = 256u64;
    let a291 = v4;
    if nat_lt(a290, a291) {
        Ok(f73(v0, v1, v2, v3, f11(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v5: u64 = f75(v0.clone(), v3);
        let v6: Bytes = f84(v0.clone(), v3);
        let a292 = v5;
        let a293 = 12u64;
        if nat_eq(a292, a293) {
            if f85({
                let a296 = f75(v0.clone(), {
                    let a294 = v3;
                    let a295 = 1u64;
                    nat_add(a294, a295)?
                });
                let a297 = 0u64;
                nat_eq(a296, a297)
            }, f86(v6.clone())?) {
                Ok(f74(v2, v3, 1u64, Adt2::C1, v4))
            } else {
                let m298 = f90(v6.clone());
                match m298 {
                    None => {
                        if f85(f92(v6.clone(), f11(Str::lit("'"))), f86(f93(v6.clone(), 1u64))?) {
                            Ok(f78(v2, {
                                let a301 = v3;
                                let a302 = 1u64;
                                nat_add(a301, a302)?
                            }, f91(f11(Str::lit("parameter")), f94(Str::lit("name"), f89(f93(v6, 1u64))))?))
                        } else {
                            if f95(v6.clone(), f96()) {
                                Ok(f73(v0, v1, v2, v3, f97(f97(f97(f97(f11(Str::lit("`")), v6.clone()), f11(Str::lit("` takes arguments: write `("))), v6), f11(Str::lit(" \u{2026})`")))))
                            } else {
                                let v8: Adt12 = f76(v0, v1, v3)?;
                                let m304 = match v8.clone() {
                                    Adt12::C0(_, _, h303) => {
                                        h303
                                    }
                                };
                                match m304 {
                                    None => {
                                        Ok(f78(v2, match v8.clone() {
                                            Adt12::C0(_, h306, _) => {
                                                h306
                                            }
                                        }, f91(f11(Str::lit("named")), f98(Str::lit("member"), match v8 {
                                            Adt12::C0(h307, _, _) => {
                                                (*h307).clone()
                                            }
                                        }, Str::lit("arguments"), f79(List::<Adt0>::nil())))?))
                                    }
                                    Some(_) => {
                                        Ok(f77(v2, match v8 {
                                            Adt12::C0(_, _, h305) => {
                                                h305
                                            }
                                        }))
                                    }
                                }
                            }
                        }
                    }
                    Some(v7) => {
                        Ok(f78(v2, {
                            let a299 = v3;
                            let a300 = 1u64;
                            nat_add(a299, a300)?
                        }, f91(v7, List::<(Bytes, Adt0)>::nil())?))
                    }
                }
            }
        } else {
            let a308 = v5;
            let a309 = 4u64;
            if nat_eq(a308, a309) {
                f99(v0, v1, f81(v2, f6(11u64, v4), {
                    let a310 = v3;
                    let a311 = 1u64;
                    nat_add(a310, a311)?
                }, 2u64, Adt2::C1, v4), {
                    let a312 = v3;
                    let a313 = 1u64;
                    nat_add(a312, a313)?
                }, v4)
            } else {
                Ok(f73(v0.clone(), v1, v2, v3, f97(f11(Str::lit("expected a type, found ")), f100(v0, v3)?)))
            }
        }
    }
}

pub fn f56(v0: List<Adt3>, v1: u64, v2: Adt6) -> R<Adt6> {
    let v3: u64 = match v2.clone() {
        Adt6::C0(h314, _, _, _, _, _, _, _, _) => {
            h314
        }
    };
    let v4: u64 = match v2.clone() {
        Adt6::C0(_, _, _, _, _, _, h315, _, _) => {
            h315
        }
    };
    let a316 = 256u64;
    let a317 = v4;
    if nat_lt(a316, a317) {
        Ok(f73(v0, v1, v2, v3, f11(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v5: u64 = f75(v0.clone(), v3);
        let v6: Bytes = f84(v0.clone(), v3);
        let a318 = v5;
        let a319 = 11u64;
        if nat_eq(a318, a319) {
            Ok(f78(v2, {
                let a320 = v3;
                let a321 = 1u64;
                nat_add(a320, a321)?
            }, f91(f11(Str::lit("string")), f94(Str::lit("value"), f89(v6)))?))
        } else {
            let a322 = v5;
            let a323 = 4u64;
            if nat_eq(a322, a323) {
                f101(v0, v1, f81(v2, f6(30u64, v4), {
                    let a324 = v3;
                    let a325 = 1u64;
                    nat_add(a324, a325)?
                }, 3u64, Adt2::C0, v4), {
                    let a326 = v3;
                    let a327 = 1u64;
                    nat_add(a326, a327)?
                }, v4)
            } else {
                let a328 = v5;
                let a329 = 12u64;
                if nat_eq(a328, a329) {
                    if f85({
                        let a332 = f75(v0.clone(), {
                            let a330 = v3;
                            let a331 = 1u64;
                            nat_add(a330, a331)?
                        });
                        let a333 = 0u64;
                        nat_eq(a332, a333)
                    }, f86(v6.clone())?) {
                        Ok(f74(v2, v3, 1u64, Adt2::C0, v4))
                    } else {
                        f102(v0, v1, v2, v3, v6)
                    }
                } else {
                    Ok(f73(v0.clone(), v1, v2, v3, f97(f11(Str::lit("expected a term, found ")), f100(v0, v3)?)))
                }
            }
        }
    }
}

pub fn f57(v0: List<Adt3>, v1: u64, v2: Adt6) -> R<Adt6> {
    let v3: u64 = match v2.clone() {
        Adt6::C0(h334, _, _, _, _, _, _, _, _) => {
            h334
        }
    };
    let v4: u64 = match v2.clone() {
        Adt6::C0(_, _, _, _, _, _, h335, _, _) => {
            h335
        }
    };
    let a336 = f75(v0.clone(), v3);
    let a337 = 0u64;
    if nat_eq(a336, a337) {
        Ok(f74(v2, v3, 1u64, Adt2::C3, v4))
    } else {
        let v5: Adt12 = f103(v0.clone(), v1, v3, f11(Str::lit("a parameter name")))?;
        let m339 = match v5.clone() {
            Adt12::C0(_, _, h338) => {
                h338
            }
        };
        match m339 {
            None => {
                let a342 = f75(v0.clone(), match v5.clone() {
                    Adt12::C0(_, h341, _) => {
                        h341
                    }
                });
                let a343 = 7u64;
                if nat_eq(a342, a343) {
                    Ok(f81(v2, f104(f6(20u64, v4), match v5.clone() {
                        Adt12::C0(h344, _, _) => {
                            (*h344).clone()
                        }
                    }, Adt0::C5), {
                        let a346 = match v5 {
                            Adt12::C0(_, h345, _) => {
                                h345
                            }
                        };
                        let a347 = 1u64;
                        nat_add(a346, a347)?
                    }, 2u64, Adt2::C1, {
                        let a348 = v4;
                        let a349 = 1u64;
                        nat_add(a348, a349)?
                    }))
                } else {
                    Ok(f73(v0, v1, v2, match v5 {
                        Adt12::C0(_, h350, _) => {
                            h350
                        }
                    }, f11(Str::lit("expected `:` after a parameter name"))))
                }
            }
            Some(_) => {
                Ok(f77(v2, match v5 {
                    Adt12::C0(_, _, h340) => {
                        h340
                    }
                }))
            }
        }
    }
}

pub fn f58(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64) -> R<Adt6> {
    let v4: Adt13 = f105(v0, v1, match v2.clone() {
        Adt6::C0(h351, _, _, _, _, _, _, _, _) => {
            h351
        }
    }, v3)?;
    let m353 = match v4.clone() {
        Adt13::C0(_, _, _, _, _, h352) => {
            h352
        }
    };
    match m353 {
        None => {
            Ok(f78(v2, match v4.clone() {
                Adt13::C0(h355, _, _, _, _, _) => {
                    h355
                }
            }, match v4 {
                Adt13::C0(_, _, _, _, h356, _) => {
                    (*h356).clone()
                }
            }))
        }
        Some(_) => {
            Ok(f77(v2, match v4 {
                Adt13::C0(_, _, _, _, _, h354) => {
                    h354
                }
            }))
        }
    }
}

pub fn f59(v0: List<Adt3>, v1: u64, v2: Adt6) -> R<Adt6> {
    let v3: u64 = match v2.clone() {
        Adt6::C0(h357, _, _, _, _, _, _, _, _) => {
            h357
        }
    };
    let a358 = f75(v0.clone(), v3);
    let a359 = 2u64;
    if nat_eq(a358, a359) {
        f106(v0, v1, v2.clone(), f6(18u64, match v2 {
            Adt6::C0(_, _, _, _, _, _, h360, _, _) => {
                h360
            }
        }), {
            let a361 = v3;
            let a362 = 1u64;
            nat_add(a361, a362)?
        })
    } else {
        Ok(f73(v0, v1, v2, v3, f11(Str::lit("expected `[`"))))
    }
}

pub fn f60(v0: Adt6, v1: Adt0, v2: List<(u64, u64)>) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h363, _, _, _, _, _, _, _, _) => {
            h363
        }
    }, match v0.clone() {
        Adt6::C0(_, h364, _, _, _, _, _, _, _) => {
            h364
        }
    }, std::rc::Rc::new(v1), 9u64, match v0.clone() {
        Adt6::C0(_, _, _, _, h365, _, _, _, _) => {
            h365
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h366, _, _, _) => {
            (*h366).clone()
        }
    }), match v0 {
        Adt6::C0(_, _, _, _, _, _, h367, _, _) => {
            h367
        }
    }, None::<Adt1>, v2)
}

pub fn f61(v0: List<Adt3>, v1: u64, _: Adt0, v3: Adt6, v4: Adt7) -> Adt6 {
    let v5: u64 = match v3.clone() {
        Adt6::C0(h368, _, _, _, _, _, _, _, _) => {
            h368
        }
    };
    let v6: Adt0 = match v3.clone() {
        Adt6::C0(_, _, h369, _, _, _, _, _, _) => {
            (*h369).clone()
        }
    };
    let a371 = match v4.clone() {
        Adt7::C0(_, h370, _, _, _, _, _, _, _, _, _, _) => {
            h370
        }
    };
    let a372 = 0u64;
    if nat_eq(a371, a372) {
        let a373 = f75(v0.clone(), v5);
        let a374 = 99u64;
        if nat_eq(a373, a374) {
            f60(v3, v6, List::<(u64, u64)>::nil())
        } else {
            f73(v0, v1, v3, v5, f11(Str::lit("unexpected text after the value")))
        }
    } else {
        let v7: Adt7 = f107(f108(v4.clone(), v6), (match v4.clone() {
            Adt7::C0(_, _, _, h375, _, _, _, _, _, _, _, _) => {
                h375
            }
        }, f109(v0.clone(), v5)), 0u64);
        let a376 = f75(v0.clone(), v5);
        let a377 = 99u64;
        if nat_eq(a376, a377) {
            f60(v3, f79(match v7.clone() {
                Adt7::C0(_, _, _, _, _, _, _, h378, _, _, _, _) => {
                    h378
                }
            }), match v7 {
                Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h379) => {
                    h379
                }
            })
        } else {
            f81(v3, f110(v7, f11(Str::lit("")), f111(v0, v1, v5)), v5, 0u64, match v4 {
                Adt7::C0(_, _, _, _, _, h380, _, _, _, _, _, _) => {
                    (*h380).clone()
                }
            }, 1u64)
        }
    }
}

pub fn f62(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt6, v4: Adt7) -> R<Adt6> {
    let v5: u64 = match v3.clone() {
        Adt6::C0(h381, _, _, _, _, _, _, _, _) => {
            h381
        }
    };
    let v6: Adt0 = match v3.clone() {
        Adt6::C0(_, _, h382, _, _, _, _, _, _) => {
            (*h382).clone()
        }
    };
    let a384 = match v4.clone() {
        Adt7::C0(h383, _, _, _, _, _, _, _, _, _, _, _) => {
            h383
        }
    };
    let a385 = 1u64;
    if nat_eq(a384, a385) {
        let v7: Adt7 = f108(v4.clone(), v6);
        let a386 = f75(v0.clone(), v5);
        let a387 = 6u64;
        if nat_eq(a386, a387) {
            let a390 = f75(v0, {
                let a388 = v5;
                let a389 = 1u64;
                nat_add(a388, a389)?
            });
            let a391 = 3u64;
            if nat_eq(a390, a391) {
                Ok(f78(v3, {
                    let a392 = v5;
                    let a393 = 2u64;
                    nat_add(a392, a393)?
                }, f79(match v7 {
                    Adt7::C0(_, _, _, _, _, _, _, h394, _, _, _, _) => {
                        h394
                    }
                })))
            } else {
                Ok(f81(v3, v7, {
                    let a395 = v5;
                    let a396 = 1u64;
                    nat_add(a395, a396)?
                }, 0u64, match v4.clone() {
                    Adt7::C0(_, _, _, _, _, h397, _, _, _, _, _, _) => {
                        (*h397).clone()
                    }
                }, {
                    let a399 = match v4 {
                        Adt7::C0(_, _, h398, _, _, _, _, _, _, _, _, _) => {
                            h398
                        }
                    };
                    let a400 = 1u64;
                    nat_add(a399, a400)?
                }))
            }
        } else {
            let a401 = f75(v0.clone(), v5);
            let a402 = 3u64;
            if nat_eq(a401, a402) {
                Ok(f78(v3, {
                    let a403 = v5;
                    let a404 = 1u64;
                    nat_add(a403, a404)?
                }, f79(match v7 {
                    Adt7::C0(_, _, _, _, _, _, _, h405, _, _, _, _) => {
                        h405
                    }
                })))
            } else {
                Ok(f73(v0, v1, v3, v5, f11(Str::lit("expected `,` or `]`"))))
            }
        }
    } else {
        let v8: Bytes = match v4.clone() {
            Adt7::C0(_, _, _, _, h406, _, _, _, _, _, _, _) => {
                h406
            }
        };
        if f112(match v4.clone() {
            Adt7::C0(_, _, _, _, _, _, _, _, h407, _, _, _) => {
                h407
            }
        }, v8.clone()) {
            Ok(f113(v3, match v4 {
                Adt7::C0(_, _, _, h408, _, _, _, _, _, _, _, _) => {
                    h408
                }
            }, f97(f97(f11(Str::lit("the member `")), v8), f11(Str::lit("` is written twice")))))
        } else {
            let v9: Adt7 = f5(v4.clone(), match v4.clone() {
                Adt7::C0(_, _, _, _, _, h409, _, _, _, _, _, _) => {
                    (*h409).clone()
                }
            }, match v4.clone() {
                Adt7::C0(_, _, _, _, _, _, h410, _, _, _, _, _) => {
                    h410
                }
            }, List::cons((v8, v6), match v4 {
                Adt7::C0(_, _, _, _, _, _, _, _, h411, _, _, _) => {
                    h411
                }
            }));
            let a412 = f75(v0.clone(), v5);
            let a413 = 6u64;
            if nat_eq(a412, a413) {
                f82(v0, v1, v2, v3, v9, {
                    let a414 = v5;
                    let a415 = 1u64;
                    nat_add(a414, a415)?
                })
            } else {
                let a416 = f75(v0.clone(), v5);
                let a417 = 1u64;
                if nat_eq(a416, a417) {
                    Ok(f78(v3, {
                        let a418 = v5;
                        let a419 = 1u64;
                        nat_add(a418, a419)?
                    }, f114(match v9 {
                        Adt7::C0(_, _, _, _, _, _, _, _, h420, _, _, _) => {
                            h420
                        }
                    })?))
                } else {
                    Ok(f73(v0, v1, v3, v5, f11(Str::lit("expected `,` or `}`"))))
                }
            }
        }
    }
}

pub fn f63(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7) -> R<Adt6> {
    let v4: u64 = match v2.clone() {
        Adt6::C0(h421, _, _, _, _, _, _, _, _) => {
            h421
        }
    };
    let v5: Adt0 = match v2.clone() {
        Adt6::C0(_, _, h422, _, _, _, _, _, _) => {
            (*h422).clone()
        }
    };
    let v6: u64 = match v3.clone() {
        Adt7::C0(h423, _, _, _, _, _, _, _, _, _, _, _) => {
            h423
        }
    };
    let v7: u64 = match v3.clone() {
        Adt7::C0(_, h424, _, _, _, _, _, _, _, _, _, _) => {
            h424
        }
    };
    let a425 = v6;
    let a426 = 11u64;
    if nat_eq(a425, a426) {
        let a427 = f75(v0.clone(), v4);
        let a428 = 5u64;
        if nat_eq(a427, a428) {
            Ok(f78(v2, {
                let a429 = v4;
                let a430 = 1u64;
                nat_add(a429, a430)?
            }, v5))
        } else {
            Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `)`"))))
        }
    } else {
        let a431 = v6;
        let a432 = 12u64;
        if nat_eq(a431, a432) {
            let v8: Bytes = match v3 {
                Adt7::C0(_, _, _, _, h433, _, _, _, _, _, _, _) => {
                    h433
                }
            };
            Ok(f78(v2, v4, if f36(v8.clone(), f11(Str::lit("List"))) {
                f91(f11(Str::lit("list")), f94(Str::lit("element"), v5))?
            } else {
                if f36(v8, f11(Str::lit("Set"))) {
                    f91(f11(Str::lit("set")), f94(Str::lit("element"), v5))?
                } else {
                    f91(f11(Str::lit("option")), f94(Str::lit("value"), v5))?
                }
            }))
        } else {
            let a434 = v6;
            let a435 = 13u64;
            if nat_eq(a434, a435) {
                let a436 = v7;
                let a437 = 0u64;
                if nat_eq(a436, a437) {
                    f115(v2, f116(f104(v3, v5, Adt0::C5), 1u64), v4)
                } else {
                    Ok(f78(v2, v4, if f36(match v3.clone() {
                        Adt7::C0(_, _, _, _, h438, _, _, _, _, _, _, _) => {
                            h438
                        }
                    }, f11(Str::lit("Result"))) {
                        f91(f11(Str::lit("result")), f98(Str::lit("ok"), match v3 {
                            Adt7::C0(_, _, _, _, _, _, _, _, _, h439, _, _) => {
                                (*h439).clone()
                            }
                        }, Str::lit("error"), v5))?
                    } else {
                        f91(f11(Str::lit("map")), f98(Str::lit("key"), match v3 {
                            Adt7::C0(_, _, _, _, _, _, _, _, _, h440, _, _) => {
                                (*h440).clone()
                            }
                        }, Str::lit("value"), v5))?
                    }))
                }
            } else {
                let a441 = v6;
                let a442 = 14u64;
                if nat_eq(a441, a442) {
                    let a443 = v7;
                    let a444 = 0u64;
                    if nat_eq(a443, a444) {
                        f117(v0, v1, v2, f108(v3, v5), v4)
                    } else {
                        Ok(f78(v2, v4, f91(f11(Str::lit("function")), f98(Str::lit("parameters"), f79(match v3 {
                            Adt7::C0(_, _, _, _, _, _, _, h445, _, _, _, _) => {
                                h445
                            }
                        }), Str::lit("result"), v5))?))
                    }
                } else {
                    let a446 = v6;
                    let a447 = 16u64;
                    if nat_eq(a446, a447) {
                        f118(v0, v1, v2, f108(v3, v5), v4)
                    } else {
                        let a448 = v6;
                        let a449 = 17u64;
                        if nat_eq(a448, a449) {
                            let a450 = v7;
                            let a451 = 0u64;
                            if nat_eq(a450, a451) {
                                if f119(v0.clone(), v4, f11(Str::lit("*"))) {
                                    f115(v2, f116(f104(v3, v5, Adt0::C5), 1u64), {
                                        let a452 = v4;
                                        let a453 = 1u64;
                                        nat_add(a452, a453)?
                                    })
                                } else {
                                    Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `*` between the two types of a product"))))
                                }
                            } else {
                                Ok(f78(v2, v4, f91(f11(Str::lit("product")), f98(Str::lit("left"), match v3 {
                                    Adt7::C0(_, _, _, _, _, _, _, _, _, h454, _, _) => {
                                        (*h454).clone()
                                    }
                                }, Str::lit("right"), v5))?))
                            }
                        } else {
                            let a455 = v6;
                            let a456 = 18u64;
                            if nat_eq(a455, a456) {
                                let v9: Adt7 = f108(v3, v5);
                                let a457 = f75(v0.clone(), v4);
                                let a458 = 6u64;
                                if nat_eq(a457, a458) {
                                    f106(v0, v1, v2, v9, {
                                        let a459 = v4;
                                        let a460 = 1u64;
                                        nat_add(a459, a460)?
                                    })
                                } else {
                                    let a461 = f75(v0.clone(), v4);
                                    let a462 = 3u64;
                                    if nat_eq(a461, a462) {
                                        Ok(f78(v2, {
                                            let a463 = v4;
                                            let a464 = 1u64;
                                            nat_add(a463, a464)?
                                        }, f79(match v9 {
                                            Adt7::C0(_, _, _, _, _, _, _, h465, _, _, _, _) => {
                                                h465
                                            }
                                        })))
                                    } else {
                                        Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `,` or `]`"))))
                                    }
                                }
                            } else {
                                Ok(f78(v2, v4, f114(f98(Str::lit("name"), match v3 {
                                    Adt7::C0(_, _, _, _, _, _, _, _, _, h466, _, _) => {
                                        (*h466).clone()
                                    }
                                }, Str::lit("type"), v5))?))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f64(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7) -> R<Adt6> {
    let v4: u64 = match v2.clone() {
        Adt6::C0(h467, _, _, _, _, _, _, _, _) => {
            h467
        }
    };
    let v5: Adt0 = match v2.clone() {
        Adt6::C0(_, _, h468, _, _, _, _, _, _) => {
            (*h468).clone()
        }
    };
    let v6: u64 = match v3.clone() {
        Adt7::C0(h469, _, _, _, _, _, _, _, _, _, _, _) => {
            h469
        }
    };
    let v7: u64 = match v3.clone() {
        Adt7::C0(_, h470, _, _, _, _, _, _, _, _, _, _) => {
            h470
        }
    };
    let a471 = v6;
    let a472 = 30u64;
    if nat_eq(a471, a472) {
        let a473 = f75(v0.clone(), v4);
        let a474 = 5u64;
        if nat_eq(a473, a474) {
            Ok(f78(v2, {
                let a475 = v4;
                let a476 = 1u64;
                nat_add(a475, a476)?
            }, v5))
        } else {
            Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `)`"))))
        }
    } else {
        let a477 = v6;
        let a478 = 31u64;
        if nat_eq(a477, a478) {
            Ok(f78(v2, v4, f91(match v3 {
                Adt7::C0(_, _, _, _, h479, _, _, _, _, _, _, _) => {
                    h479
                }
            }, f94(Str::lit("value"), v5))?))
        } else {
            let a480 = v6;
            let a481 = 32u64;
            if nat_eq(a480, a481) {
                let a482 = v7;
                let a483 = 0u64;
                if nat_eq(a482, a483) {
                    f120(v2, f116(f104(v3, v5, Adt0::C5), 1u64), v4)
                } else {
                    Ok(f78(v2, v4, f91(f11(Str::lit("cons")), f98(Str::lit("head"), match v3 {
                        Adt7::C0(_, _, _, _, _, _, _, _, _, h484, _, _) => {
                            (*h484).clone()
                        }
                    }, Str::lit("tail"), v5))?))
                }
            } else {
                let a485 = v6;
                let a486 = 33u64;
                if nat_eq(a485, a486) {
                    Ok(f78(v2, v4, f91(f11(Str::lit("nil")), f94(Str::lit("element"), v5))?))
                } else {
                    let a487 = v6;
                    let a488 = 34u64;
                    if nat_eq(a487, a488) {
                        let a489 = v7;
                        let a490 = 0u64;
                        if nat_eq(a489, a490) {
                            if f119(v0.clone(), v4, f11(Str::lit("then"))) {
                                f120(v2, f116(f104(v3, v5, Adt0::C5), 1u64), {
                                    let a491 = v4;
                                    let a492 = 1u64;
                                    nat_add(a491, a492)?
                                })
                            } else {
                                Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `then`"))))
                            }
                        } else {
                            let a493 = v7;
                            let a494 = 1u64;
                            if nat_eq(a493, a494) {
                                if f119(v0.clone(), v4, f11(Str::lit("else"))) {
                                    f120(v2, f116(f104(v3.clone(), match v3 {
                                        Adt7::C0(_, _, _, _, _, _, _, _, _, h495, _, _) => {
                                            (*h495).clone()
                                        }
                                    }, v5), 2u64), {
                                        let a496 = v4;
                                        let a497 = 1u64;
                                        nat_add(a496, a497)?
                                    })
                                } else {
                                    Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `else`"))))
                                }
                            } else {
                                Ok(f78(v2, v4, f91(f11(Str::lit("if")), List::cons((f11(Str::lit("else_value")), v5), f98(Str::lit("condition"), match v3.clone() {
                                    Adt7::C0(_, _, _, _, _, _, _, _, _, h498, _, _) => {
                                        (*h498).clone()
                                    }
                                }, Str::lit("then_value"), match v3 {
                                    Adt7::C0(_, _, _, _, _, _, _, _, _, _, h499, _) => {
                                        (*h499).clone()
                                    }
                                })))?))
                            }
                        }
                    } else {
                        let a500 = v6;
                        let a501 = 35u64;
                        if nat_eq(a500, a501) {
                            let a502 = v7;
                            let a503 = 0u64;
                            if nat_eq(a502, a503) {
                                let a504 = f75(v0.clone(), v4);
                                let a505 = 8u64;
                                if nat_eq(a504, a505) {
                                    f120(v2, f116(f104(v3, v5, Adt0::C5), 1u64), {
                                        let a506 = v4;
                                        let a507 = 1u64;
                                        nat_add(a506, a507)?
                                    })
                                } else {
                                    Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `:=`"))))
                                }
                            } else {
                                let a508 = v7;
                                let a509 = 1u64;
                                if nat_eq(a508, a509) {
                                    let a510 = f75(v0.clone(), v4);
                                    let a511 = 10u64;
                                    if nat_eq(a510, a511) {
                                        f120(v2, f116(f104(v3.clone(), match v3 {
                                            Adt7::C0(_, _, _, _, _, _, _, _, _, h512, _, _) => {
                                                (*h512).clone()
                                            }
                                        }, v5), 2u64), {
                                            let a513 = v4;
                                            let a514 = 1u64;
                                            nat_add(a513, a514)?
                                        })
                                    } else {
                                        Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `;`"))))
                                    }
                                } else {
                                    Ok(f78(v2, v4, f91(f11(Str::lit("let")), List::cons((f11(Str::lit("body")), v5), f98(Str::lit("binder"), match v3.clone() {
                                        Adt7::C0(_, _, _, _, _, _, _, _, _, h515, _, _) => {
                                            (*h515).clone()
                                        }
                                    }, Str::lit("value"), match v3 {
                                        Adt7::C0(_, _, _, _, _, _, _, _, _, _, h516, _) => {
                                            (*h516).clone()
                                        }
                                    })))?))
                                }
                            }
                        } else {
                            let a517 = v6;
                            let a518 = 36u64;
                            if nat_eq(a517, a518) {
                                let a519 = v7;
                                let a520 = 0u64;
                                if nat_eq(a519, a520) {
                                    let a521 = f75(v0.clone(), v4);
                                    let a522 = 5u64;
                                    if nat_eq(a521, a522) {
                                        let a525 = f75(v0.clone(), {
                                            let a523 = v4;
                                            let a524 = 1u64;
                                            nat_add(a523, a524)?
                                        });
                                        let a526 = 6u64;
                                        if nat_eq(a525, a526) {
                                            f120(v2, f116(f104(v3, v5, Adt0::C5), 1u64), {
                                                let a527 = v4;
                                                let a528 = 2u64;
                                                nat_add(a527, a528)?
                                            })
                                        } else {
                                            Ok(f73(v0, v1, v2, {
                                                let a529 = v4;
                                                let a530 = 1u64;
                                                nat_add(a529, a530)?
                                            }, f11(Str::lit("expected `,` before the body"))))
                                        }
                                    } else {
                                        Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `)`"))))
                                    }
                                } else {
                                    Ok(f78(v2, v4, f91(f11(Str::lit("forall")), f98(Str::lit("binder"), match v3 {
                                        Adt7::C0(_, _, _, _, _, _, _, _, _, h531, _, _) => {
                                            (*h531).clone()
                                        }
                                    }, Str::lit("body"), v5))?))
                                }
                            } else {
                                let a532 = v6;
                                let a533 = 37u64;
                                if nat_eq(a532, a533) {
                                    let a534 = v7;
                                    let a535 = 0u64;
                                    if nat_eq(a534, a535) {
                                        let a536 = f75(v0.clone(), v4);
                                        let a537 = 5u64;
                                        if nat_eq(a536, a537) {
                                            f121(v0, v1, v2, f108(v3, v5), {
                                                let a538 = v4;
                                                let a539 = 1u64;
                                                nat_add(a538, a539)?
                                            })
                                        } else {
                                            Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `)`"))))
                                        }
                                    } else {
                                        Ok(f78(v2, v4, f91(f11(Str::lit("lambda")), List::cons((f11(Str::lit("body")), v5), f98(Str::lit("parameters"), f79(match v3.clone() {
                                            Adt7::C0(_, _, _, _, _, _, _, h540, _, _, _, _) => {
                                                h540
                                            }
                                        }), Str::lit("captures"), match v3 {
                                            Adt7::C0(_, _, _, _, _, _, _, _, _, h541, _, _) => {
                                                (*h541).clone()
                                            }
                                        })))?))
                                    }
                                } else {
                                    let a542 = v6;
                                    let a543 = 38u64;
                                    if nat_eq(a542, a543) {
                                        let a544 = v7;
                                        let a545 = 0u64;
                                        if nat_eq(a544, a545) {
                                            f122(v0, v1, v2, f116(f104(v3, v5, Adt0::C5), 1u64), v4)
                                        } else {
                                            f122(v0, v1, v2, f108(v3, v5), v4)
                                        }
                                    } else {
                                        let a546 = v6;
                                        let a547 = 39u64;
                                        if nat_eq(a546, a547) {
                                            let v8: Adt12 = f103(v0, v1, v4, f11(Str::lit("a field name")))?;
                                            let m549 = match v8.clone() {
                                                Adt12::C0(_, _, h548) => {
                                                    h548
                                                }
                                            };
                                            match m549 {
                                                None => {
                                                    Ok(f78(v2, match v8.clone() {
                                                        Adt12::C0(_, h551, _) => {
                                                            h551
                                                        }
                                                    }, f91(f11(Str::lit("project")), f98(Str::lit("value"), v5, Str::lit("field"), match v8 {
                                                        Adt12::C0(h552, _, _) => {
                                                            (*h552).clone()
                                                        }
                                                    }))?))
                                                }
                                                Some(_) => {
                                                    Ok(f77(v2, match v8 {
                                                        Adt12::C0(_, _, h550) => {
                                                            h550
                                                        }
                                                    }))
                                                }
                                            }
                                        } else {
                                            let a553 = v6;
                                            let a554 = 40u64;
                                            if if nat_eq(a553, a554) {
                                                true
                                            } else {
                                                let a555 = v6;
                                                let a556 = 44u64;
                                                if nat_eq(a555, a556) {
                                                    true
                                                } else {
                                                    let a557 = v6;
                                                    let a558 = 46u64;
                                                    nat_eq(a557, a558)
                                                }
                                            } {
                                                let a559 = v7;
                                                let a560 = 0u64;
                                                if nat_eq(a559, a560) {
                                                    f123(v0, v1, v2, v3)
                                                } else {
                                                    f122(v0, v1, v2, f108(v3, v5), v4)
                                                }
                                            } else {
                                                let a561 = v6;
                                                let a562 = 41u64;
                                                if nat_eq(a561, a562) {
                                                    f123(v0, v1, v2, v3)
                                                } else {
                                                    let a563 = v6;
                                                    let a564 = 42u64;
                                                    if nat_eq(a563, a564) {
                                                        let a565 = v7;
                                                        let a566 = 0u64;
                                                        if nat_eq(a565, a566) {
                                                            f123(v0, v1, v2, v3)
                                                        } else {
                                                            let v10: Adt7 = f108(v3.clone(), f114(f98(Str::lit("field"), f89(match v3 {
                                                                Adt7::C0(_, _, _, _, h567, _, _, _, _, _, _, _) => {
                                                                    h567
                                                                }
                                                            }), Str::lit("value"), v5))?);
                                                            let a568 = f75(v0.clone(), v4);
                                                            let a569 = 6u64;
                                                            if nat_eq(a568, a569) {
                                                                f124(v0, v1, v2, v10, {
                                                                    let a570 = v4;
                                                                    let a571 = 1u64;
                                                                    nat_add(a570, a571)?
                                                                })
                                                            } else {
                                                                let a572 = f75(v0.clone(), v4);
                                                                let a573 = 1u64;
                                                                if nat_eq(a572, a573) {
                                                                    f124(v0, v1, v2, v10, v4)
                                                                } else {
                                                                    Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `,` or `}`"))))
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        let a574 = v6;
                                                        let a575 = 43u64;
                                                        if nat_eq(a574, a575) {
                                                            let a576 = v7;
                                                            let a577 = 0u64;
                                                            if nat_eq(a576, a577) {
                                                                f125(v0, v1, v2, f108(v3, v5), v4)
                                                            } else {
                                                                Ok(f78(v2, v4, f91(f11(Str::lit("primitive")), List::cons((f11(Str::lit("result")), v5), f98(Str::lit("operation"), match v3.clone() {
                                                                    Adt7::C0(_, _, _, _, _, _, _, _, _, h578, _, _) => {
                                                                        (*h578).clone()
                                                                    }
                                                                }, Str::lit("arguments"), f79(match v3 {
                                                                    Adt7::C0(_, _, _, _, _, _, _, h579, _, _, _, _) => {
                                                                        h579
                                                                    }
                                                                }))))?))
                                                            }
                                                        } else {
                                                            let a580 = v6;
                                                            let a581 = 45u64;
                                                            if nat_eq(a580, a581) {
                                                                let a582 = v7;
                                                                let a583 = 0u64;
                                                                if nat_eq(a582, a583) {
                                                                    f126(v0, v1, v2, f116(f104(v3, v5, Adt0::C5), 2u64), v4)
                                                                } else {
                                                                    let a584 = v7;
                                                                    let a585 = 1u64;
                                                                    if nat_eq(a584, a585) {
                                                                        f126(v0, v1, v2, f116(f108(v3.clone(), f114(List::cons((f11(Str::lit("body")), v5), match v3 {
                                                                            Adt7::C0(_, _, _, _, _, _, _, _, h586, _, _, _) => {
                                                                                h586
                                                                            }
                                                                        }))?), 2u64), v4)
                                                                    } else {
                                                                        f126(v0, v1, v2, v3, v4)
                                                                    }
                                                                }
                                                            } else {
                                                                let a587 = v7;
                                                                let a588 = 0u64;
                                                                if nat_eq(a587, a588) {
                                                                    let a589 = f75(v0.clone(), v4);
                                                                    let a590 = 6u64;
                                                                    if nat_eq(a589, a590) {
                                                                        f120(v2, f116(f104(v3, v5, Adt0::C5), 1u64), {
                                                                            let a591 = v4;
                                                                            let a592 = 1u64;
                                                                            nat_add(a591, a592)?
                                                                        })
                                                                    } else {
                                                                        let m593 = f127(f84(v0.clone(), v4));
                                                                        match m593 {
                                                                            None => {
                                                                                Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected an operator or `,` after the first operand"))))
                                                                            }
                                                                            Some(v11) => {
                                                                                let a594 = f75(v0.clone(), v4);
                                                                                let a595 = 12u64;
                                                                                if nat_eq(a594, a595) {
                                                                                    f120(v2, f110(f116(f104(v3, v5, Adt0::C5), 2u64), v11, 0u64), {
                                                                                        let a596 = v4;
                                                                                        let a597 = 1u64;
                                                                                        nat_add(a596, a597)?
                                                                                    })
                                                                                } else {
                                                                                    Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected an operator or `,` after the first operand"))))
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    let a598 = v7;
                                                                    let a599 = 1u64;
                                                                    if nat_eq(a598, a599) {
                                                                        Ok(f78(v2, v4, f91(f11(Str::lit("pair")), f98(Str::lit("left"), match v3 {
                                                                            Adt7::C0(_, _, _, _, _, _, _, _, _, h600, _, _) => {
                                                                                (*h600).clone()
                                                                            }
                                                                        }, Str::lit("right"), v5))?))
                                                                    } else {
                                                                        let v12: Bytes = match v3.clone() {
                                                                            Adt7::C0(_, _, _, _, h601, _, _, _, _, _, _, _) => {
                                                                                h601
                                                                            }
                                                                        };
                                                                        let v13: bool = f36(v12.clone(), f11(Str::lit("implies")));
                                                                        Ok(f78(v2, v4, f91(v12, List::cons((if v13 {
                                                                            f11(Str::lit("premise"))
                                                                        } else {
                                                                            f11(Str::lit("left"))
                                                                        }, match v3 {
                                                                            Adt7::C0(_, _, _, _, _, _, _, _, _, h602, _, _) => {
                                                                                (*h602).clone()
                                                                            }
                                                                        }), List::cons((if v13 {
                                                                            f11(Str::lit("conclusion"))
                                                                        } else {
                                                                            f11(Str::lit("right"))
                                                                        }, v5), List::<(Bytes, Adt0)>::nil())))?))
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
                }
            }
        }
    }
}

pub fn f65(v0: u8, v1: u8, v2: u8) -> bool {
    let m605 = {
        let a603 = v0;
        let a604 = v1;
        fixed_u8::checked_sub(a603, a604)
    };
    match m605 {
        None => {
            false
        }
        Some(_) => {
            let m608 = {
                let a606 = v2;
                let a607 = v0;
                fixed_u8::checked_sub(a606, a607)
            };
            match m608 {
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

pub fn f66(v0: Fn6, p613: u64, p614: Adt9) -> R<(Adt9, bool)> {
    let m612 = (p613, p614);
    {
        let mut m612 = m612;
        loop {
            let step = {
                let (v1, v2) = m612;
                let m609 = v1;
                if m609 == 0 {
                    Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m609 - 1;
                    let m611 = {
                        let c610: Fn6 = v0.clone();
                        c610.apply(v2.clone())?
                    };
                    match m611 {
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
                Ok(next) => { m612 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f67(v0: u64, v1: Bytes, v2: Adt9) -> R<Option<Adt9>> {
    f128(v1, v0, v2)
}

pub fn f68(v0: List<Bytes>) -> Bytes {
    let m617 = {
        let (h615, _) = f129(Fn8::F130, {
            let a616 = v0.clone();
            length_list(a616)
        }, v0);
        h615
    };
    match m617.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, _)) => {
            v1
        }
    }
}

pub fn f69(v0: List<Bytes>) -> List<Bytes> {
    f131(Fn9::F132, List::<Bytes>::nil(), v0)
}

pub fn f70(v0: Fn7, p622: u64, p623: u64) -> R<(u64, bool)> {
    let m621 = (p622, p623);
    {
        let mut m621 = m621;
        loop {
            let step = {
                let (v1, v2) = m621;
                let m618 = v1;
                if m618 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m618 - 1;
                    let m620 = {
                        let c619: Fn7 = v0.clone();
                        c619.apply(v2)?
                    };
                    match m620 {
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
                Ok(next) => { m621 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f71(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f133(v1, v0, v2)
}

pub fn f72(v0: Bytes, v1: Adt10) -> R<Option<Adt10>> {
    let v2: u64 = match v1.clone() {
        Adt10::C0(h624, _) => {
            h624
        }
    };
    let m625 = f41(v0, v2);
    match m625 {
        None => {
            Ok(None::<Adt10>)
        }
        Some(v3) => {
            Ok(Some(Adt10::C0({
                let a626 = v2;
                let a627 = 1u64;
                nat_add(a626, a627)?
            }, {
                let a674 = {
                    let v4: u8 = v3;
                    let a672 = {
                        let a648 = {
                            let a636 = {
                                let a630 = {
                                    let a628 = v4;
                                    let a629 = 128u8;
                                    fixed_u8::bit_and(a628, a629)
                                };
                                let a631 = 128u8;
                                if equal(a630, a631) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a637 = {
                                let a634 = {
                                    let a632 = v4;
                                    let a633 = 64u8;
                                    fixed_u8::bit_and(a632, a633)
                                };
                                let a635 = 64u8;
                                if equal(a634, a635) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a636, a637)?
                        };
                        let a649 = {
                            let a646 = {
                                let a640 = {
                                    let a638 = v4;
                                    let a639 = 32u8;
                                    fixed_u8::bit_and(a638, a639)
                                };
                                let a641 = 32u8;
                                if equal(a640, a641) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a647 = {
                                let a644 = {
                                    let a642 = v4;
                                    let a643 = 16u8;
                                    fixed_u8::bit_and(a642, a643)
                                };
                                let a645 = 16u8;
                                if equal(a644, a645) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a646, a647)?
                        };
                        nat_add(a648, a649)?
                    };
                    let a673 = {
                        let a670 = {
                            let a658 = {
                                let a652 = {
                                    let a650 = v4;
                                    let a651 = 8u8;
                                    fixed_u8::bit_and(a650, a651)
                                };
                                let a653 = 8u8;
                                if equal(a652, a653) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a659 = {
                                let a656 = {
                                    let a654 = v4;
                                    let a655 = 4u8;
                                    fixed_u8::bit_and(a654, a655)
                                };
                                let a657 = 4u8;
                                if equal(a656, a657) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a658, a659)?
                        };
                        let a671 = {
                            let a668 = {
                                let a662 = {
                                    let a660 = v4;
                                    let a661 = 2u8;
                                    fixed_u8::bit_and(a660, a661)
                                };
                                let a663 = 2u8;
                                if equal(a662, a663) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a669 = {
                                let a666 = {
                                    let a664 = v4;
                                    let a665 = 1u8;
                                    fixed_u8::bit_and(a664, a665)
                                };
                                let a667 = 1u8;
                                if equal(a666, a667) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a668, a669)?
                        };
                        nat_add(a670, a671)?
                    };
                    nat_add(a672, a673)?
                };
                let a675 = 47u64;
                if nat_eq(a674, a675) {
                    let a676 = v2;
                    let a677 = 1u64;
                    nat_add(a676, a677)?
                } else {
                    match v1 {
                        Adt10::C0(_, h678) => {
                            h678
                        }
                    }
                }
            })))
        }
    }
}

pub fn f73(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: Bytes) -> Adt6 {
    f113(v2, f111(v0, v1, v3), v4)
}

pub fn f74(v0: Adt6, v1: u64, v2: u64, v3: Adt2, v4: u64) -> Adt6 {
    Adt6::C0(v1, match v0.clone() {
        Adt6::C0(_, h679, _, _, _, _, _, _, _) => {
            h679
        }
    }, std::rc::Rc::new(Adt0::C5), 0u64, v2, std::rc::Rc::new(v3), v4, None::<Adt1>, match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, h680) => {
            h680
        }
    })
}

pub fn f75(v0: List<Adt3>, v1: u64) -> u64 {
    f134(v0, v1)
}

pub fn f76(v0: List<Adt3>, v1: u64, v2: u64) -> R<Adt12> {
    let v3: Adt12 = f103(v0.clone(), v1, v2, f11(Str::lit("a name")))?;
    let m682 = match v3.clone() {
        Adt12::C0(_, _, h681) => {
            h681
        }
    };
    match m682 {
        None => {
            let v5: u64 = match v3.clone() {
                Adt12::C0(_, h683, _) => {
                    h683
                }
            };
            let a684 = f75(v0.clone(), v5);
            let a685 = 9u64;
            if nat_eq(a684, a685) {
                let v6: Adt12 = f103(v0, v1, {
                    let a686 = v5;
                    let a687 = 1u64;
                    nat_add(a686, a687)?
                }, f11(Str::lit("a name after `::`")))?;
                let m689 = match v6.clone() {
                    Adt12::C0(_, _, h688) => {
                        h688
                    }
                };
                match m689 {
                    None => {
                        Ok(Adt12::C0(std::rc::Rc::new(f114(f98(Str::lit("module"), match v3 {
                            Adt12::C0(h690, _, _) => {
                                (*h690).clone()
                            }
                        }, Str::lit("name"), match v6.clone() {
                            Adt12::C0(h691, _, _) => {
                                (*h691).clone()
                            }
                        }))?), match v6 {
                            Adt12::C0(_, h692, _) => {
                                h692
                            }
                        }, None::<Adt1>))
                    }
                    Some(_) => {
                        Ok(v6)
                    }
                }
            } else {
                Ok(Adt12::C0(std::rc::Rc::new(f114(f94(Str::lit("name"), match v3 {
                    Adt12::C0(h693, _, _) => {
                        (*h693).clone()
                    }
                }))?), v5, None::<Adt1>))
            }
        }
        Some(_) => {
            Ok(v3)
        }
    }
}

pub fn f77(v0: Adt6, v1: Option<Adt1>) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h694, _, _, _, _, _, _, _, _) => {
            h694
        }
    }, match v0.clone() {
        Adt6::C0(_, h695, _, _, _, _, _, _, _) => {
            h695
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, h696, _, _, _, _, _, _) => {
            (*h696).clone()
        }
    }), 9u64, match v0.clone() {
        Adt6::C0(_, _, _, _, h697, _, _, _, _) => {
            h697
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h698, _, _, _) => {
            (*h698).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h699, _, _) => {
            h699
        }
    }, v1, match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, h700) => {
            h700
        }
    })
}

pub fn f78(v0: Adt6, v1: u64, v2: Adt0) -> Adt6 {
    Adt6::C0(v1, match v0.clone() {
        Adt6::C0(_, h701, _, _, _, _, _, _, _) => {
            h701
        }
    }, std::rc::Rc::new(v2), 1u64, match v0.clone() {
        Adt6::C0(_, _, _, _, h702, _, _, _, _) => {
            h702
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h703, _, _, _) => {
            (*h703).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h704, _, _) => {
            h704
        }
    }, None::<Adt1>, match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, h705) => {
            h705
        }
    })
}

pub fn f79(v0: List<Adt0>) -> Adt0 {
    Adt0::C3(std::rc::Rc::new(f135(v0)))
}

pub fn f80(v0: Adt0, v1: Adt2) -> R<Adt2> {
    let m706 = v1;
    match m706 {
        Adt2::C0 => {
            Ok(Adt2::C5)
        }
        Adt2::C1 => {
            Ok(Adt2::C5)
        }
        Adt2::C2 => {
            Ok(Adt2::C5)
        }
        Adt2::C3 => {
            Ok(Adt2::C5)
        }
        Adt2::C4(r707) => {
            let v2 = (*r707).clone();
            f12(v0, v2)
        }
        Adt2::C5 => {
            Ok(Adt2::C5)
        }
    }
}

pub fn f81(v0: Adt6, v1: Adt7, v2: u64, v3: u64, v4: Adt2, v5: u64) -> Adt6 {
    Adt6::C0(v2, List::cons(v1, match v0.clone() {
        Adt6::C0(_, h708, _, _, _, _, _, _, _) => {
            h708
        }
    }), std::rc::Rc::new(Adt0::C5), 0u64, v3, std::rc::Rc::new(v4), v5, None::<Adt1>, match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, h709) => {
            h709
        }
    })
}

pub fn f82(v0: List<Adt3>, v1: u64, v2: Adt0, v3: Adt6, v4: Adt7, v5: u64) -> R<Adt6> {
    let v6: u64 = f75(v0.clone(), v5);
    let a710 = v6;
    let a711 = 1u64;
    if nat_eq(a710, a711) {
        Ok(f78(v3, {
            let a712 = v5;
            let a713 = 1u64;
            nat_add(a712, a713)?
        }, f114(match v4 {
            Adt7::C0(_, _, _, _, _, _, _, _, h714, _, _, _) => {
                h714
            }
        })?))
    } else {
        let v7: u64 = f111(v0.clone(), v1, v5);
        let v8: Bytes = f84(v0.clone(), v5);
        let a715 = v6;
        let a716 = 11u64;
        if if nat_eq(a715, a716) {
            true
        } else {
            f85({
                let a717 = v6;
                let a718 = 12u64;
                nat_eq(a717, a718)
            }, f86(v8.clone())?)
        } {
            let a721 = f75(v0.clone(), {
                let a719 = v5;
                let a720 = 1u64;
                nat_add(a719, a720)?
            });
            let a722 = 7u64;
            if nat_eq(a721, a722) {
                Ok(f81(v3, f110(v4.clone(), v8.clone(), v7), {
                    let a723 = v5;
                    let a724 = 2u64;
                    nat_add(a723, a724)?
                }, 0u64, f136(v2, match v4.clone() {
                    Adt7::C0(_, _, _, _, _, _, h725, _, _, _, _, _) => {
                        h725
                    }
                }, v8)?, {
                    let a727 = match v4 {
                        Adt7::C0(_, _, h726, _, _, _, _, _, _, _, _, _) => {
                            h726
                        }
                    };
                    let a728 = 1u64;
                    nat_add(a727, a728)?
                }))
            } else {
                Ok(f73(v0, v1, v3, {
                    let a729 = v5;
                    let a730 = 1u64;
                    nat_add(a729, a730)?
                }, f11(Str::lit("expected `:` after a member name"))))
            }
        } else {
            Ok(f113(v3, v7, f11(Str::lit("expected a member name"))))
        }
    }
}

pub fn f83(v0: Adt0, v1: Adt2) -> Option<Adt0> {
    let m731 = v1;
    match m731 {
        Adt2::C0 => {
            None::<Adt0>
        }
        Adt2::C1 => {
            None::<Adt0>
        }
        Adt2::C2 => {
            None::<Adt0>
        }
        Adt2::C3 => {
            f13(v0, f11(Str::lit("parameter")))
        }
        Adt2::C4(r732) => {
            let v2 = (*r732).clone();
            Some(v2)
        }
        Adt2::C5 => {
            None::<Adt0>
        }
    }
}

pub fn f84(v0: List<Adt3>, v1: u64) -> Bytes {
    f137(v0, v1)
}

pub fn f85(v0: bool, v1: bool) -> bool {
    if v0 {
        v1
    } else {
        false
    }
}

pub fn f86(v0: Bytes) -> R<bool> {
    let a734 = {
        let a733 = v0.clone();
        length_bytes(a733)
    };
    let a735 = 0u64;
    if nat_eq(a734, a735) {
        Ok(false)
    } else {
        if f138(f139(v0.clone(), 0u64)?) {
            let a737 = f140(v0.clone(), 1u64)?;
            let a738 = {
                let a736 = v0.clone();
                length_bytes(a736)
            };
            if nat_eq(a737, a738) {
                let a739 = f141(v0);
                Ok(bool_not(a739))
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

pub fn f87(v0: Bytes) -> R<bool> {
    Ok(f85({
        let a741 = 0u64;
        let a742 = {
            let a740 = v0.clone();
            length_bytes(a740)
        };
        nat_lt(a741, a742)
    }, {
        let a744 = f142(v0.clone(), 0u64)?;
        let a745 = {
            let a743 = v0;
            length_bytes(a743)
        };
        nat_eq(a744, a745)
    }))
}

pub fn f88(v0: Adt0, v1: Adt2, v2: Bytes) -> R<Option<Adt0>> {
    let m746 = v1;
    match m746 {
        Adt2::C0 => {
            let m747 = f13(v0.clone(), f11(Str::lit("term")));
            match m747 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v3) => {
                    f143(v0, v3, v2)
                }
            }
        }
        Adt2::C1 => {
            let m748 = f13(v0.clone(), f11(Str::lit("type")));
            match m748 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v4) => {
                    f143(v0, v4, v2)
                }
            }
        }
        Adt2::C2 => {
            Ok(None::<Adt0>)
        }
        Adt2::C3 => {
            Ok(None::<Adt0>)
        }
        Adt2::C4(r749) => {
            let v5 = (*r749).clone();
            if f144(v0.clone(), v5.clone())? {
                f143(v0, v5, v2)
            } else {
                Ok(Some(v5))
            }
        }
        Adt2::C5 => {
            Ok(None::<Adt0>)
        }
    }
}

pub fn f89(v0: Bytes) -> Adt0 {
    Adt0::C2(v0)
}

pub fn f90(v0: Bytes) -> Option<Bytes> {
    if f36(v0.clone(), f11(Str::lit("Bool"))) {
        Some(f11(Str::lit("bool")))
    } else {
        if f36(v0.clone(), f11(Str::lit("Bytes"))) {
            Some(f11(Str::lit("bytes")))
        } else {
            if f36(v0.clone(), f11(Str::lit("Int"))) {
                Some(f11(Str::lit("int")))
            } else {
                if f36(v0.clone(), f11(Str::lit("Int8"))) {
                    Some(f11(Str::lit("int8")))
                } else {
                    if f36(v0.clone(), f11(Str::lit("Int16"))) {
                        Some(f11(Str::lit("int16")))
                    } else {
                        if f36(v0.clone(), f11(Str::lit("Int32"))) {
                            Some(f11(Str::lit("int32")))
                        } else {
                            if f36(v0.clone(), f11(Str::lit("Int64"))) {
                                Some(f11(Str::lit("int64")))
                            } else {
                                if f36(v0.clone(), f11(Str::lit("Nat"))) {
                                    Some(f11(Str::lit("nat")))
                                } else {
                                    if f36(v0.clone(), f11(Str::lit("Ordering"))) {
                                        Some(f11(Str::lit("ordering")))
                                    } else {
                                        if f36(v0.clone(), f11(Str::lit("Prop"))) {
                                            Some(f11(Str::lit("prop")))
                                        } else {
                                            if f36(v0.clone(), f11(Str::lit("String"))) {
                                                Some(f11(Str::lit("string")))
                                            } else {
                                                if f36(v0.clone(), f11(Str::lit("Type"))) {
                                                    Some(f11(Str::lit("type")))
                                                } else {
                                                    if f36(v0.clone(), f11(Str::lit("UInt8"))) {
                                                        Some(f11(Str::lit("uint8")))
                                                    } else {
                                                        if f36(v0.clone(), f11(Str::lit("UInt16"))) {
                                                            Some(f11(Str::lit("uint16")))
                                                        } else {
                                                            if f36(v0.clone(), f11(Str::lit("UInt32"))) {
                                                                Some(f11(Str::lit("uint32")))
                                                            } else {
                                                                if f36(v0.clone(), f11(Str::lit("UInt64"))) {
                                                                    Some(f11(Str::lit("uint64")))
                                                                } else {
                                                                    if f36(v0.clone(), f11(Str::lit("Unit"))) {
                                                                        Some(f11(Str::lit("unit")))
                                                                    } else {
                                                                        if f36(v0.clone(), f11(Str::lit("ContractViolation"))) {
                                                                            Some(f11(Str::lit("contract_violation")))
                                                                        } else {
                                                                            if f36(v0, f11(Str::lit("ReasoningFailure"))) {
                                                                                Some(f11(Str::lit("reasoning_failure")))
                                                                            } else {
                                                                                None::<Bytes>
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
                        }
                    }
                }
            }
        }
    }
}

pub fn f91(v0: Bytes, v1: List<(Bytes, Adt0)>) -> R<Adt0> {
    f114(List::cons((f11(Str::lit("kind")), Adt0::C2(v0)), v1))
}

pub fn f92(v0: Bytes, v1: Bytes) -> bool {
    let m754 = {
        let a751 = v0;
        let a752 = 0u64;
        let a753 = {
            let a750 = v1.clone();
            length_bytes(a750)
        };
        slice_bytes(a751, a752, a753)
    };
    match m754 {
        None => {
            false
        }
        Some(v2) => {
            let a755 = v2;
            let a756 = v1;
            equal(a755, a756)
        }
    }
}

pub fn f93(v0: Bytes, v1: u64) -> Bytes {
    f47(v0.clone(), v1, {
        let a758 = {
            let a757 = v0;
            length_bytes(a757)
        };
        let a759 = v1;
        nat_sub(a758, a759)
    })
}

pub fn f94(v0: Str, v1: Adt0) -> List<(Bytes, Adt0)> {
    List::cons((f11(v0), v1), List::<(Bytes, Adt0)>::nil())
}

pub fn f95(v0: Bytes, v1: List<Bytes>) -> bool {
    f145(Fn10::F146(v0), false, v1)
}

pub fn f96() -> List<Bytes> {
    List::cons(f11(Str::lit("List")), List::cons(f11(Str::lit("Option")), List::cons(f11(Str::lit("Result")), List::cons(f11(Str::lit("Set")), List::cons(f11(Str::lit("Map")), List::cons(f11(Str::lit("Fn")), List::<Bytes>::nil()))))))
}

pub fn f97(v0: Bytes, v1: Bytes) -> Bytes {
    let a760 = v0;
    let a761 = v1;
    append_bytes(a760, a761)
}

pub fn f98(v0: Str, v1: Adt0, v2: Str, v3: Adt0) -> List<(Bytes, Adt0)> {
    List::cons((f11(v0), v1), List::cons((f11(v2), v3), List::<(Bytes, Adt0)>::nil()))
}

pub fn f99(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: u64) -> R<Adt6> {
    let v5: Bytes = f84(v0.clone(), v3);
    let v6: bool = {
        let a762 = f75(v0.clone(), v3);
        let a763 = 12u64;
        nat_eq(a762, a763)
    };
    if f85(v6, if f36(v5.clone(), f11(Str::lit("List"))) {
        true
    } else {
        if f36(v5.clone(), f11(Str::lit("Set"))) {
            true
        } else {
            f36(v5.clone(), f11(Str::lit("Option")))
        }
    }) {
        Ok(f81(v2, f110(f6(12u64, v4), v5, 0u64), {
            let a764 = v3;
            let a765 = 1u64;
            nat_add(a764, a765)?
        }, 2u64, Adt2::C1, {
            let a766 = v4;
            let a767 = 1u64;
            nat_add(a766, a767)?
        }))
    } else {
        if f85(v6, if f36(v5.clone(), f11(Str::lit("Result"))) {
            true
        } else {
            f36(v5.clone(), f11(Str::lit("Map")))
        }) {
            Ok(f81(v2, f110(f6(13u64, v4), v5, 0u64), {
                let a768 = v3;
                let a769 = 1u64;
                nat_add(a768, a769)?
            }, 2u64, Adt2::C1, {
                let a770 = v4;
                let a771 = 1u64;
                nat_add(a770, a771)?
            }))
        } else {
            if f85(v6, f36(v5.clone(), f11(Str::lit("Fn")))) {
                let a774 = f75(v0.clone(), {
                    let a772 = v3;
                    let a773 = 1u64;
                    nat_add(a772, a773)?
                });
                let a775 = 4u64;
                if nat_eq(a774, a775) {
                    f117(v0, v1, v2, f6(14u64, v4), {
                        let a776 = v3;
                        let a777 = 2u64;
                        nat_add(a776, a777)?
                    })
                } else {
                    Ok(f73(v0, v1, v2, {
                        let a778 = v3;
                        let a779 = 1u64;
                        nat_add(a778, a779)?
                    }, f11(Str::lit("expected `(` before the parameter types"))))
                }
            } else {
                let v7: u64 = {
                    let a782 = f75(v0.clone(), {
                        let a780 = v3;
                        let a781 = 1u64;
                        nat_add(a780, a781)?
                    });
                    let a783 = 9u64;
                    if nat_eq(a782, a783) {
                        3u64
                    } else {
                        1u64
                    }
                };
                let v8: bool = f119(v0.clone(), {
                    let a784 = v3;
                    let a785 = v7;
                    nat_add(a784, a785)?
                }, f11(Str::lit("*")));
                if f85(v6, f85(!v8, f85(!f92(v5.clone(), f11(Str::lit("'"))), !f147(v5)))) {
                    let v9: Adt12 = f76(v0.clone(), v1, v3)?;
                    let m787 = match v9.clone() {
                        Adt12::C0(_, _, h786) => {
                            h786
                        }
                    };
                    match m787 {
                        None => {
                            f118(v0, v1, v2, f104(f6(16u64, v4), match v9.clone() {
                                Adt12::C0(h789, _, _) => {
                                    (*h789).clone()
                                }
                            }, Adt0::C5), match v9 {
                                Adt12::C0(_, h790, _) => {
                                    h790
                                }
                            })
                        }
                        Some(_) => {
                            Ok(f77(v2, match v9 {
                                Adt12::C0(_, _, h788) => {
                                    h788
                                }
                            }))
                        }
                    }
                } else {
                    Ok(f81(v2, f6(17u64, v4), v3, 2u64, Adt2::C1, {
                        let a791 = v4;
                        let a792 = 1u64;
                        nat_add(a791, a792)?
                    }))
                }
            }
        }
    }
}

pub fn f100(v0: List<Adt3>, v1: u64) -> R<Bytes> {
    let m793 = f148(v0, v1);
    match m793 {
        None => {
            Ok(f150(Str::lit("the end of the text")))
        }
        Some(v2) => {
            f149(match v2 {
                Adt3::C0(h794, _, _) => {
                    (*h794).clone()
                }
            })
        }
    }
}

pub fn f101(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: u64) -> R<Adt6> {
    let v5: u64 = f75(v0.clone(), v3);
    let v6: Bytes = f84(v0.clone(), v3);
    let a795 = v5;
    let a796 = 5u64;
    if nat_eq(a795, a796) {
        Ok(f78(v2, v3, f91(f11(Str::lit("unit")), List::<(Bytes, Adt0)>::nil())?))
    } else {
        let a797 = v5;
        let a798 = 12u64;
        if nat_eq(a797, a798) {
            let v7: Bytes = if f92(v6.clone(), f11(Str::lit("-"))) {
                f93(v6.clone(), 1u64)
            } else {
                v6.clone()
            };
            if f85(f87(v7)?, {
                let a801 = f75(v0.clone(), {
                    let a799 = v3;
                    let a800 = 1u64;
                    nat_add(a799, a800)?
                });
                let a802 = 7u64;
                nat_eq(a801, a802)
            }) {
                f151(v0, v1, v2, v3, v6)
            } else {
                let v8: bool = f85(f36(v6.clone(), f11(Str::lit("let"))), f119(v0.clone(), {
                    let a803 = v3;
                    let a804 = 2u64;
                    nat_add(a803, a804)?
                }, f11(Str::lit("name"))));
                let v9: Bytes = if f85({
                    let a807 = f75(v0.clone(), {
                        let a805 = v3;
                        let a806 = 1u64;
                        nat_add(a805, a806)?
                    });
                    let a808 = 0u64;
                    nat_eq(a807, a808)
                }, !v8) {
                    f11(Str::lit(""))
                } else {
                    v6
                };
                f152(v0, v1, v2, v3, v4, v9)
            }
        } else {
            f120(v2, f6(47u64, v4), v3)
        }
    }
}

pub fn f102(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: Bytes) -> R<Adt6> {
    let v5: u64 = f111(v0, v1, v3);
    if f36(v4.clone(), f11(Str::lit("true"))) {
        Ok(f78(v2, {
            let a809 = v3;
            let a810 = 1u64;
            nat_add(a809, a810)?
        }, f91(f11(Str::lit("bool")), f94(Str::lit("value"), Adt0::C0(true)))?))
    } else {
        if f36(v4.clone(), f11(Str::lit("false"))) {
            Ok(f78(v2, {
                let a811 = v3;
                let a812 = 1u64;
                nat_add(a811, a812)?
            }, f91(f11(Str::lit("bool")), f94(Str::lit("value"), Adt0::C0(false)))?))
        } else {
            if f87(v4.clone())? {
                if f85({
                    let a814 = 1u64;
                    let a815 = {
                        let a813 = v4.clone();
                        length_bytes(a813)
                    };
                    nat_lt(a814, a815)
                }, f92(v4.clone(), f11(Str::lit("0")))) {
                    Ok(f113(v2, v5, f97(f153(v4), f11(Str::lit(" has a leading zero")))))
                } else {
                    Ok(f78(v2, {
                        let a816 = v3;
                        let a817 = 1u64;
                        nat_add(a816, a817)?
                    }, f91(f11(Str::lit("nat")), f94(Str::lit("value"), f89(v4)))?))
                }
            } else {
                if f92(v4.clone(), f11(Str::lit("0x"))) {
                    if f154(f93(v4.clone(), 2u64))? {
                        Ok(f78(v2, {
                            let a818 = v3;
                            let a819 = 1u64;
                            nat_add(a818, a819)?
                        }, f91(f11(Str::lit("bytes")), f94(Str::lit("hex"), f89(f93(v4, 2u64))))?))
                    } else {
                        Ok(f113(v2, v5, f11(Str::lit("a byte string is `0x` and an even number of lower-case hexadecimal digits"))))
                    }
                } else {
                    if f155(v4.clone())? {
                        Ok(f78(v2, {
                            let a820 = v3;
                            let a821 = 1u64;
                            nat_add(a820, a821)?
                        }, f91(f11(Str::lit("var")), f94(Str::lit("name"), f89(v4)))?))
                    } else {
                        Ok(f113(v2, v5, if f95(v4.clone(), f156()) {
                            f97(f97(f97(f153(v4.clone()), f11(Str::lit(" is a keyword; write `var{name: "))), v4), f11(Str::lit("}` for a variable of that name")))
                        } else {
                            f97(f153(v4), f11(Str::lit(" is not a term")))
                        }))
                    }
                }
            }
        }
    }
}

pub fn f103(v0: List<Adt3>, v1: u64, v2: u64, v3: Bytes) -> R<Adt12> {
    let v4: Bytes = f84(v0.clone(), v2);
    if f85({
        let a822 = f75(v0.clone(), v2);
        let a823 = 12u64;
        nat_eq(a822, a823)
    }, f86(v4.clone())?) {
        Ok(Adt12::C0(std::rc::Rc::new(f89(v4)), {
            let a824 = v2;
            let a825 = 1u64;
            nat_add(a824, a825)?
        }, None::<Adt1>))
    } else {
        Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), v2, f157(f111(v0.clone(), v1, v2), f97(f97(f97(f11(Str::lit("expected ")), v3), f11(Str::lit(", found "))), f100(v0, v2)?))))
    }
}

pub fn f104(v0: Adt7, v1: Adt0, v2: Adt0) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h826, _, _, _, _, _, _, _, _, _, _, _) => {
            h826
        }
    }, match v0.clone() {
        Adt7::C0(_, h827, _, _, _, _, _, _, _, _, _, _) => {
            h827
        }
    }, match v0.clone() {
        Adt7::C0(_, _, h828, _, _, _, _, _, _, _, _, _) => {
            h828
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, h829, _, _, _, _, _, _, _, _) => {
            h829
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, h830, _, _, _, _, _, _, _) => {
            h830
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, h831, _, _, _, _, _, _) => {
            (*h831).clone()
        }
    }), match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, h832, _, _, _, _, _) => {
            h832
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h833, _, _, _, _) => {
            h833
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, h834, _, _, _) => {
            h834
        }
    }, std::rc::Rc::new(v1), std::rc::Rc::new(v2), match v0 {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h835) => {
            h835
        }
    })
}

pub fn f105(v0: List<Adt3>, v1: u64, v2: u64, v3: u64) -> R<Adt13> {
    let (h836, _) = f158(Fn11::F159(v1, v0.clone()), {
        let a840 = {
            let a838 = {
                let a837 = v0;
                length_list(a837)
            };
            let a839 = 4u64;
            nat_mul(a838, a839)?
        };
        let a841 = 8u64;
        nat_add(a840, a841)?
    }, Adt13::C0(v2, v3, 0u64, List::<Adt14>::nil(), std::rc::Rc::new(Adt0::C5), None::<Adt1>))?;
    Ok(h836)
}

pub fn f106(v0: List<Adt3>, _: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let a842 = f75(v0, v4);
    let a843 = 3u64;
    if nat_eq(a842, a843) {
        Ok(f78(v2, {
            let a844 = v4;
            let a845 = 1u64;
            nat_add(a844, a845)?
        }, f79(match v3 {
            Adt7::C0(_, _, _, _, _, _, _, h846, _, _, _, _) => {
                h846
            }
        })))
    } else {
        f115(v2, v3, v4)
    }
}

pub fn f107(v0: Adt7, v1: (u64, u64), v2: u64) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h847, _, _, _, _, _, _, _, _, _, _, _) => {
            h847
        }
    }, match v0.clone() {
        Adt7::C0(_, h848, _, _, _, _, _, _, _, _, _, _) => {
            h848
        }
    }, match v0.clone() {
        Adt7::C0(_, _, h849, _, _, _, _, _, _, _, _, _) => {
            h849
        }
    }, v2, match v0.clone() {
        Adt7::C0(_, _, _, _, h850, _, _, _, _, _, _, _) => {
            h850
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, h851, _, _, _, _, _, _) => {
            (*h851).clone()
        }
    }), match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, h852, _, _, _, _, _) => {
            h852
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h853, _, _, _, _) => {
            h853
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, h854, _, _, _) => {
            h854
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, h855, _, _) => {
            (*h855).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, h856, _) => {
            (*h856).clone()
        }
    }), List::cons(v1, match v0 {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h857) => {
            h857
        }
    }))
}

pub fn f108(v0: Adt7, v1: Adt0) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h858, _, _, _, _, _, _, _, _, _, _, _) => {
            h858
        }
    }, match v0.clone() {
        Adt7::C0(_, h859, _, _, _, _, _, _, _, _, _, _) => {
            h859
        }
    }, match v0.clone() {
        Adt7::C0(_, _, h860, _, _, _, _, _, _, _, _, _) => {
            h860
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, h861, _, _, _, _, _, _, _, _) => {
            h861
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, h862, _, _, _, _, _, _, _) => {
            h862
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, h863, _, _, _, _, _, _) => {
            (*h863).clone()
        }
    }), match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, h864, _, _, _, _, _) => {
            h864
        }
    }, List::cons(v1, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h865, _, _, _, _) => {
            h865
        }
    }), match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, h866, _, _, _) => {
            h866
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, h867, _, _) => {
            (*h867).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, h868, _) => {
            (*h868).clone()
        }
    }), match v0 {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h869) => {
            h869
        }
    })
}

pub fn f109(v0: List<Adt3>, v1: u64) -> u64 {
    let a870 = v1;
    let a871 = 0u64;
    if nat_eq(a870, a871) {
        0u64
    } else {
        let m874 = f148(v0, {
            let a872 = v1;
            let a873 = 1u64;
            nat_sub(a872, a873)
        });
        match m874 {
            None => {
                0u64
            }
            Some(v2) => {
                match v2 {
                    Adt3::C0(_, _, h875) => {
                        h875
                    }
                }
            }
        }
    }
}

pub fn f110(v0: Adt7, v1: Bytes, v2: u64) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h876, _, _, _, _, _, _, _, _, _, _, _) => {
            h876
        }
    }, match v0.clone() {
        Adt7::C0(_, h877, _, _, _, _, _, _, _, _, _, _) => {
            h877
        }
    }, match v0.clone() {
        Adt7::C0(_, _, h878, _, _, _, _, _, _, _, _, _) => {
            h878
        }
    }, v2, v1, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, h879, _, _, _, _, _, _) => {
            (*h879).clone()
        }
    }), match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, h880, _, _, _, _, _) => {
            h880
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h881, _, _, _, _) => {
            h881
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, h882, _, _, _) => {
            h882
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, h883, _, _) => {
            (*h883).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, h884, _) => {
            (*h884).clone()
        }
    }), match v0 {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h885) => {
            h885
        }
    })
}

pub fn f111(v0: List<Adt3>, v1: u64, v2: u64) -> u64 {
    let m886 = f148(v0, v2);
    match m886 {
        None => {
            v1
        }
        Some(v3) => {
            match v3 {
                Adt3::C0(_, h887, _) => {
                    h887
                }
            }
        }
    }
}

pub fn f112(v0: List<(Bytes, Adt0)>, v1: Bytes) -> bool {
    f160(Fn12::F161(v1), false, v0)
}

pub fn f113(v0: Adt6, v1: u64, v2: Bytes) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h888, _, _, _, _, _, _, _, _) => {
            h888
        }
    }, match v0.clone() {
        Adt6::C0(_, h889, _, _, _, _, _, _, _) => {
            h889
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, h890, _, _, _, _, _, _) => {
            (*h890).clone()
        }
    }), 9u64, match v0.clone() {
        Adt6::C0(_, _, _, _, h891, _, _, _, _) => {
            h891
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h892, _, _, _) => {
            (*h892).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h893, _, _) => {
            h893
        }
    }, f157(v1, v2), match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, h894) => {
            h894
        }
    })
}

pub fn f114(v0: List<(Bytes, Adt0)>) -> R<Adt0> {
    Ok(Adt0::C4(std::rc::Rc::new(f162(f163(v0)?))))
}

pub fn f115(v0: Adt6, v1: Adt7, v2: u64) -> R<Adt6> {
    Ok(f81(v0, v1.clone(), v2, 2u64, Adt2::C1, {
        let a896 = match v1 {
            Adt7::C0(_, _, h895, _, _, _, _, _, _, _, _, _) => {
                h895
            }
        };
        let a897 = 1u64;
        nat_add(a896, a897)?
    }))
}

pub fn f116(v0: Adt7, v1: u64) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h898, _, _, _, _, _, _, _, _, _, _, _) => {
            h898
        }
    }, v1, match v0.clone() {
        Adt7::C0(_, _, h899, _, _, _, _, _, _, _, _, _) => {
            h899
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, h900, _, _, _, _, _, _, _, _) => {
            h900
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, h901, _, _, _, _, _, _, _) => {
            h901
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, h902, _, _, _, _, _, _) => {
            (*h902).clone()
        }
    }), match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, h903, _, _, _, _, _) => {
            h903
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h904, _, _, _, _) => {
            h904
        }
    }, match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, h905, _, _, _) => {
            h905
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, h906, _, _) => {
            (*h906).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, h907, _) => {
            (*h907).clone()
        }
    }), match v0 {
        Adt7::C0(_, _, _, _, _, _, _, _, _, _, _, h908) => {
            h908
        }
    })
}

pub fn f117(v0: List<Adt3>, _: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let a909 = f75(v0, v4);
    let a910 = 5u64;
    if nat_eq(a909, a910) {
        f115(v2, f116(v3, 1u64), {
            let a911 = v4;
            let a912 = 1u64;
            nat_add(a911, a912)?
        })
    } else {
        f115(v2, v3, v4)
    }
}

pub fn f118(v0: List<Adt3>, _: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let a913 = f75(v0, v4);
    let a914 = 5u64;
    if nat_eq(a913, a914) {
        Ok(f78(v2, v4, f91(f11(Str::lit("named")), f98(Str::lit("member"), match v3.clone() {
            Adt7::C0(_, _, _, _, _, _, _, _, _, h915, _, _) => {
                (*h915).clone()
            }
        }, Str::lit("arguments"), f79(match v3 {
            Adt7::C0(_, _, _, _, _, _, _, h916, _, _, _, _) => {
                h916
            }
        })))?))
    } else {
        f115(v2, v3, v4)
    }
}

pub fn f119(v0: List<Adt3>, v1: u64, v2: Bytes) -> bool {
    f85({
        let a917 = f75(v0.clone(), v1);
        let a918 = 12u64;
        nat_eq(a917, a918)
    }, f36(f84(v0, v1), v2))
}

pub fn f120(v0: Adt6, v1: Adt7, v2: u64) -> R<Adt6> {
    Ok(f81(v0, v1.clone(), v2, 3u64, Adt2::C0, {
        let a920 = match v1 {
            Adt7::C0(_, _, h919, _, _, _, _, _, _, _, _, _) => {
                h919
            }
        };
        let a921 = 1u64;
        nat_add(a920, a921)?
    }))
}

pub fn f121(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let a922 = f75(v0.clone(), v4);
    let a923 = 4u64;
    if nat_eq(a922, a923) {
        f164(v2, v3, {
            let a924 = v4;
            let a925 = 1u64;
            nat_add(a924, a925)?
        })
    } else {
        let m927 = match v3.clone() {
            Adt7::C0(_, _, _, _, _, _, _, h926, _, _, _, _) => {
                h926
            }
        };
        match m927.uncons() {
            None => {
                Ok(f73(v0, v1, v2, v4, f11(Str::lit("a function takes at least one parameter"))))
            }
            Some((_, _)) => {
                if f119(v0.clone(), v4, f11(Str::lit("=>"))) {
                    f120(v2, f116(v3, 1u64), {
                        let a928 = v4;
                        let a929 = 1u64;
                        nat_add(a928, a929)?
                    })
                } else {
                    Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `=>`"))))
                }
            }
        }
    }
}

pub fn f122(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let v5: Bytes = match v3.clone() {
        Adt7::C0(_, _, _, _, h930, _, _, _, _, _, _, _) => {
            h930
        }
    };
    let a932 = {
        let a931 = v5.clone();
        length_bytes(a931)
    };
    let a933 = 0u64;
    if if nat_eq(a932, a933) {
        let a934 = f75(v0.clone(), v4);
        let a935 = 5u64;
        nat_eq(a934, a935)
    } else {
        f119(v0.clone(), v4, v5)
    } {
        f165(v0, v1, v2, v3, v4)
    } else {
        let a936 = f75(v0, v4);
        let a937 = 99u64;
        if nat_eq(a936, a937) {
            Ok(f113(v2, v1, f11(Str::lit("expected `)`"))))
        } else {
            f120(v2, v3, v4)
        }
    }
}

pub fn f123(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7) -> R<Adt6> {
    let v4: u64 = match v2.clone() {
        Adt6::C0(h938, _, _, _, _, _, _, _, _) => {
            h938
        }
    };
    let v5: u64 = match v3.clone() {
        Adt7::C0(h939, _, _, _, _, _, _, _, _, _, _, _) => {
            h939
        }
    };
    let v6: Adt7 = f104(v3.clone(), match v3.clone() {
        Adt7::C0(_, _, _, _, _, _, _, _, _, h940, _, _) => {
            (*h940).clone()
        }
    }, match v2.clone() {
        Adt6::C0(_, _, h941, _, _, _, _, _, _) => {
            (*h941).clone()
        }
    });
    let a942 = v5;
    let a943 = 41u64;
    if nat_eq(a942, a943) {
        Ok(f78(v2.clone(), v4, f91(f11(Str::lit("function_ref")), f166(f94(Str::lit("function"), match v3 {
            Adt7::C0(_, _, _, _, _, _, _, _, _, h944, _, _) => {
                (*h944).clone()
            }
        }), match v2 {
            Adt6::C0(_, _, h945, _, _, _, _, _, _) => {
                (*h945).clone()
            }
        }))?))
    } else {
        let a946 = v5;
        let a947 = 42u64;
        if nat_eq(a946, a947) {
            let a948 = f75(v0.clone(), v4);
            let a949 = 0u64;
            if nat_eq(a948, a949) {
                f124(v0, v1, v2, f116(v6, 1u64), {
                    let a950 = v4;
                    let a951 = 1u64;
                    nat_add(a950, a951)?
                })
            } else {
                Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `{` before the fields"))))
            }
        } else {
            f122(v0, v1, v2, f116(v6, 1u64), v4)
        }
    }
}

pub fn f124(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let a952 = f75(v0.clone(), v4);
    let a953 = 1u64;
    if nat_eq(a952, a953) {
        Ok(f78(v2, {
            let a954 = v4;
            let a955 = 1u64;
            nat_add(a954, a955)?
        }, f91(f11(Str::lit("record")), f166(f98(Str::lit("type"), match v3.clone() {
            Adt7::C0(_, _, _, _, _, _, _, _, _, h956, _, _) => {
                (*h956).clone()
            }
        }, Str::lit("fields"), f79(match v3.clone() {
            Adt7::C0(_, _, _, _, _, _, _, h957, _, _, _, _) => {
                h957
            }
        })), match v3 {
            Adt7::C0(_, _, _, _, _, _, _, _, _, _, h958, _) => {
                (*h958).clone()
            }
        }))?))
    } else {
        let v5: Adt12 = f103(v0.clone(), v1, v4, f11(Str::lit("a field name")))?;
        let m960 = match v5.clone() {
            Adt12::C0(_, _, h959) => {
                h959
            }
        };
        match m960 {
            None => {
                let a963 = f75(v0.clone(), match v5.clone() {
                    Adt12::C0(_, h962, _) => {
                        h962
                    }
                });
                let a964 = 8u64;
                if nat_eq(a963, a964) {
                    f120(v2, f110(v3, {
                        let m966 = f50(match v5.clone() {
                            Adt12::C0(h965, _, _) => {
                                (*h965).clone()
                            }
                        });
                        match m966 {
                            None => {
                                f11(Str::lit(""))
                            }
                            Some(v7) => {
                                v7
                            }
                        }
                    }, 0u64), {
                        let a968 = match v5 {
                            Adt12::C0(_, h967, _) => {
                                h967
                            }
                        };
                        let a969 = 1u64;
                        nat_add(a968, a969)?
                    })
                } else {
                    Ok(f73(v0, v1, v2, match v5 {
                        Adt12::C0(_, h970, _) => {
                            h970
                        }
                    }, f11(Str::lit("expected `:=` after a field name"))))
                }
            }
            Some(_) => {
                Ok(f77(v2, match v5 {
                    Adt12::C0(_, _, h961) => {
                        h961
                    }
                }))
            }
        }
    }
}

pub fn f125(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let v5: u64 = f75(v0.clone(), v4);
    let a971 = v5;
    let a972 = 7u64;
    if nat_eq(a971, a972) {
        f115(v2, f116(v3, 1u64), {
            let a973 = v4;
            let a974 = 1u64;
            nat_add(a973, a974)?
        })
    } else {
        let a975 = v5;
        let a976 = 99u64;
        if if nat_eq(a975, a976) {
            true
        } else {
            let a977 = v5;
            let a978 = 5u64;
            nat_eq(a977, a978)
        } {
            Ok(f73(v0, v1, v2, v4, f11(Str::lit("expected `:` and the result type"))))
        } else {
            f120(v2, v3, v4)
        }
    }
}

pub fn f126(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    if f119(v0.clone(), v4, f11(Str::lit("|"))) {
        let v5: Adt12 = f76(v0.clone(), v1, {
            let a979 = v4;
            let a980 = 1u64;
            nat_add(a979, a980)?
        })?;
        let m982 = match v5.clone() {
            Adt12::C0(_, _, h981) => {
                h981
            }
        };
        match m982 {
            None => {
                let v7: Adt15 = {
                    let (h984, _) = f167(Fn13::F168(v1, v0.clone()), {
                        let a986 = {
                            let a985 = v0;
                            length_list(a985)
                        };
                        let a987 = 2u64;
                        nat_add(a986, a987)?
                    }, Adt15::C0(List::<Adt0>::nil(), match v5.clone() {
                        Adt12::C0(_, h988, _) => {
                            h988
                        }
                    }, true, None::<Adt1>))?;
                    h984
                };
                let m990 = match v7.clone() {
                    Adt15::C0(_, _, _, h989) => {
                        h989
                    }
                };
                match m990 {
                    None => {
                        f120(v2, f5(f116(v3.clone(), 1u64), match v3.clone() {
                            Adt7::C0(_, _, _, _, _, h992, _, _, _, _, _, _) => {
                                (*h992).clone()
                            }
                        }, match v3 {
                            Adt7::C0(_, _, _, _, _, _, h993, _, _, _, _, _) => {
                                h993
                            }
                        }, f98(Str::lit("constructor"), match v5 {
                            Adt12::C0(h994, _, _) => {
                                (*h994).clone()
                            }
                        }, Str::lit("binders"), f79(match v7.clone() {
                            Adt15::C0(h995, _, _, _) => {
                                h995
                            }
                        }))), {
                            let a997 = match v7 {
                                Adt15::C0(_, h996, _, _) => {
                                    h996
                                }
                            };
                            let a998 = 1u64;
                            nat_add(a997, a998)?
                        })
                    }
                    Some(_) => {
                        Ok(f77(v2, match v7 {
                            Adt15::C0(_, _, _, h991) => {
                                h991
                            }
                        }))
                    }
                }
            }
            Some(_) => {
                Ok(f77(v2, match v5 {
                    Adt12::C0(_, _, h983) => {
                        h983
                    }
                }))
            }
        }
    } else {
        let m1000 = match v3.clone() {
            Adt7::C0(_, _, _, _, _, _, _, h999, _, _, _, _) => {
                h999
            }
        };
        match m1000.uncons() {
            None => {
                Ok(f73(v0, v1, v2, v4, f11(Str::lit("a match has at least one `| \u{2026}` branch"))))
            }
            Some((_, _)) => {
                Ok(f78(v2, v4, f91(f11(Str::lit("match")), f98(Str::lit("scrutinee"), match v3.clone() {
                    Adt7::C0(_, _, _, _, _, _, _, _, _, h1001, _, _) => {
                        (*h1001).clone()
                    }
                }, Str::lit("branches"), f79(match v3 {
                    Adt7::C0(_, _, _, _, _, _, _, h1002, _, _, _, _) => {
                        h1002
                    }
                })))?))
            }
        }
    }
}

pub fn f127(v0: Bytes) -> Option<Bytes> {
    if f36(v0.clone(), f11(Str::lit("+"))) {
        Some(f11(Str::lit("add")))
    } else {
        if f36(v0.clone(), f11(Str::lit("="))) {
            Some(f11(Str::lit("eq")))
        } else {
            if f36(v0.clone(), f11(Str::lit("<="))) {
                Some(f11(Str::lit("le")))
            } else {
                if f36(v0.clone(), f11(Str::lit("<"))) {
                    Some(f11(Str::lit("lt")))
                } else {
                    if f36(v0.clone(), f11(Str::lit("=?"))) {
                        Some(f11(Str::lit("beq")))
                    } else {
                        if f36(v0.clone(), f11(Str::lit("<=?"))) {
                            Some(f11(Str::lit("ble")))
                        } else {
                            if f36(v0.clone(), f11(Str::lit("<?"))) {
                                Some(f11(Str::lit("blt")))
                            } else {
                                if f36(v0.clone(), f11(Str::lit("&&"))) {
                                    Some(f11(Str::lit("and")))
                                } else {
                                    if f36(v0.clone(), f11(Str::lit("||"))) {
                                        Some(f11(Str::lit("or")))
                                    } else {
                                        if f36(v0.clone(), f11(Str::lit("/\\"))) {
                                            Some(f11(Str::lit("prop_and")))
                                        } else {
                                            if f36(v0.clone(), f11(Str::lit("<->"))) {
                                                Some(f11(Str::lit("iff")))
                                            } else {
                                                if f36(v0, f11(Str::lit("->"))) {
                                                    Some(f11(Str::lit("implies")))
                                                } else {
                                                    None::<Bytes>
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

pub fn f128(v0: Bytes, v1: u64, v2: Adt9) -> R<Option<Adt9>> {
    let m1004 = match v2.clone() {
        Adt9::C0(_, _, _, h1003) => {
            h1003
        }
    };
    match m1004 {
        None => {
            if match v2.clone() {
                Adt9::C0(_, _, h1005, _) => {
                    h1005
                }
            } {
                Ok(None::<Adt9>)
            } else {
                let v4: u64 = match v2.clone() {
                    Adt9::C0(h1006, _, _, _) => {
                        h1006
                    }
                };
                let a1007 = v4;
                let a1008 = v1;
                if nat_lt(a1007, a1008) {
                    if f26(v0.clone(), v4, 34u8) {
                        Ok(Some(Adt9::C0({
                            let a1009 = v4;
                            let a1010 = 1u64;
                            nat_add(a1009, a1010)?
                        }, match v2 {
                            Adt9::C0(_, h1011, _, _) => {
                                h1011
                            }
                        }, true, None::<Adt1>)))
                    } else {
                        if f26(v0.clone(), v4, 92u8) {
                            Ok(Some(f169(v0, v1, v2)?))
                        } else {
                            let a1012 = f170(v0.clone(), v4)?;
                            let a1013 = 32u64;
                            if nat_lt(a1012, a1013) {
                                Ok(Some(f171(v2, v4, f45(Str::lit("a control character must be escaped in a string")))))
                            } else {
                                let v5: u64 = f172(v0.clone(), v1, v4)?;
                                Ok(Some(f173(v2, v5, f47(v0, v4, {
                                    let a1014 = v5;
                                    let a1015 = v4;
                                    nat_sub(a1014, a1015)
                                }))))
                            }
                        }
                    }
                } else {
                    Ok(None::<Adt9>)
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt9>)
        }
    }
}

pub fn f129(v0: Fn8, p1020: u64, p1021: List<Bytes>) -> (List<Bytes>, bool) {
    let m1019 = (p1020, p1021);
    {
        let mut m1019 = m1019;
        loop {
            let step = {
                let (v1, v2) = m1019;
                let m1016 = v1;
                if m1016 == 0 {
                    Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, false))
                } else {
                    let v3 = m1016 - 1;
                    let m1018 = {
                        let c1017: Fn8 = v0.clone();
                        c1017.apply(v2.clone())
                    };
                    match m1018 {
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
                Ok(next) => { m1019 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f130(v0: List<Bytes>) -> Option<List<Bytes>> {
    f174(v0)
}

pub fn f131(v0: Fn9, p1025: List<Bytes>, p1026: List<Bytes>) -> List<Bytes> {
    let m1024 = (p1025, p1026);
    {
        let mut m1024 = m1024;
        loop {
            let step = {
                let (v1, v2) = m1024;
                let m1022 = v2;
                match m1022.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), List<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), List<Bytes>>(({
                            let c1023: Fn9 = v0.clone();
                            c1023.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1024 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f132(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f133(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1027 = v2;
    let a1028 = v1;
    if nat_lt(a1027, a1028) {
        if f175(v0, v2)? {
            Ok(None::<u64>)
        } else {
            Ok(Some({
                let a1029 = v2;
                let a1030 = 1u64;
                nat_add(a1029, a1030)?
            }))
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f134(v0: List<Adt3>, v1: u64) -> u64 {
    let m1031 = f148(v0, v1);
    match m1031 {
        None => {
            99u64
        }
        Some(v2) => {
            f176(match v2 {
                Adt3::C0(h1032, _, _) => {
                    (*h1032).clone()
                }
            })
        }
    }
}

pub fn f135(v0: List<Adt0>) -> Adt0 {
    f177(Fn14::F178, Adt0::C5, v0)
}

pub fn f136(v0: Adt0, v1: Option<Adt0>, v2: Bytes) -> R<Adt2> {
    let m1033 = v1;
    match m1033 {
        None => {
            Ok(Adt2::C5)
        }
        Some(v3) => {
            let m1034 = f10(f22(v0.clone(), v3)?, f11(Str::lit("properties")));
            match m1034 {
                None => {
                    Ok(Adt2::C5)
                }
                Some(v4) => {
                    let m1035 = f10(v4, v2);
                    match m1035 {
                        None => {
                            Ok(Adt2::C5)
                        }
                        Some(v5) => {
                            f23(v0, v5)
                        }
                    }
                }
            }
        }
    }
}

pub fn f137(v0: List<Adt3>, v1: u64) -> Bytes {
    let m1036 = f148(v0, v1);
    match m1036 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            f179(match v2 {
                Adt3::C0(h1037, _, _) => {
                    (*h1037).clone()
                }
            })
        }
    }
}

pub fn f138(v0: u64) -> bool {
    let a1038 = 64u64;
    let a1039 = v0;
    if if nat_lt(a1038, a1039) {
        let a1040 = v0;
        let a1041 = 91u64;
        nat_lt(a1040, a1041)
    } else {
        false
    } {
        true
    } else {
        let a1042 = 96u64;
        let a1043 = v0;
        if if nat_lt(a1042, a1043) {
            let a1044 = v0;
            let a1045 = 123u64;
            nat_lt(a1044, a1045)
        } else {
            false
        } {
            true
        } else {
            let a1046 = v0;
            let a1047 = 95u64;
            nat_eq(a1046, a1047)
        }
    }
}

pub fn f139(v0: Bytes, v1: u64) -> R<u64> {
    let m1048 = f41(v0, v1);
    match m1048 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a1093 = {
                let a1069 = {
                    let a1057 = {
                        let a1051 = {
                            let a1049 = v3;
                            let a1050 = 128u8;
                            fixed_u8::bit_and(a1049, a1050)
                        };
                        let a1052 = 128u8;
                        if equal(a1051, a1052) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a1058 = {
                        let a1055 = {
                            let a1053 = v3;
                            let a1054 = 64u8;
                            fixed_u8::bit_and(a1053, a1054)
                        };
                        let a1056 = 64u8;
                        if equal(a1055, a1056) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1057, a1058)?
                };
                let a1070 = {
                    let a1067 = {
                        let a1061 = {
                            let a1059 = v3;
                            let a1060 = 32u8;
                            fixed_u8::bit_and(a1059, a1060)
                        };
                        let a1062 = 32u8;
                        if equal(a1061, a1062) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a1068 = {
                        let a1065 = {
                            let a1063 = v3;
                            let a1064 = 16u8;
                            fixed_u8::bit_and(a1063, a1064)
                        };
                        let a1066 = 16u8;
                        if equal(a1065, a1066) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1067, a1068)?
                };
                nat_add(a1069, a1070)?
            };
            let a1094 = {
                let a1091 = {
                    let a1079 = {
                        let a1073 = {
                            let a1071 = v3;
                            let a1072 = 8u8;
                            fixed_u8::bit_and(a1071, a1072)
                        };
                        let a1074 = 8u8;
                        if equal(a1073, a1074) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a1080 = {
                        let a1077 = {
                            let a1075 = v3;
                            let a1076 = 4u8;
                            fixed_u8::bit_and(a1075, a1076)
                        };
                        let a1078 = 4u8;
                        if equal(a1077, a1078) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1079, a1080)?
                };
                let a1092 = {
                    let a1089 = {
                        let a1083 = {
                            let a1081 = v3;
                            let a1082 = 2u8;
                            fixed_u8::bit_and(a1081, a1082)
                        };
                        let a1084 = 2u8;
                        if equal(a1083, a1084) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a1090 = {
                        let a1087 = {
                            let a1085 = v3;
                            let a1086 = 1u8;
                            fixed_u8::bit_and(a1085, a1086)
                        };
                        let a1088 = 1u8;
                        if equal(a1087, a1088) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1089, a1090)?
                };
                nat_add(a1091, a1092)?
            };
            nat_add(a1093, a1094)
        }
    }
}

pub fn f140(v0: Bytes, v1: u64) -> R<u64> {
    let (h1095, _) = f70(Fn7::F180(v0.clone()), {
        let a1097 = {
            let a1096 = v0;
            length_bytes(a1096)
        };
        let a1098 = 1u64;
        nat_add(a1097, a1098)?
    }, v1)?;
    Ok(h1095)
}

pub fn f141(v0: Bytes) -> bool {
    let a1099 = v0.clone();
    let a1100 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a1099, a1100) {
        true
    } else {
        let a1101 = v0;
        let a1102 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        equal(a1101, a1102)
    }
}

pub fn f142(v0: Bytes, v1: u64) -> R<u64> {
    let (h1103, _) = f70(Fn7::F181(v0.clone()), {
        let a1105 = {
            let a1104 = v0;
            length_bytes(a1104)
        };
        let a1106 = 1u64;
        nat_add(a1105, a1106)?
    }, v1)?;
    Ok(h1103)
}

pub fn f143(v0: Adt0, v1: Adt0, v2: Bytes) -> R<Option<Adt0>> {
    let m1107 = f182(f10(f22(v0.clone(), v1)?, f11(Str::lit("oneOf"))));
    match m1107 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v3) => {
            f183(Fn15::F184(v2, std::rc::Rc::new(v0)), None::<Adt0>, f185(v3))
        }
    }
}

pub fn f144(v0: Adt0, v1: Adt0) -> R<bool> {
    let m1108 = f182(f10(f22(v0.clone(), v1)?, f11(Str::lit("oneOf"))));
    match m1108 {
        None => {
            Ok(false)
        }
        Some(v2) => {
            f186(Fn16::F187(std::rc::Rc::new(v0)), true, f185(v2))
        }
    }
}

pub fn f145(v0: Fn10, p1112: bool, p1113: List<Bytes>) -> bool {
    let m1111 = (p1112, p1113);
    {
        let mut m1111 = m1111;
        loop {
            let step = {
                let (v1, v2) = m1111;
                let m1109 = v2;
                match m1109.uncons() {
                    None => {
                        Err::<(bool, List<Bytes>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Bytes>), bool>(({
                            let c1110: Fn10 = v0.clone();
                            c1110.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1111 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f146(v0: Bytes, v1: bool, v2: Bytes) -> bool {
    if v1 {
        true
    } else {
        let a1114 = v2;
        let a1115 = v0;
        equal(a1114, a1115)
    }
}

pub fn f147(v0: Bytes) -> bool {
    let m1116 = f90(v0.clone());
    match m1116 {
        None => {
            f95(v0, f96())
        }
        Some(_) => {
            true
        }
    }
}

pub fn f148(v0: List<Adt3>, v1: u64) -> Option<Adt3> {
    let a1117 = v0;
    let a1118 = v1;
    index_list(a1117, a1118)
}

pub fn f149(v0: Adt4) -> R<Bytes> {
    let m1119 = v0;
    match m1119 {
        Adt4::C0 => {
            Ok(f150(Str::lit("`{`")))
        }
        Adt4::C1 => {
            Ok(f150(Str::lit("`}`")))
        }
        Adt4::C2 => {
            Ok(f150(Str::lit("`[`")))
        }
        Adt4::C3 => {
            Ok(f150(Str::lit("`]`")))
        }
        Adt4::C4 => {
            Ok(f150(Str::lit("`(`")))
        }
        Adt4::C5 => {
            Ok(f150(Str::lit("`)`")))
        }
        Adt4::C6 => {
            Ok(f150(Str::lit("`,`")))
        }
        Adt4::C7 => {
            Ok(f150(Str::lit("`:`")))
        }
        Adt4::C8 => {
            Ok(f150(Str::lit("`:=`")))
        }
        Adt4::C9 => {
            Ok(f150(Str::lit("`::`")))
        }
        Adt4::C10 => {
            Ok(f150(Str::lit("`;`")))
        }
        Adt4::C11(v1) => {
            Ok(f188(f150(Str::lit("the string ")), f189(v1)?))
        }
        Adt4::C12(v2) => {
            Ok(f188(f188(f150(Str::lit("`")), v2), f150(Str::lit("`"))))
        }
    }
}

pub fn f150(v0: Str) -> Bytes {
    let a1120 = v0;
    utf8_encode(a1120)
}

pub fn f151(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: Bytes) -> R<Adt6> {
    let v5: u64 = f111(v0.clone(), v1, v3);
    let v6: Bytes = if f92(v4.clone(), f11(Str::lit("-"))) {
        f93(v4.clone(), 1u64)
    } else {
        v4.clone()
    };
    let v7: Adt12 = f103(v0, v1, {
        let a1121 = v3;
        let a1122 = 2u64;
        nat_add(a1121, a1122)?
    }, f11(Str::lit("an integer type")))?;
    let m1124 = match v7.clone() {
        Adt12::C0(_, _, h1123) => {
            h1123
        }
    };
    match m1124 {
        None => {
            let v10: Bytes = {
                let m1127 = f50(match v7.clone() {
                    Adt12::C0(h1126, _, _) => {
                        (*h1126).clone()
                    }
                });
                match m1127 {
                    None => {
                        f11(Str::lit(""))
                    }
                    Some(v9) => {
                        v9
                    }
                }
            };
            let m1128 = f190(v10.clone());
            match m1128 {
                None => {
                    Ok(f113(v2, v5, f97(f153(v10), f11(Str::lit(" is not an integer type")))))
                }
                Some(v11) => {
                    if if f36(v4.clone(), f11(Str::lit("-0"))) {
                        true
                    } else {
                        f85({
                            let a1130 = 1u64;
                            let a1131 = {
                                let a1129 = v6.clone();
                                length_bytes(a1129)
                            };
                            nat_lt(a1130, a1131)
                        }, f92(v6, f11(Str::lit("0"))))
                    } {
                        Ok(f113(v2, v5, f97(f153(v4), f11(Str::lit(" is not a canonical integer")))))
                    } else {
                        Ok(f78(v2, match v7 {
                            Adt12::C0(_, h1132, _) => {
                                h1132
                            }
                        }, f91(f11(Str::lit("integer")), f98(Str::lit("representation"), f89(v11), Str::lit("value"), f89(v4)))?))
                    }
                }
            }
        }
        Some(_) => {
            Ok(f77(v2, match v7 {
                Adt12::C0(_, _, h1125) => {
                    h1125
                }
            }))
        }
    }
}

pub fn f152(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: u64, v5: Bytes) -> R<Adt6> {
    let v6: u64 = {
        let a1133 = v3;
        let a1134 = 1u64;
        nat_add(a1133, a1134)?
    };
    if if f36(v5.clone(), f11(Str::lit("not"))) {
        true
    } else {
        if f36(v5.clone(), f11(Str::lit("first"))) {
            true
        } else {
            f36(v5.clone(), f11(Str::lit("second")))
        }
    } {
        f120(v2, f110(f6(31u64, v4), v5, 0u64), v6)
    } else {
        if f36(v5.clone(), f11(Str::lit("cons"))) {
            f120(v2, f6(32u64, v4), v6)
        } else {
            if f36(v5.clone(), f11(Str::lit("nil"))) {
                f115(v2, f6(33u64, v4), v6)
            } else {
                if f36(v5.clone(), f11(Str::lit("if"))) {
                    f120(v2, f6(34u64, v4), v6)
                } else {
                    if f36(v5.clone(), f11(Str::lit("let"))) {
                        f164(v2, f6(35u64, v4), v6)
                    } else {
                        if f36(v5.clone(), f11(Str::lit("forall"))) {
                            let a1135 = f75(v0.clone(), v6);
                            let a1136 = 4u64;
                            if nat_eq(a1135, a1136) {
                                f164(v2, f6(36u64, v4), {
                                    let a1137 = v6;
                                    let a1138 = 1u64;
                                    nat_add(a1137, a1138)?
                                })
                            } else {
                                Ok(f73(v0, v1, v2, v6, f11(Str::lit("expected `(` before the bound variable"))))
                            }
                        } else {
                            if f36(v5.clone(), f11(Str::lit("fun"))) {
                                let a1139 = f75(v0.clone(), v6);
                                let a1140 = 2u64;
                                if nat_eq(a1139, a1140) {
                                    let v7: Adt12 = f191(v0.clone(), v1, v6, f11(Str::lit("a name")))?;
                                    let m1142 = match v7.clone() {
                                        Adt12::C0(_, _, h1141) => {
                                            h1141
                                        }
                                    };
                                    match m1142 {
                                        None => {
                                            f121(v0, v1, v2, f104(f6(37u64, v4), match v7.clone() {
                                                Adt12::C0(h1144, _, _) => {
                                                    (*h1144).clone()
                                                }
                                            }, Adt0::C5), match v7 {
                                                Adt12::C0(_, h1145, _) => {
                                                    h1145
                                                }
                                            })
                                        }
                                        Some(_) => {
                                            Ok(f77(v2, match v7 {
                                                Adt12::C0(_, _, h1143) => {
                                                    h1143
                                                }
                                            }))
                                        }
                                    }
                                } else {
                                    f121(v0, v1, v2, f104(f6(37u64, v4), f79(List::<Adt0>::nil()), Adt0::C5), v6)
                                }
                            } else {
                                if f36(v5.clone(), f11(Str::lit("apply"))) {
                                    f120(v2, f6(38u64, v4), v6)
                                } else {
                                    if f36(v5.clone(), f11(Str::lit("project"))) {
                                        f120(v2, f6(39u64, v4), v6)
                                    } else {
                                        if if f36(v5.clone(), f11(Str::lit("ctor"))) {
                                            true
                                        } else {
                                            if f36(v5.clone(), f11(Str::lit("ref"))) {
                                                true
                                            } else {
                                                if f36(v5.clone(), f11(Str::lit("record"))) {
                                                    true
                                                } else {
                                                    f36(v5.clone(), f11(Str::lit("checked")))
                                                }
                                            }
                                        } {
                                            let v9: Adt12 = f76(v0.clone(), v1, v6)?;
                                            let m1147 = match v9.clone() {
                                                Adt12::C0(_, _, h1146) => {
                                                    h1146
                                                }
                                            };
                                            match m1147 {
                                                None => {
                                                    f192(v0, v1, v2, f110(f104(f6(if f36(v5.clone(), f11(Str::lit("ctor"))) {
                                                        40u64
                                                    } else {
                                                        if f36(v5.clone(), f11(Str::lit("ref"))) {
                                                            41u64
                                                        } else {
                                                            if f36(v5.clone(), f11(Str::lit("record"))) {
                                                                42u64
                                                            } else {
                                                                44u64
                                                            }
                                                        }
                                                    }, v4), match v9.clone() {
                                                        Adt12::C0(h1149, _, _) => {
                                                            (*h1149).clone()
                                                        }
                                                    }, Adt0::C5), if f36(v5, f11(Str::lit("checked"))) {
                                                        f11(Str::lit("with"))
                                                    } else {
                                                        f11(Str::lit(""))
                                                    }, 0u64), match v9 {
                                                        Adt12::C0(_, h1150, _) => {
                                                            h1150
                                                        }
                                                    })
                                                }
                                                Some(_) => {
                                                    Ok(f77(v2, match v9 {
                                                        Adt12::C0(_, _, h1148) => {
                                                            h1148
                                                        }
                                                    }))
                                                }
                                            }
                                        } else {
                                            if f36(v5.clone(), f11(Str::lit("prim"))) {
                                                let v11: Adt12 = f103(v0.clone(), v1, v6, f11(Str::lit("a primitive operation")))?;
                                                let m1152 = match v11.clone() {
                                                    Adt12::C0(_, _, h1151) => {
                                                        h1151
                                                    }
                                                };
                                                match m1152 {
                                                    None => {
                                                        f125(v0, v1, v2, f104(f6(43u64, v4), match v11.clone() {
                                                            Adt12::C0(h1154, _, _) => {
                                                                (*h1154).clone()
                                                            }
                                                        }, Adt0::C5), match v11 {
                                                            Adt12::C0(_, h1155, _) => {
                                                                h1155
                                                            }
                                                        })
                                                    }
                                                    Some(_) => {
                                                        Ok(f77(v2, match v11 {
                                                            Adt12::C0(_, _, h1153) => {
                                                                h1153
                                                            }
                                                        }))
                                                    }
                                                }
                                            } else {
                                                if f36(v5, f11(Str::lit("match"))) {
                                                    f120(v2, f6(45u64, v4), v6)
                                                } else {
                                                    f193(v0, v1, v2, v3, v4)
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

pub fn f153(v0: Bytes) -> Bytes {
    f97(f97(f11(Str::lit("`")), v0), f11(Str::lit("`")))
}

pub fn f154(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let (h1156, _) = f70(Fn7::F194(v0.clone()), {
            let a1158 = {
                let a1157 = v0.clone();
                length_bytes(a1157)
            };
            let a1159 = 1u64;
            nat_add(a1158, a1159)?
        }, 0u64)?;
        h1156
    };
    Ok(f85({
        let a1161 = v1;
        let a1162 = {
            let a1160 = v0.clone();
            length_bytes(a1160)
        };
        nat_eq(a1161, a1162)
    }, {
        let a1167 = {
            let a1164 = {
                let a1163 = v0;
                length_bytes(a1163)
            };
            let a1165 = 2u64;
            let a1166 = 0u64;
            nat_rem(a1164, a1165, a1166)
        };
        let a1168 = 0u64;
        nat_eq(a1167, a1168)
    }))
}

pub fn f155(v0: Bytes) -> R<bool> {
    Ok(f85(f86(v0.clone())?, f85(!f95(v0.clone(), f156()), !f36(v0, f11(Str::lit("false"))))))
}

pub fn f156() -> List<Bytes> {
    List::cons(f11(Str::lit("let")), List::cons(f11(Str::lit("if")), List::cons(f11(Str::lit("match")), List::cons(f11(Str::lit("fun")), List::cons(f11(Str::lit("forall")), List::cons(f11(Str::lit("nil")), List::cons(f11(Str::lit("cons")), List::cons(f11(Str::lit("first")), List::cons(f11(Str::lit("second")), List::cons(f11(Str::lit("not")), List::cons(f11(Str::lit("apply")), List::cons(f11(Str::lit("ctor")), List::cons(f11(Str::lit("record")), List::cons(f11(Str::lit("project")), List::cons(f11(Str::lit("prim")), List::cons(f11(Str::lit("ref")), List::cons(f11(Str::lit("checked")), List::cons(f11(Str::lit("then")), List::cons(f11(Str::lit("else")), List::cons(f11(Str::lit("with")), List::cons(f11(Str::lit("true")), List::<Bytes>::nil())))))))))))))))))))))
}

pub fn f157(v0: u64, v1: Bytes) -> Option<Adt1> {
    Some(Adt1::C0(v0, v1))
}

pub fn f158(v0: Fn11, p1173: u64, p1174: Adt13) -> R<(Adt13, bool)> {
    let m1172 = (p1173, p1174);
    {
        let mut m1172 = m1172;
        loop {
            let step = {
                let (v1, v2) = m1172;
                let m1169 = v1;
                if m1169 == 0 {
                    Err::<(u64, Adt13), R<(Adt13, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1169 - 1;
                    let m1171 = {
                        let c1170: Fn11 = v0.clone();
                        c1170.apply(v2.clone())?
                    };
                    match m1171 {
                        None => {
                            Err::<(u64, Adt13), R<(Adt13, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt13), R<(Adt13, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1172 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f159(v0: u64, v1: List<Adt3>, v2: Adt13) -> R<Option<Adt13>> {
    f195(v1, v0, v2)
}

pub fn f160(v0: Fn12, p1178: bool, p1179: List<(Bytes, Adt0)>) -> bool {
    let m1177 = (p1178, p1179);
    {
        let mut m1177 = m1177;
        loop {
            let step = {
                let (v1, v2) = m1177;
                let m1175 = v2;
                match m1175.uncons() {
                    None => {
                        Err::<(bool, List<(Bytes, Adt0)>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<(Bytes, Adt0)>), bool>(({
                            let c1176: Fn12 = v0.clone();
                            c1176.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1177 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f161(v0: Bytes, v1: bool, v2: (Bytes, Adt0)) -> bool {
    if v1 {
        true
    } else {
        let a1181 = {
            let (h1180, _) = v2;
            h1180
        };
        let a1182 = v0;
        equal(a1181, a1182)
    }
}

pub fn f162(v0: List<(Bytes, Adt0)>) -> Adt0 {
    f196(Fn17::F197, Adt0::C5, f198(v0))
}

pub fn f163(v0: List<(Bytes, Adt0)>) -> R<List<(Bytes, Adt0)>> {
    let v1: List<List<(Bytes, Adt0)>> = f199(f200(Fn18::F201, List::<List<(Bytes, Adt0)>>::nil(), v0.clone()));
    let m1187 = {
        let (h1183, _) = f202(Fn19::F203, {
            let a1185 = {
                let a1184 = v0;
                length_list(a1184)
            };
            let a1186 = 1u64;
            nat_add(a1185, a1186)?
        }, v1)?;
        h1183
    };
    match m1187.uncons() {
        None => {
            Ok(List::<(Bytes, Adt0)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f164(v0: Adt6, v1: Adt7, v2: u64) -> R<Adt6> {
    Ok(f81(v0, v1.clone(), v2, 4u64, Adt2::C3, {
        let a1189 = match v1 {
            Adt7::C0(_, _, h1188, _, _, _, _, _, _, _, _, _) => {
                h1188
            }
        };
        let a1190 = 1u64;
        nat_add(a1189, a1190)?
    }))
}

pub fn f165(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let v5: u64 = match v3.clone() {
        Adt7::C0(h1191, _, _, _, _, _, _, _, _, _, _, _) => {
            h1191
        }
    };
    let v6: Adt0 = f79(match v3.clone() {
        Adt7::C0(_, _, _, _, _, _, _, h1192, _, _, _, _) => {
            h1192
        }
    });
    let a1193 = v5;
    let a1194 = 38u64;
    if nat_eq(a1193, a1194) {
        Ok(f78(v2, v4, f91(f11(Str::lit("apply")), f98(Str::lit("function"), match v3 {
            Adt7::C0(_, _, _, _, _, _, _, _, _, h1195, _, _) => {
                (*h1195).clone()
            }
        }, Str::lit("arguments"), v6))?))
    } else {
        let a1196 = v5;
        let a1197 = 40u64;
        if nat_eq(a1196, a1197) {
            Ok(f78(v2, v4, f91(f11(Str::lit("constructor")), f166(f98(Str::lit("constructor"), match v3.clone() {
                Adt7::C0(_, _, _, _, _, _, _, _, _, h1198, _, _) => {
                    (*h1198).clone()
                }
            }, Str::lit("arguments"), v6), match v3 {
                Adt7::C0(_, _, _, _, _, _, _, _, _, _, h1199, _) => {
                    (*h1199).clone()
                }
            }))?))
        } else {
            let a1200 = v5;
            let a1201 = 46u64;
            if nat_eq(a1200, a1201) {
                Ok(f78(v2, v4, f91(f11(Str::lit("call")), f166(f98(Str::lit("function"), match v3.clone() {
                    Adt7::C0(_, _, _, _, _, _, _, _, _, h1202, _, _) => {
                        (*h1202).clone()
                    }
                }, Str::lit("arguments"), v6), match v3 {
                    Adt7::C0(_, _, _, _, _, _, _, _, _, _, h1203, _) => {
                        (*h1203).clone()
                    }
                }))?))
            } else {
                let v7: Adt12 = f191(v0, v1, {
                    let a1204 = v4;
                    let a1205 = 1u64;
                    nat_add(a1204, a1205)?
                }, f11(Str::lit("a check")))?;
                let m1207 = match v7.clone() {
                    Adt12::C0(_, _, h1206) => {
                        h1206
                    }
                };
                match m1207 {
                    None => {
                        Ok(f78(v2, match v7.clone() {
                            Adt12::C0(_, h1209, _) => {
                                h1209
                            }
                        }, f91(f11(Str::lit("checked_apply")), f166(List::cons((f11(Str::lit("checks")), match v7 {
                            Adt12::C0(h1210, _, _) => {
                                (*h1210).clone()
                            }
                        }), f98(Str::lit("model"), match v3.clone() {
                            Adt7::C0(_, _, _, _, _, _, _, _, _, h1211, _, _) => {
                                (*h1211).clone()
                            }
                        }, Str::lit("arguments"), v6)), match v3 {
                            Adt7::C0(_, _, _, _, _, _, _, _, _, _, h1212, _) => {
                                (*h1212).clone()
                            }
                        }))?))
                    }
                    Some(_) => {
                        Ok(f77(v2, match v7 {
                            Adt12::C0(_, _, h1208) => {
                                h1208
                            }
                        }))
                    }
                }
            }
        }
    }
}

pub fn f166(v0: List<(Bytes, Adt0)>, v1: Adt0) -> List<(Bytes, Adt0)> {
    let m1213 = f204(v1.clone());
    match m1213 {
        None => {
            v0
        }
        Some(_) => {
            List::cons((f11(Str::lit("type_arguments")), v1), v0)
        }
    }
}

pub fn f167(v0: Fn13, p1218: u64, p1219: Adt15) -> R<(Adt15, bool)> {
    let m1217 = (p1218, p1219);
    {
        let mut m1217 = m1217;
        loop {
            let step = {
                let (v1, v2) = m1217;
                let m1214 = v1;
                if m1214 == 0 {
                    Err::<(u64, Adt15), R<(Adt15, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1214 - 1;
                    let m1216 = {
                        let c1215: Fn13 = v0.clone();
                        c1215.apply(v2.clone())?
                    };
                    match m1216 {
                        None => {
                            Err::<(u64, Adt15), R<(Adt15, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt15), R<(Adt15, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1217 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f168(v0: u64, v1: List<Adt3>, v2: Adt15) -> R<Option<Adt15>> {
    let m1221 = match v2.clone() {
        Adt15::C0(_, _, _, h1220) => {
            h1220
        }
    };
    match m1221 {
        None => {
            if f119(v1.clone(), match v2.clone() {
                Adt15::C0(_, h1222, _, _) => {
                    h1222
                }
            }, f11(Str::lit("=>"))) {
                Ok(None::<Adt15>)
            } else {
                let v4: Adt12 = f103(v1, v0, match v2.clone() {
                    Adt15::C0(_, h1223, _, _) => {
                        h1223
                    }
                }, f11(Str::lit("a binder name")))?;
                let m1225 = match v4.clone() {
                    Adt12::C0(_, _, h1224) => {
                        h1224
                    }
                };
                match m1225 {
                    None => {
                        Ok(Some(Adt15::C0(List::cons(match v4.clone() {
                            Adt12::C0(h1229, _, _) => {
                                (*h1229).clone()
                            }
                        }, match v2 {
                            Adt15::C0(h1230, _, _, _) => {
                                h1230
                            }
                        }), match v4 {
                            Adt12::C0(_, h1231, _) => {
                                h1231
                            }
                        }, true, None::<Adt1>)))
                    }
                    Some(_) => {
                        Ok(Some(Adt15::C0(match v2.clone() {
                            Adt15::C0(h1226, _, _, _) => {
                                h1226
                            }
                        }, match v2 {
                            Adt15::C0(_, h1227, _, _) => {
                                h1227
                            }
                        }, false, match v4 {
                            Adt12::C0(_, _, h1228) => {
                                h1228
                            }
                        })))
                    }
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt15>)
        }
    }
}

pub fn f169(v0: Bytes, v1: u64, v2: Adt9) -> R<Adt9> {
    let v3: u64 = match v2.clone() {
        Adt9::C0(h1232, _, _, _) => {
            h1232
        }
    };
    let m1235 = f41(v0.clone(), {
        let a1233 = v3;
        let a1234 = 1u64;
        nat_add(a1233, a1234)?
    });
    match m1235 {
        None => {
            Ok(Adt9::C0(v1, match v2 {
                Adt9::C0(_, h1236, _, _) => {
                    h1236
                }
            }, false, None::<Adt1>))
        }
        Some(v4) => {
            let a1237 = v4;
            let a1238 = 34u8;
            if equal(a1237, a1238) {
                Ok(f173(v2, {
                    let a1239 = v3;
                    let a1240 = 2u64;
                    nat_add(a1239, a1240)?
                }, f45(Str::lit("\""))))
            } else {
                let a1241 = v4;
                let a1242 = 92u8;
                if equal(a1241, a1242) {
                    Ok(f173(v2, {
                        let a1243 = v3;
                        let a1244 = 2u64;
                        nat_add(a1243, a1244)?
                    }, f45(Str::lit("\\"))))
                } else {
                    let a1245 = v4;
                    let a1246 = 47u8;
                    if equal(a1245, a1246) {
                        Ok(f173(v2, {
                            let a1247 = v3;
                            let a1248 = 2u64;
                            nat_add(a1247, a1248)?
                        }, f45(Str::lit("/"))))
                    } else {
                        let a1249 = v4;
                        let a1250 = 98u8;
                        if equal(a1249, a1250) {
                            Ok(f173(v2, {
                                let a1251 = v3;
                                let a1252 = 2u64;
                                nat_add(a1251, a1252)?
                            }, f205(8u64)))
                        } else {
                            let a1253 = v4;
                            let a1254 = 102u8;
                            if equal(a1253, a1254) {
                                Ok(f173(v2, {
                                    let a1255 = v3;
                                    let a1256 = 2u64;
                                    nat_add(a1255, a1256)?
                                }, f205(12u64)))
                            } else {
                                let a1257 = v4;
                                let a1258 = 110u8;
                                if equal(a1257, a1258) {
                                    Ok(f173(v2, {
                                        let a1259 = v3;
                                        let a1260 = 2u64;
                                        nat_add(a1259, a1260)?
                                    }, f205(10u64)))
                                } else {
                                    let a1261 = v4;
                                    let a1262 = 114u8;
                                    if equal(a1261, a1262) {
                                        Ok(f173(v2, {
                                            let a1263 = v3;
                                            let a1264 = 2u64;
                                            nat_add(a1263, a1264)?
                                        }, f205(13u64)))
                                    } else {
                                        let a1265 = v4;
                                        let a1266 = 116u8;
                                        if equal(a1265, a1266) {
                                            Ok(f173(v2, {
                                                let a1267 = v3;
                                                let a1268 = 2u64;
                                                nat_add(a1267, a1268)?
                                            }, f205(9u64)))
                                        } else {
                                            let a1269 = v4;
                                            let a1270 = 117u8;
                                            if equal(a1269, a1270) {
                                                f206(v0, v2)
                                            } else {
                                                let a1271 = v4;
                                                let a1272 = 85u8;
                                                if equal(a1271, a1272) {
                                                    f207(v0, v2)
                                                } else {
                                                    Ok(f171(v2, v3, f208(f208(f45(Str::lit("`\\")), f47(v0.clone(), {
                                                        let a1273 = v3;
                                                        let a1274 = 1u64;
                                                        nat_add(a1273, a1274)?
                                                    }, f209(v0, {
                                                        let a1275 = v3;
                                                        let a1276 = 1u64;
                                                        nat_add(a1275, a1276)?
                                                    })?)), f45(Str::lit("` is not an escape")))))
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

pub fn f170(v0: Bytes, v1: u64) -> R<u64> {
    let m1277 = f41(v0, v1);
    match m1277 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a1322 = {
                let a1298 = {
                    let a1286 = {
                        let a1280 = {
                            let a1278 = v3;
                            let a1279 = 128u8;
                            fixed_u8::bit_and(a1278, a1279)
                        };
                        let a1281 = 128u8;
                        if equal(a1280, a1281) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a1287 = {
                        let a1284 = {
                            let a1282 = v3;
                            let a1283 = 64u8;
                            fixed_u8::bit_and(a1282, a1283)
                        };
                        let a1285 = 64u8;
                        if equal(a1284, a1285) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1286, a1287)?
                };
                let a1299 = {
                    let a1296 = {
                        let a1290 = {
                            let a1288 = v3;
                            let a1289 = 32u8;
                            fixed_u8::bit_and(a1288, a1289)
                        };
                        let a1291 = 32u8;
                        if equal(a1290, a1291) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a1297 = {
                        let a1294 = {
                            let a1292 = v3;
                            let a1293 = 16u8;
                            fixed_u8::bit_and(a1292, a1293)
                        };
                        let a1295 = 16u8;
                        if equal(a1294, a1295) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1296, a1297)?
                };
                nat_add(a1298, a1299)?
            };
            let a1323 = {
                let a1320 = {
                    let a1308 = {
                        let a1302 = {
                            let a1300 = v3;
                            let a1301 = 8u8;
                            fixed_u8::bit_and(a1300, a1301)
                        };
                        let a1303 = 8u8;
                        if equal(a1302, a1303) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a1309 = {
                        let a1306 = {
                            let a1304 = v3;
                            let a1305 = 4u8;
                            fixed_u8::bit_and(a1304, a1305)
                        };
                        let a1307 = 4u8;
                        if equal(a1306, a1307) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1308, a1309)?
                };
                let a1321 = {
                    let a1318 = {
                        let a1312 = {
                            let a1310 = v3;
                            let a1311 = 2u8;
                            fixed_u8::bit_and(a1310, a1311)
                        };
                        let a1313 = 2u8;
                        if equal(a1312, a1313) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a1319 = {
                        let a1316 = {
                            let a1314 = v3;
                            let a1315 = 1u8;
                            fixed_u8::bit_and(a1314, a1315)
                        };
                        let a1317 = 1u8;
                        if equal(a1316, a1317) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1318, a1319)?
                };
                nat_add(a1320, a1321)?
            };
            nat_add(a1322, a1323)
        }
    }
}

pub fn f171(v0: Adt9, v1: u64, v2: Bytes) -> Adt9 {
    Adt9::C0(match v0.clone() {
        Adt9::C0(h1324, _, _, _) => {
            h1324
        }
    }, match v0 {
        Adt9::C0(_, h1325, _, _) => {
            h1325
        }
    }, false, Some(f44(v1, v2)))
}

pub fn f172(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1326, _) = f70(Fn7::F210(v1, v0), {
        let a1327 = v1;
        let a1328 = v2;
        nat_sub(a1327, a1328)
    }, v2)?;
    Ok(h1326)
}

pub fn f173(v0: Adt9, v1: u64, v2: Bytes) -> Adt9 {
    Adt9::C0(v1, List::cons(v2, match v0 {
        Adt9::C0(_, h1329, _, _) => {
            h1329
        }
    }), false, None::<Adt1>)
}

pub fn f174(v0: List<Bytes>) -> Option<List<Bytes>> {
    let m1330 = v0.clone();
    match m1330.uncons() {
        None => {
            None::<List<Bytes>>
        }
        Some((_, v2)) => {
            let m1331 = v2;
            match m1331.uncons() {
                None => {
                    None::<List<Bytes>>
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f211(Fn20::F212, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m1333 = {
                        let (h1332, _) = v5;
                        h1332
                    };
                    match m1333 {
                        None => {
                            Some(f69({
                                let (_, h1335) = v5;
                                h1335
                            }))
                        }
                        Some(v6) => {
                            Some(f69(List::cons(v6, {
                                let (_, h1334) = v5;
                                h1334
                            })))
                        }
                    }
                }
            }
        }
    }
}

pub fn f175(v0: Bytes, v1: u64) -> R<bool> {
    let a1336 = 0u64;
    let a1337 = f25(v0.clone(), v1)?;
    if nat_lt(a1336, a1337) {
        Ok(true)
    } else {
        Ok(f213(v0, v1))
    }
}

pub fn f176(v0: Adt4) -> u64 {
    let m1338 = v0;
    match m1338 {
        Adt4::C0 => {
            0u64
        }
        Adt4::C1 => {
            1u64
        }
        Adt4::C2 => {
            2u64
        }
        Adt4::C3 => {
            3u64
        }
        Adt4::C4 => {
            4u64
        }
        Adt4::C5 => {
            5u64
        }
        Adt4::C6 => {
            6u64
        }
        Adt4::C7 => {
            7u64
        }
        Adt4::C8 => {
            8u64
        }
        Adt4::C9 => {
            9u64
        }
        Adt4::C10 => {
            10u64
        }
        Adt4::C11(_) => {
            11u64
        }
        Adt4::C12(_) => {
            12u64
        }
    }
}

pub fn f177(v0: Fn14, p1342: Adt0, p1343: List<Adt0>) -> Adt0 {
    let m1341 = (p1342, p1343);
    {
        let mut m1341 = m1341;
        loop {
            let step = {
                let (v1, v2) = m1341;
                let m1339 = v2;
                match m1339.uncons() {
                    None => {
                        Err::<(Adt0, List<Adt0>), Adt0>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt0, List<Adt0>), Adt0>(({
                            let c1340: Fn14 = v0.clone();
                            c1340.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1341 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f178(v0: Adt0, v1: Adt0) -> Adt0 {
    Adt0::C6(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f179(v0: Adt4) -> Bytes {
    let m1344 = v0;
    match m1344 {
        Adt4::C0 => {
            Bytes::lit(&[])
        }
        Adt4::C1 => {
            Bytes::lit(&[])
        }
        Adt4::C2 => {
            Bytes::lit(&[])
        }
        Adt4::C3 => {
            Bytes::lit(&[])
        }
        Adt4::C4 => {
            Bytes::lit(&[])
        }
        Adt4::C5 => {
            Bytes::lit(&[])
        }
        Adt4::C6 => {
            Bytes::lit(&[])
        }
        Adt4::C7 => {
            Bytes::lit(&[])
        }
        Adt4::C8 => {
            Bytes::lit(&[])
        }
        Adt4::C9 => {
            Bytes::lit(&[])
        }
        Adt4::C10 => {
            Bytes::lit(&[])
        }
        Adt4::C11(v1) => {
            v1
        }
        Adt4::C12(v2) => {
            v2
        }
    }
}

pub fn f180(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f214(v0, v1)
}

pub fn f181(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f215(v0, v1)
}

pub fn f182(v0: Option<Adt0>) -> Option<Adt0> {
    let m1345 = v0;
    match m1345 {
        None => {
            None::<Adt0>
        }
        Some(v1) => {
            f204(v1)
        }
    }
}

pub fn f183(v0: Fn15, p1349: Option<Adt0>, p1350: List<Adt0>) -> R<Option<Adt0>> {
    let m1348 = (p1349, p1350);
    {
        let mut m1348 = m1348;
        loop {
            let step = {
                let (v1, v2) = m1348;
                let m1346 = v2;
                match m1346.uncons() {
                    None => {
                        Err::<(Option<Adt0>, List<Adt0>), R<Option<Adt0>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(Option<Adt0>, List<Adt0>), R<Option<Adt0>>>(({
                            let c1347: Fn15 = v0.clone();
                            c1347.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1348 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f184(v0: Bytes, v1: Adt0, v2: Option<Adt0>, v3: Adt0) -> R<Option<Adt0>> {
    let m1351 = v2.clone();
    match m1351 {
        None => {
            let v5: Adt0 = f22(v1, v3)?;
            if f216(v5.clone(), v0)? {
                Ok(Some(v5))
            } else {
                Ok(None::<Adt0>)
            }
        }
        Some(_) => {
            Ok(v2)
        }
    }
}

pub fn f185(v0: Adt0) -> List<Adt0> {
    f217({
        let m1354 = {
            let (h1353, _) = f218(Fn21::F219, 1000000u64, Adt16::C0(std::rc::Rc::new(v0), List::<Adt0>::nil()));
            h1353
        };
        match m1354 {
            Adt16::C0(_, h1352) => {
                h1352
            }
        }
    })
}

pub fn f186(v0: Fn16, p1358: bool, p1359: List<Adt0>) -> R<bool> {
    let m1357 = (p1358, p1359);
    {
        let mut m1357 = m1357;
        loop {
            let step = {
                let (v1, v2) = m1357;
                let m1355 = v2;
                match m1355.uncons() {
                    None => {
                        Err::<(bool, List<Adt0>), R<bool>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Adt0>), R<bool>>(({
                            let c1356: Fn16 = v0.clone();
                            c1356.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1357 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f187(v0: Adt0, v1: bool, v2: Adt0) -> R<bool> {
    if v1 {
        let m1360 = f10(f22(v0, v2)?, f11(Str::lit("properties")));
        match m1360 {
            None => {
                Ok(false)
            }
            Some(v3) => {
                Ok(f220(f10(v3, f11(Str::lit("kind")))))
            }
        }
    } else {
        Ok(false)
    }
}

pub fn f188(v0: Bytes, v1: Bytes) -> Bytes {
    let a1361 = v0;
    let a1362 = v1;
    append_bytes(a1361, a1362)
}

pub fn f189(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a1363 = v0.clone();
        length_bytes(a1363)
    };
    let v2: Adt17 = {
        let (h1364, _) = f221(Fn22::F222(v1, v0), {
            let a1365 = v1;
            let a1366 = 1u64;
            nat_add(a1365, a1366)?
        }, Adt17::C0(0u64, List::<Bytes>::nil()))?;
        h1364
    };
    Ok(f208(f208(f45(Str::lit("\"")), f43(match v2 {
        Adt17::C0(_, h1367) => {
            h1367
        }
    })), f45(Str::lit("\""))))
}

pub fn f190(v0: Bytes) -> Option<Bytes> {
    if f36(v0.clone(), f11(Str::lit("Int"))) {
        Some(f11(Str::lit("int")))
    } else {
        if f36(v0.clone(), f11(Str::lit("Int8"))) {
            Some(f11(Str::lit("int8")))
        } else {
            if f36(v0.clone(), f11(Str::lit("Int16"))) {
                Some(f11(Str::lit("int16")))
            } else {
                if f36(v0.clone(), f11(Str::lit("Int32"))) {
                    Some(f11(Str::lit("int32")))
                } else {
                    if f36(v0.clone(), f11(Str::lit("Int64"))) {
                        Some(f11(Str::lit("int64")))
                    } else {
                        if f36(v0.clone(), f11(Str::lit("UInt8"))) {
                            Some(f11(Str::lit("uint8")))
                        } else {
                            if f36(v0.clone(), f11(Str::lit("UInt16"))) {
                                Some(f11(Str::lit("uint16")))
                            } else {
                                if f36(v0.clone(), f11(Str::lit("UInt32"))) {
                                    Some(f11(Str::lit("uint32")))
                                } else {
                                    if f36(v0, f11(Str::lit("UInt64"))) {
                                        Some(f11(Str::lit("uint64")))
                                    } else {
                                        None::<Bytes>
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

pub fn f191(v0: List<Adt3>, v1: u64, v2: u64, v3: Bytes) -> R<Adt12> {
    let a1368 = f75(v0.clone(), v2);
    let a1369 = 2u64;
    if nat_eq(a1368, a1369) {
        let v4: Adt15 = {
            let (h1370, _) = f167(Fn13::F223(v1, v0.clone(), v3), {
                let a1372 = {
                    let a1371 = v0.clone();
                    length_list(a1371)
                };
                let a1373 = 2u64;
                nat_add(a1372, a1373)?
            }, Adt15::C0(List::<Adt0>::nil(), {
                let a1374 = v2;
                let a1375 = 1u64;
                nat_add(a1374, a1375)?
            }, true, None::<Adt1>))?;
            h1370
        };
        let m1377 = match v4.clone() {
            Adt15::C0(_, _, _, h1376) => {
                h1376
            }
        };
        match m1377 {
            None => {
                let a1381 = f75(v0.clone(), match v4.clone() {
                    Adt15::C0(_, h1380, _, _) => {
                        h1380
                    }
                });
                let a1382 = 3u64;
                if nat_eq(a1381, a1382) {
                    Ok(Adt12::C0(std::rc::Rc::new(f79(match v4.clone() {
                        Adt15::C0(h1383, _, _, _) => {
                            h1383
                        }
                    })), {
                        let a1385 = match v4 {
                            Adt15::C0(_, h1384, _, _) => {
                                h1384
                            }
                        };
                        let a1386 = 1u64;
                        nat_add(a1385, a1386)?
                    }, None::<Adt1>))
                } else {
                    Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), match v4.clone() {
                        Adt15::C0(_, h1387, _, _) => {
                            h1387
                        }
                    }, f157(f111(v0, v1, match v4 {
                        Adt15::C0(_, h1388, _, _) => {
                            h1388
                        }
                    }), f11(Str::lit("expected `,` or `]`")))))
                }
            }
            Some(_) => {
                Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), match v4.clone() {
                    Adt15::C0(_, h1378, _, _) => {
                        h1378
                    }
                }, match v4 {
                    Adt15::C0(_, _, _, h1379) => {
                        h1379
                    }
                }))
            }
        }
    } else {
        Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), v2, f157(f111(v0, v1, v2), f11(Str::lit("expected `[`")))))
    }
}

pub fn f192(v0: List<Adt3>, v1: u64, v2: Adt6, v3: Adt7, v4: u64) -> R<Adt6> {
    let a1389 = f75(v0.clone(), v4);
    let a1390 = 2u64;
    if nat_eq(a1389, a1390) {
        Ok(f81(v2, v3.clone(), v4, 6u64, Adt2::C5, match v3 {
            Adt7::C0(_, _, h1391, _, _, _, _, _, _, _, _, _) => {
                h1391
            }
        }))
    } else {
        f123(v0, v1, Adt6::C0(v4, match v2.clone() {
            Adt6::C0(_, h1392, _, _, _, _, _, _, _) => {
                h1392
            }
        }, std::rc::Rc::new(Adt0::C5), 1u64, match v2.clone() {
            Adt6::C0(_, _, _, _, h1393, _, _, _, _) => {
                h1393
            }
        }, std::rc::Rc::new(match v2.clone() {
            Adt6::C0(_, _, _, _, _, h1394, _, _, _) => {
                (*h1394).clone()
            }
        }), match v2.clone() {
            Adt6::C0(_, _, _, _, _, _, h1395, _, _) => {
                h1395
            }
        }, None::<Adt1>, match v2 {
            Adt6::C0(_, _, _, _, _, _, _, _, h1396) => {
                h1396
            }
        }), v3)
    }
}

pub fn f193(v0: List<Adt3>, v1: u64, v2: Adt6, v3: u64, v4: u64) -> R<Adt6> {
    let v5: Bytes = f84(v0.clone(), v3);
    let v6: u64 = {
        let a1399 = f75(v0.clone(), {
            let a1397 = v3;
            let a1398 = 1u64;
            nat_add(a1397, a1398)?
        });
        let a1400 = 9u64;
        if nat_eq(a1399, a1400) {
            3u64
        } else {
            1u64
        }
    };
    let v7: bool = {
        let a1403 = f75(v0.clone(), {
            let a1401 = v3;
            let a1402 = v6;
            nat_add(a1401, a1402)?
        });
        let a1404 = 6u64;
        if nat_eq(a1403, a1404) {
            true
        } else {
            f85({
                let a1407 = f75(v0.clone(), {
                    let a1405 = v3;
                    let a1406 = v6;
                    nat_add(a1405, a1406)?
                });
                let a1408 = 12u64;
                nat_eq(a1407, a1408)
            }, f224(f84(v0.clone(), {
                let a1409 = v3;
                let a1410 = v6;
                nat_add(a1409, a1410)?
            })))
        }
    };
    let v8: bool = {
        let a1413 = f75(v0.clone(), {
            let a1411 = v3;
            let a1412 = 1u64;
            nat_add(a1411, a1412)?
        });
        let a1414 = 0u64;
        nat_eq(a1413, a1414)
    };
    if f85({
        let a1415 = f75(v0.clone(), v3);
        let a1416 = 12u64;
        nat_eq(a1415, a1416)
    }, f85(f155(v5.clone())?, f85(!v7, f85(!v8, !f87(v5)?)))) {
        let v9: Adt12 = f76(v0.clone(), v1, v3)?;
        let m1418 = match v9.clone() {
            Adt12::C0(_, _, h1417) => {
                h1417
            }
        };
        match m1418 {
            None => {
                f192(v0, v1, v2, f104(f6(46u64, v4), match v9.clone() {
                    Adt12::C0(h1420, _, _) => {
                        (*h1420).clone()
                    }
                }, Adt0::C5), match v9 {
                    Adt12::C0(_, h1421, _) => {
                        h1421
                    }
                })
            }
            Some(_) => {
                Ok(f77(v2, match v9 {
                    Adt12::C0(_, _, h1419) => {
                        h1419
                    }
                }))
            }
        }
    } else {
        f120(v2, f6(47u64, v4), v3)
    }
}

pub fn f194(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1422 = f41(v0, v1);
    match m1422 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let v4: u64 = {
                let v3: u8 = v2;
                let a1467 = {
                    let a1443 = {
                        let a1431 = {
                            let a1425 = {
                                let a1423 = v3;
                                let a1424 = 128u8;
                                fixed_u8::bit_and(a1423, a1424)
                            };
                            let a1426 = 128u8;
                            if equal(a1425, a1426) {
                                128u64
                            } else {
                                0u64
                            }
                        };
                        let a1432 = {
                            let a1429 = {
                                let a1427 = v3;
                                let a1428 = 64u8;
                                fixed_u8::bit_and(a1427, a1428)
                            };
                            let a1430 = 64u8;
                            if equal(a1429, a1430) {
                                64u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1431, a1432)?
                    };
                    let a1444 = {
                        let a1441 = {
                            let a1435 = {
                                let a1433 = v3;
                                let a1434 = 32u8;
                                fixed_u8::bit_and(a1433, a1434)
                            };
                            let a1436 = 32u8;
                            if equal(a1435, a1436) {
                                32u64
                            } else {
                                0u64
                            }
                        };
                        let a1442 = {
                            let a1439 = {
                                let a1437 = v3;
                                let a1438 = 16u8;
                                fixed_u8::bit_and(a1437, a1438)
                            };
                            let a1440 = 16u8;
                            if equal(a1439, a1440) {
                                16u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1441, a1442)?
                    };
                    nat_add(a1443, a1444)?
                };
                let a1468 = {
                    let a1465 = {
                        let a1453 = {
                            let a1447 = {
                                let a1445 = v3;
                                let a1446 = 8u8;
                                fixed_u8::bit_and(a1445, a1446)
                            };
                            let a1448 = 8u8;
                            if equal(a1447, a1448) {
                                8u64
                            } else {
                                0u64
                            }
                        };
                        let a1454 = {
                            let a1451 = {
                                let a1449 = v3;
                                let a1450 = 4u8;
                                fixed_u8::bit_and(a1449, a1450)
                            };
                            let a1452 = 4u8;
                            if equal(a1451, a1452) {
                                4u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1453, a1454)?
                    };
                    let a1466 = {
                        let a1463 = {
                            let a1457 = {
                                let a1455 = v3;
                                let a1456 = 2u8;
                                fixed_u8::bit_and(a1455, a1456)
                            };
                            let a1458 = 2u8;
                            if equal(a1457, a1458) {
                                2u64
                            } else {
                                0u64
                            }
                        };
                        let a1464 = {
                            let a1461 = {
                                let a1459 = v3;
                                let a1460 = 1u8;
                                fixed_u8::bit_and(a1459, a1460)
                            };
                            let a1462 = 1u8;
                            if equal(a1461, a1462) {
                                1u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1463, a1464)?
                    };
                    nat_add(a1465, a1466)?
                };
                nat_add(a1467, a1468)?
            };
            if if f85({
                let a1469 = 48u64;
                let a1470 = v4;
                nat_le(a1469, a1470)
            }, {
                let a1471 = v4;
                let a1472 = 57u64;
                nat_le(a1471, a1472)
            }) {
                true
            } else {
                f85({
                    let a1473 = 97u64;
                    let a1474 = v4;
                    nat_le(a1473, a1474)
                }, {
                    let a1475 = v4;
                    let a1476 = 102u64;
                    nat_le(a1475, a1476)
                })
            } {
                Ok(Some({
                    let a1477 = v1;
                    let a1478 = 1u64;
                    nat_add(a1477, a1478)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f195(v0: List<Adt3>, v1: u64, v2: Adt13) -> R<Option<Adt13>> {
    let m1480 = match v2.clone() {
        Adt13::C0(_, _, _, _, _, h1479) => {
            h1479
        }
    };
    match m1480 {
        None => {
            let a1482 = match v2.clone() {
                Adt13::C0(_, _, h1481, _, _, _) => {
                    h1481
                }
            };
            let a1483 = 9u64;
            if nat_eq(a1482, a1483) {
                Ok(None::<Adt13>)
            } else {
                Ok(Some(f225(v0, v1, v2)?))
            }
        }
        Some(_) => {
            Ok(None::<Adt13>)
        }
    }
}

pub fn f196(v0: Fn17, p1487: Adt0, p1488: List<(Bytes, Adt0)>) -> Adt0 {
    let m1486 = (p1487, p1488);
    {
        let mut m1486 = m1486;
        loop {
            let step = {
                let (v1, v2) = m1486;
                let m1484 = v2;
                match m1484.uncons() {
                    None => {
                        Err::<(Adt0, List<(Bytes, Adt0)>), Adt0>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt0, List<(Bytes, Adt0)>), Adt0>(({
                            let c1485: Fn17 = v0.clone();
                            c1485.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1486 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f197(v0: Adt0, v1: (Bytes, Adt0)) -> Adt0 {
    Adt0::C7({
        let (h1489, _) = v1;
        h1489
    }, std::rc::Rc::new({
        let (_, h1490) = v1;
        h1490
    }), std::rc::Rc::new(v0))
}

pub fn f198(v0: List<(Bytes, Adt0)>) -> List<(Bytes, Adt0)> {
    f226(Fn23::F227, List::<(Bytes, Adt0)>::nil(), v0)
}

pub fn f199(v0: List<List<(Bytes, Adt0)>>) -> List<List<(Bytes, Adt0)>> {
    f228(Fn24::F229, List::<List<(Bytes, Adt0)>>::nil(), v0)
}

pub fn f200(v0: Fn18, p1494: List<List<(Bytes, Adt0)>>, p1495: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
    let m1493 = (p1494, p1495);
    {
        let mut m1493 = m1493;
        loop {
            let step = {
                let (v1, v2) = m1493;
                let m1491 = v2;
                match m1491.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt0)>>, List<(Bytes, Adt0)>), List<List<(Bytes, Adt0)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt0)>>, List<(Bytes, Adt0)>), List<List<(Bytes, Adt0)>>>(({
                            let c1492: Fn18 = v0.clone();
                            c1492.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1493 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f201(v0: List<List<(Bytes, Adt0)>>, v1: (Bytes, Adt0)) -> List<List<(Bytes, Adt0)>> {
    List::cons(List::cons(v1, List::<(Bytes, Adt0)>::nil()), v0)
}

pub fn f202(v0: Fn19, p1500: u64, p1501: List<List<(Bytes, Adt0)>>) -> R<(List<List<(Bytes, Adt0)>>, bool)> {
    let m1499 = (p1500, p1501);
    {
        let mut m1499 = m1499;
        loop {
            let step = {
                let (v1, v2) = m1499;
                let m1496 = v1;
                if m1496 == 0 {
                    Err::<(u64, List<List<(Bytes, Adt0)>>), R<(List<List<(Bytes, Adt0)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1496 - 1;
                    let m1498 = {
                        let c1497: Fn19 = v0.clone();
                        c1497.apply(v2.clone())?
                    };
                    match m1498 {
                        None => {
                            Err::<(u64, List<List<(Bytes, Adt0)>>), R<(List<List<(Bytes, Adt0)>>, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<List<(Bytes, Adt0)>>), R<(List<List<(Bytes, Adt0)>>, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1499 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f203(v0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
    f230(v0)
}

pub fn f204(v0: Adt0) -> Option<Adt0> {
    let m1502 = v0;
    match m1502 {
        Adt0::C0(_) => {
            None::<Adt0>
        }
        Adt0::C1(_, _) => {
            None::<Adt0>
        }
        Adt0::C2(_) => {
            None::<Adt0>
        }
        Adt0::C3(r1503) => {
            let v1 = (*r1503).clone();
            Some(v1)
        }
        Adt0::C4(_) => {
            None::<Adt0>
        }
        Adt0::C5 => {
            None::<Adt0>
        }
        Adt0::C6(_, _) => {
            None::<Adt0>
        }
        Adt0::C7(_, _, _) => {
            None::<Adt0>
        }
    }
}

pub fn f205(v0: u64) -> Bytes {
    f47(Bytes::lit(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xff]), v0, 1u64)
}

pub fn f206(v0: Bytes, v1: Adt9) -> R<Adt9> {
    let v2: u64 = match v1.clone() {
        Adt9::C0(h1504, _, _, _) => {
            h1504
        }
    };
    let m1507 = f231(v0, {
        let a1505 = v2;
        let a1506 = 2u64;
        nat_add(a1505, a1506)?
    })?;
    match m1507 {
        None => {
            Ok(f171(v1, v2, f45(Str::lit("a `\\u` escape takes four hexadecimal digits"))))
        }
        Some(v3) => {
            let a1508 = 55296u64;
            let a1509 = v3;
            if nat_le(a1508, a1509) {
                let a1510 = v3;
                let a1511 = 57343u64;
                if nat_le(a1510, a1511) {
                    Ok(f171(v1, v2, f208(f208(f45(Str::lit("`\\u")), f232(v3)), f45(Str::lit("` is not a Unicode scalar value")))))
                } else {
                    Ok(f173(v1, {
                        let a1512 = v2;
                        let a1513 = 6u64;
                        nat_add(a1512, a1513)?
                    }, f233(v3)?))
                }
            } else {
                Ok(f173(v1, {
                    let a1514 = v2;
                    let a1515 = 6u64;
                    nat_add(a1514, a1515)?
                }, f233(v3)?))
            }
        }
    }
}

pub fn f207(v0: Bytes, v1: Adt9) -> R<Adt9> {
    let v2: u64 = match v1.clone() {
        Adt9::C0(h1516, _, _, _) => {
            h1516
        }
    };
    let m1519 = f231(v0.clone(), {
        let a1517 = v2;
        let a1518 = 2u64;
        nat_add(a1517, a1518)?
    })?;
    match m1519 {
        None => {
            Ok(f171(v1, v2, f45(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
        }
        Some(v3) => {
            let m1522 = f231(v0, {
                let a1520 = v2;
                let a1521 = 6u64;
                nat_add(a1520, a1521)?
            })?;
            match m1522 {
                None => {
                    Ok(f171(v1, v2, f45(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
                }
                Some(v4) => {
                    let v5: u64 = {
                        let a1525 = {
                            let a1523 = v3;
                            let a1524 = 65536u64;
                            nat_mul(a1523, a1524)?
                        };
                        let a1526 = v4;
                        nat_add(a1525, a1526)?
                    };
                    let a1527 = v5;
                    let a1528 = 55296u64;
                    if nat_lt(a1527, a1528) {
                        Ok(f173(v1, {
                            let a1529 = v2;
                            let a1530 = 10u64;
                            nat_add(a1529, a1530)?
                        }, f233(v5)?))
                    } else {
                        let a1531 = v5;
                        let a1532 = 57344u64;
                        if nat_lt(a1531, a1532) {
                            Ok(f171(v1, v2, f234(v5)))
                        } else {
                            let a1533 = v5;
                            let a1534 = 1114112u64;
                            if nat_lt(a1533, a1534) {
                                Ok(f173(v1, {
                                    let a1535 = v2;
                                    let a1536 = 10u64;
                                    nat_add(a1535, a1536)?
                                }, f233(v5)?))
                            } else {
                                Ok(f171(v1, v2, f234(v5)))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f208(v0: Bytes, v1: Bytes) -> Bytes {
    let a1537 = v0;
    let a1538 = v1;
    append_bytes(a1537, a1538)
}

pub fn f209(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f170(v0, v1)?;
    let a1539 = v2;
    let a1540 = 128u64;
    if nat_lt(a1539, a1540) {
        Ok(1u64)
    } else {
        let a1541 = v2;
        let a1542 = 224u64;
        if nat_lt(a1541, a1542) {
            Ok(2u64)
        } else {
            let a1543 = v2;
            let a1544 = 240u64;
            if nat_lt(a1543, a1544) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f210(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f235(v1, v0, v2)
}

pub fn f211(v0: Fn20, p1548: (Option<Bytes>, List<Bytes>), p1549: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m1547 = (p1548, p1549);
    {
        let mut m1547 = m1547;
        loop {
            let step = {
                let (v1, v2) = m1547;
                let m1545 = v2;
                match m1545.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c1546: Fn20 = v0.clone();
                            c1546.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1547 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f212(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f236(v0, v1)
}

pub fn f213(v0: Bytes, v1: u64) -> bool {
    if f26(v0.clone(), v1, 123u8) {
        true
    } else {
        if f26(v0.clone(), v1, 125u8) {
            true
        } else {
            if f26(v0.clone(), v1, 91u8) {
                true
            } else {
                if f26(v0.clone(), v1, 93u8) {
                    true
                } else {
                    if f26(v0.clone(), v1, 40u8) {
                        true
                    } else {
                        if f26(v0.clone(), v1, 41u8) {
                            true
                        } else {
                            if f26(v0.clone(), v1, 44u8) {
                                true
                            } else {
                                if f26(v0.clone(), v1, 58u8) {
                                    true
                                } else {
                                    if f26(v0.clone(), v1, 59u8) {
                                        true
                                    } else {
                                        f26(v0, v1, 34u8)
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

pub fn f214(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f237(f139(v0, v1)?) {
        Ok(Some({
            let a1550 = v1;
            let a1551 = 1u64;
            nat_add(a1550, a1551)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f215(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let v2: u64 = f139(v0, v1)?;
    let a1552 = 47u64;
    let a1553 = v2;
    if nat_lt(a1552, a1553) {
        let a1554 = v2;
        let a1555 = 58u64;
        if nat_lt(a1554, a1555) {
            Ok(Some({
                let a1556 = v1;
                let a1557 = 1u64;
                nat_add(a1556, a1557)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f216(v0: Adt0, v1: Bytes) -> R<bool> {
    let m1558 = f10(v0, f11(Str::lit("properties")));
    match m1558 {
        None => {
            Ok(false)
        }
        Some(v2) => {
            let m1559 = f10(v2, f11(Str::lit("kind")));
            match m1559 {
                None => {
                    Ok(false)
                }
                Some(v3) => {
                    let m1560 = f34(f10(v3.clone(), f11(Str::lit("const"))));
                    if match m1560 {
                        None => {
                            false
                        }
                        Some(v4) => {
                            f36(v4, v1.clone())
                        }
                    } {
                        Ok(true)
                    } else {
                        let m1561 = f182(f10(v3, f11(Str::lit("enum"))));
                        match m1561 {
                            None => {
                                Ok(false)
                            }
                            Some(v5) => {
                                f186(Fn16::F238(v1), false, f185(v5))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f217(v0: List<Adt0>) -> List<Adt0> {
    f239(Fn25::F240, List::<Adt0>::nil(), v0)
}

pub fn f218(v0: Fn21, p1566: u64, p1567: Adt16) -> (Adt16, bool) {
    let m1565 = (p1566, p1567);
    {
        let mut m1565 = m1565;
        loop {
            let step = {
                let (v1, v2) = m1565;
                let m1562 = v1;
                if m1562 == 0 {
                    Err::<(u64, Adt16), (Adt16, bool)>((v2, false))
                } else {
                    let v3 = m1562 - 1;
                    let m1564 = {
                        let c1563: Fn21 = v0.clone();
                        c1563.apply(v2.clone())
                    };
                    match m1564 {
                        None => {
                            Err::<(u64, Adt16), (Adt16, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt16), (Adt16, bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1565 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f219(v0: Adt16) -> Option<Adt16> {
    f241(v0)
}

pub fn f220(v0: Option<Adt0>) -> bool {
    let m1568 = v0;
    match m1568 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f221(v0: Fn22, p1573: u64, p1574: Adt17) -> R<(Adt17, bool)> {
    let m1572 = (p1573, p1574);
    {
        let mut m1572 = m1572;
        loop {
            let step = {
                let (v1, v2) = m1572;
                let m1569 = v1;
                if m1569 == 0 {
                    Err::<(u64, Adt17), R<(Adt17, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1569 - 1;
                    let m1571 = {
                        let c1570: Fn22 = v0.clone();
                        c1570.apply(v2.clone())?
                    };
                    match m1571 {
                        None => {
                            Err::<(u64, Adt17), R<(Adt17, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt17), R<(Adt17, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1572 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f222(v0: u64, v1: Bytes, v2: Adt17) -> R<Option<Adt17>> {
    f242(v1, v0, v2)
}

pub fn f223(v0: u64, v1: List<Adt3>, v2: Bytes, v3: Adt15) -> R<Option<Adt15>> {
    f243(v1, v0, v2, v3)
}

pub fn f224(v0: Bytes) -> bool {
    let m1575 = f127(v0);
    match m1575 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f225(v0: List<Adt3>, v1: u64, v2: Adt13) -> R<Adt13> {
    let v3: u64 = match v2.clone() {
        Adt13::C0(_, _, h1576, _, _, _) => {
            h1576
        }
    };
    let a1577 = v3;
    let a1578 = 0u64;
    if nat_eq(a1577, a1578) {
        f244(v0, v1, v2)
    } else {
        let a1579 = v3;
        let a1580 = 1u64;
        if nat_eq(a1579, a1580) {
            f245(v0, v2)
        } else {
            let a1581 = v3;
            let a1582 = 2u64;
            if nat_eq(a1581, a1582) {
                f246(v0, v1, v2)
            } else {
                let a1583 = v3;
                let a1584 = 3u64;
                if nat_eq(a1583, a1584) {
                    f247(v0, v2)
                } else {
                    let a1585 = v3;
                    let a1586 = 4u64;
                    if nat_eq(a1585, a1586) {
                        f248(v0, v1, v2, 3u64, f150(Str::lit("expected `,` or `]`")))
                    } else {
                        f248(v0, v1, v2, 1u64, f150(Str::lit("expected `,` or `}`")))
                    }
                }
            }
        }
    }
}

pub fn f226(v0: Fn23, p1590: List<(Bytes, Adt0)>, p1591: List<(Bytes, Adt0)>) -> List<(Bytes, Adt0)> {
    let m1589 = (p1590, p1591);
    {
        let mut m1589 = m1589;
        loop {
            let step = {
                let (v1, v2) = m1589;
                let m1587 = v2;
                match m1587.uncons() {
                    None => {
                        Err::<(List<(Bytes, Adt0)>, List<(Bytes, Adt0)>), List<(Bytes, Adt0)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Adt0)>, List<(Bytes, Adt0)>), List<(Bytes, Adt0)>>(({
                            let c1588: Fn23 = v0.clone();
                            c1588.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1589 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f227(v0: List<(Bytes, Adt0)>, v1: (Bytes, Adt0)) -> List<(Bytes, Adt0)> {
    List::cons(v1, v0)
}

pub fn f228(v0: Fn24, p1595: List<List<(Bytes, Adt0)>>, p1596: List<List<(Bytes, Adt0)>>) -> List<List<(Bytes, Adt0)>> {
    let m1594 = (p1595, p1596);
    {
        let mut m1594 = m1594;
        loop {
            let step = {
                let (v1, v2) = m1594;
                let m1592 = v2;
                match m1592.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), List<List<(Bytes, Adt0)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), List<List<(Bytes, Adt0)>>>(({
                            let c1593: Fn24 = v0.clone();
                            c1593.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1594 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f229(v0: List<List<(Bytes, Adt0)>>, v1: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
    List::cons(v1, v0)
}

pub fn f230(v0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
    let a1598 = {
        let a1597 = v0.clone();
        length_list(a1597)
    };
    let a1599 = 1u64;
    if nat_le(a1598, a1599) {
        Ok(None::<List<List<(Bytes, Adt0)>>>)
    } else {
        Ok(Some(f249(v0)?))
    }
}

pub fn f231(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1600 = f250(v0.clone(), v1)?;
    match m1600 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let m1603 = f250(v0.clone(), {
                let a1601 = v1;
                let a1602 = 1u64;
                nat_add(a1601, a1602)?
            })?;
            match m1603 {
                None => {
                    Ok(None::<u64>)
                }
                Some(v3) => {
                    let m1606 = f250(v0.clone(), {
                        let a1604 = v1;
                        let a1605 = 2u64;
                        nat_add(a1604, a1605)?
                    })?;
                    match m1606 {
                        None => {
                            Ok(None::<u64>)
                        }
                        Some(v4) => {
                            let m1609 = f250(v0, {
                                let a1607 = v1;
                                let a1608 = 3u64;
                                nat_add(a1607, a1608)?
                            })?;
                            match m1609 {
                                None => {
                                    Ok(None::<u64>)
                                }
                                Some(v5) => {
                                    Ok(Some({
                                        let a1620 = {
                                            let a1618 = {
                                                let a1616 = {
                                                    let a1614 = {
                                                        let a1612 = {
                                                            let a1610 = v2;
                                                            let a1611 = 16u64;
                                                            nat_mul(a1610, a1611)?
                                                        };
                                                        let a1613 = v3;
                                                        nat_add(a1612, a1613)?
                                                    };
                                                    let a1615 = 16u64;
                                                    nat_mul(a1614, a1615)?
                                                };
                                                let a1617 = v4;
                                                nat_add(a1616, a1617)?
                                            };
                                            let a1619 = 16u64;
                                            nat_mul(a1618, a1619)?
                                        };
                                        let a1621 = v5;
                                        nat_add(a1620, a1621)?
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

pub fn f232(v0: u64) -> Bytes {
    f208(f208(f251(v0, 4096u64), f251(v0, 256u64)), f208(f251(v0, 16u64), f252(v0)))
}

pub fn f233(v0: u64) -> R<Bytes> {
    let a1622 = v0;
    let a1623 = 128u64;
    if nat_lt(a1622, a1623) {
        Ok(f205(v0))
    } else {
        let a1624 = v0;
        let a1625 = 2048u64;
        if nat_lt(a1624, a1625) {
            Ok(f208(f205({
                let a1629 = 192u64;
                let a1630 = {
                    let a1626 = v0;
                    let a1627 = 64u64;
                    let a1628 = 0u64;
                    nat_quot(a1626, a1627, a1628)
                };
                nat_add(a1629, a1630)?
            }), f205({
                let a1634 = 128u64;
                let a1635 = {
                    let a1631 = v0;
                    let a1632 = 64u64;
                    let a1633 = 0u64;
                    nat_rem(a1631, a1632, a1633)
                };
                nat_add(a1634, a1635)?
            })))
        } else {
            let a1636 = v0;
            let a1637 = 65536u64;
            if nat_lt(a1636, a1637) {
                Ok(f208(f205({
                    let a1641 = 224u64;
                    let a1642 = {
                        let a1638 = v0;
                        let a1639 = 4096u64;
                        let a1640 = 0u64;
                        nat_quot(a1638, a1639, a1640)
                    };
                    nat_add(a1641, a1642)?
                }), f208(f205({
                    let a1649 = 128u64;
                    let a1650 = {
                        let a1646 = {
                            let a1643 = v0;
                            let a1644 = 64u64;
                            let a1645 = 0u64;
                            nat_quot(a1643, a1644, a1645)
                        };
                        let a1647 = 64u64;
                        let a1648 = 0u64;
                        nat_rem(a1646, a1647, a1648)
                    };
                    nat_add(a1649, a1650)?
                }), f205({
                    let a1654 = 128u64;
                    let a1655 = {
                        let a1651 = v0;
                        let a1652 = 64u64;
                        let a1653 = 0u64;
                        nat_rem(a1651, a1652, a1653)
                    };
                    nat_add(a1654, a1655)?
                }))))
            } else {
                Ok(f208(f205({
                    let a1659 = 240u64;
                    let a1660 = {
                        let a1656 = v0;
                        let a1657 = 262144u64;
                        let a1658 = 0u64;
                        nat_quot(a1656, a1657, a1658)
                    };
                    nat_add(a1659, a1660)?
                }), f208(f205({
                    let a1667 = 128u64;
                    let a1668 = {
                        let a1664 = {
                            let a1661 = v0;
                            let a1662 = 4096u64;
                            let a1663 = 0u64;
                            nat_quot(a1661, a1662, a1663)
                        };
                        let a1665 = 64u64;
                        let a1666 = 0u64;
                        nat_rem(a1664, a1665, a1666)
                    };
                    nat_add(a1667, a1668)?
                }), f208(f205({
                    let a1675 = 128u64;
                    let a1676 = {
                        let a1672 = {
                            let a1669 = v0;
                            let a1670 = 64u64;
                            let a1671 = 0u64;
                            nat_quot(a1669, a1670, a1671)
                        };
                        let a1673 = 64u64;
                        let a1674 = 0u64;
                        nat_rem(a1672, a1673, a1674)
                    };
                    nat_add(a1675, a1676)?
                }), f205({
                    let a1680 = 128u64;
                    let a1681 = {
                        let a1677 = v0;
                        let a1678 = 64u64;
                        let a1679 = 0u64;
                        nat_rem(a1677, a1678, a1679)
                    };
                    nat_add(a1680, a1681)?
                })))))
            }
        }
    }
}

pub fn f234(v0: u64) -> Bytes {
    f208(f208(f45(Str::lit("`\\U")), f208(f232({
        let a1682 = v0;
        let a1683 = 65536u64;
        let a1684 = 0u64;
        nat_quot(a1682, a1683, a1684)
    }), f232(v0))), f45(Str::lit("` is not a Unicode scalar value")))
}

pub fn f235(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1685 = v2;
    let a1686 = v1;
    if nat_lt(a1685, a1686) {
        let v3: u64 = f170(v0, v2)?;
        let a1687 = v3;
        let a1688 = 32u64;
        if nat_lt(a1687, a1688) {
            Ok(None::<u64>)
        } else {
            let a1689 = v3;
            let a1690 = 34u64;
            if nat_eq(a1689, a1690) {
                Ok(None::<u64>)
            } else {
                let a1691 = v3;
                let a1692 = 92u64;
                if nat_eq(a1691, a1692) {
                    Ok(None::<u64>)
                } else {
                    Ok(Some({
                        let a1693 = v2;
                        let a1694 = 1u64;
                        nat_add(a1693, a1694)?
                    }))
                }
            }
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f236(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m1696 = {
        let (h1695, _) = v0;
        h1695
    };
    match m1696 {
        None => {
            (Some(v1), {
                let (_, h1697) = v0;
                h1697
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a1698 = v2;
                let a1699 = v1;
                append_bytes(a1698, a1699)
            }, {
                let (_, h1700) = v0;
                h1700
            }))
        }
    }
}

pub fn f237(v0: u64) -> bool {
    if f138(v0) {
        true
    } else {
        let a1701 = 47u64;
        let a1702 = v0;
        if if nat_lt(a1701, a1702) {
            let a1703 = v0;
            let a1704 = 58u64;
            nat_lt(a1703, a1704)
        } else {
            false
        } {
            true
        } else {
            let a1705 = v0;
            let a1706 = 46u64;
            if nat_eq(a1705, a1706) {
                true
            } else {
                let a1707 = v0;
                let a1708 = 39u64;
                if nat_eq(a1707, a1708) {
                    true
                } else {
                    let a1709 = v0;
                    let a1710 = 47u64;
                    if nat_eq(a1709, a1710) {
                        true
                    } else {
                        let a1711 = v0;
                        let a1712 = 45u64;
                        nat_eq(a1711, a1712)
                    }
                }
            }
        }
    }
}

pub fn f238(v0: Bytes, v1: bool, v2: Adt0) -> bool {
    if v1 {
        true
    } else {
        let m1713 = f50(v2);
        match m1713 {
            None => {
                false
            }
            Some(v3) => {
                f36(v3, v0)
            }
        }
    }
}

pub fn f239(v0: Fn25, p1717: List<Adt0>, p1718: List<Adt0>) -> List<Adt0> {
    let m1716 = (p1717, p1718);
    {
        let mut m1716 = m1716;
        loop {
            let step = {
                let (v1, v2) = m1716;
                let m1714 = v2;
                match m1714.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Adt0>), List<Adt0>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt0>, List<Adt0>), List<Adt0>>(({
                            let c1715: Fn25 = v0.clone();
                            c1715.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1716 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f240(v0: List<Adt0>, v1: Adt0) -> List<Adt0> {
    List::cons(v1, v0)
}

pub fn f241(v0: Adt16) -> Option<Adt16> {
    let m1720 = f253(match v0.clone() {
        Adt16::C0(h1719, _) => {
            (*h1719).clone()
        }
    });
    match m1720 {
        None => {
            None::<Adt16>
        }
        Some(v1) => {
            Some(Adt16::C0(std::rc::Rc::new(match v1.clone() {
                Adt18::C0(_, h1721) => {
                    (*h1721).clone()
                }
            }), List::cons(match v1 {
                Adt18::C0(h1722, _) => {
                    (*h1722).clone()
                }
            }, match v0 {
                Adt16::C0(_, h1723) => {
                    h1723
                }
            })))
        }
    }
}

pub fn f242(v0: Bytes, v1: u64, v2: Adt17) -> R<Option<Adt17>> {
    let v3: u64 = match v2.clone() {
        Adt17::C0(h1724, _) => {
            h1724
        }
    };
    let a1725 = v3;
    let a1726 = v1;
    if nat_lt(a1725, a1726) {
        let v4: u64 = f170(v0.clone(), v3)?;
        let a1727 = v4;
        let a1728 = 32u64;
        if if nat_lt(a1727, a1728) {
            true
        } else {
            let a1729 = v4;
            let a1730 = 34u64;
            if nat_eq(a1729, a1730) {
                true
            } else {
                let a1731 = v4;
                let a1732 = 92u64;
                if nat_eq(a1731, a1732) {
                    true
                } else {
                    let a1733 = v4;
                    let a1734 = 37u64;
                    if nat_eq(a1733, a1734) {
                        true
                    } else {
                        let a1735 = v4;
                        let a1736 = 127u64;
                        nat_eq(a1735, a1736)
                    }
                }
            }
        } {
            Ok(Some(Adt17::C0({
                let a1737 = v3;
                let a1738 = 1u64;
                nat_add(a1737, a1738)?
            }, List::cons(f254(v4), match v2 {
                Adt17::C0(_, h1739) => {
                    h1739
                }
            }))))
        } else {
            let a1740 = v4;
            let a1741 = 128u64;
            if nat_lt(a1740, a1741) {
                let v5: u64 = f255(v0.clone(), v1, v3)?;
                Ok(Some(Adt17::C0(v5, List::cons(f47(v0, v3, {
                    let a1742 = v5;
                    let a1743 = v3;
                    nat_sub(a1742, a1743)
                }), match v2 {
                    Adt17::C0(_, h1744) => {
                        h1744
                    }
                }))))
            } else {
                let v6: u64 = f209(v0.clone(), v3)?;
                let v7: u64 = f256(v0.clone(), v3)?;
                Ok(Some(Adt17::C0({
                    let a1745 = v3;
                    let a1746 = v6;
                    nat_add(a1745, a1746)?
                }, List::cons(if f257(v7)? {
                    f258(v7)
                } else {
                    f47(v0, v3, v6)
                }, match v2 {
                    Adt17::C0(_, h1747) => {
                        h1747
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt17>)
    }
}

pub fn f243(v0: List<Adt3>, v1: u64, v2: Bytes, v3: Adt15) -> R<Option<Adt15>> {
    let m1749 = match v3.clone() {
        Adt15::C0(_, _, _, h1748) => {
            h1748
        }
    };
    match m1749 {
        None => {
            if match v3.clone() {
                Adt15::C0(_, _, h1750, _) => {
                    h1750
                }
            } {
                let v5: u64 = match v3.clone() {
                    Adt15::C0(_, h1751, _, _) => {
                        h1751
                    }
                };
                let a1752 = f75(v0.clone(), v5);
                let a1753 = 3u64;
                if nat_eq(a1752, a1753) {
                    Ok(None::<Adt15>)
                } else {
                    let v6: Adt12 = f103(v0.clone(), v1, v5, v2)?;
                    let m1755 = match v6.clone() {
                        Adt12::C0(_, _, h1754) => {
                            h1754
                        }
                    };
                    match m1755 {
                        None => {
                            let a1759 = f75(v0, match v6.clone() {
                                Adt12::C0(_, h1758, _) => {
                                    h1758
                                }
                            });
                            let a1760 = 6u64;
                            if nat_eq(a1759, a1760) {
                                Ok(Some(Adt15::C0(List::cons(match v6.clone() {
                                    Adt12::C0(h1761, _, _) => {
                                        (*h1761).clone()
                                    }
                                }, match v3 {
                                    Adt15::C0(h1762, _, _, _) => {
                                        h1762
                                    }
                                }), {
                                    let a1764 = match v6 {
                                        Adt12::C0(_, h1763, _) => {
                                            h1763
                                        }
                                    };
                                    let a1765 = 1u64;
                                    nat_add(a1764, a1765)?
                                }, true, None::<Adt1>)))
                            } else {
                                Ok(Some(Adt15::C0(List::cons(match v6.clone() {
                                    Adt12::C0(h1766, _, _) => {
                                        (*h1766).clone()
                                    }
                                }, match v3 {
                                    Adt15::C0(h1767, _, _, _) => {
                                        h1767
                                    }
                                }), match v6 {
                                    Adt12::C0(_, h1768, _) => {
                                        h1768
                                    }
                                }, false, None::<Adt1>)))
                            }
                        }
                        Some(_) => {
                            Ok(Some(Adt15::C0(match v3 {
                                Adt15::C0(h1756, _, _, _) => {
                                    h1756
                                }
                            }, v5, false, match v6 {
                                Adt12::C0(_, _, h1757) => {
                                    h1757
                                }
                            })))
                        }
                    }
                }
            } else {
                Ok(None::<Adt15>)
            }
        }
        Some(_) => {
            Ok(None::<Adt15>)
        }
    }
}

pub fn f244(v0: List<Adt3>, v1: u64, v2: Adt13) -> R<Adt13> {
    let v3: u64 = match v2.clone() {
        Adt13::C0(h1769, _, _, _, _, _) => {
            h1769
        }
    };
    let a1771 = 256u64;
    let a1772 = match v2.clone() {
        Adt13::C0(_, h1770, _, _, _, _) => {
            h1770
        }
    };
    if nat_lt(a1771, a1772) {
        Ok(f259(v2, f111(v0, v1, v3), f150(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v4: u64 = f134(v0.clone(), v3);
        let a1773 = v4;
        let a1774 = 99u64;
        if nat_eq(a1773, a1774) {
            Ok(f259(v2, v1, f150(Str::lit("expected a value, found the end of the text"))))
        } else {
            let a1775 = v4;
            let a1776 = 11u64;
            if nat_eq(a1775, a1776) {
                Ok(f260(v2, {
                    let a1777 = v3;
                    let a1778 = 1u64;
                    nat_add(a1777, a1778)?
                }, Adt0::C2(f137(v0, v3))))
            } else {
                let a1779 = v4;
                let a1780 = 2u64;
                if nat_eq(a1779, a1780) {
                    f261(v2, {
                        let a1781 = v3;
                        let a1782 = 1u64;
                        nat_add(a1781, a1782)?
                    }, Adt14::C0(List::<Adt0>::nil()), 1u64)
                } else {
                    let a1783 = v4;
                    let a1784 = 0u64;
                    if nat_eq(a1783, a1784) {
                        f261(v2, {
                            let a1785 = v3;
                            let a1786 = 1u64;
                            nat_add(a1785, a1786)?
                        }, Adt14::C1(Bytes::lit(&[]), 0u64, List::<(Bytes, Adt0)>::nil()), 2u64)
                    } else {
                        let a1787 = v4;
                        let a1788 = 12u64;
                        if nat_eq(a1787, a1788) {
                            f262(v0.clone(), v1, v2, f111(v0, v1, v3))
                        } else {
                            Ok(f259(v2, f111(v0.clone(), v1, v3), f188(f150(Str::lit("expected a value, found ")), f100(v0, v3)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f245(v0: List<Adt3>, v1: Adt13) -> R<Adt13> {
    let a1790 = f134(v0, match v1.clone() {
        Adt13::C0(h1789, _, _, _, _, _) => {
            h1789
        }
    });
    let a1791 = 3u64;
    if nat_eq(a1790, a1791) {
        f263(v1)
    } else {
        Ok(Adt13::C0(match v1.clone() {
            Adt13::C0(h1792, _, _, _, _, _) => {
                h1792
            }
        }, match v1.clone() {
            Adt13::C0(_, h1793, _, _, _, _) => {
                h1793
            }
        }, 0u64, match v1 {
            Adt13::C0(_, _, _, h1794, _, _) => {
                h1794
            }
        }, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    }
}

pub fn f246(v0: List<Adt3>, v1: u64, v2: Adt13) -> R<Adt13> {
    let m1796 = match v2.clone() {
        Adt13::C0(_, _, _, h1795, _, _) => {
            h1795
        }
    };
    match m1796.uncons() {
        None => {
            Ok(f259(v2, 0u64, f150(Str::lit("no object is open"))))
        }
        Some((v3, v4)) => {
            let m1797 = v3;
            match m1797 {
                Adt14::C0(_) => {
                    Ok(f259(v2, 0u64, f150(Str::lit("no object is open"))))
                }
                Adt14::C1(_, _, v8) => {
                    let a1799 = f134(v0.clone(), match v2.clone() {
                        Adt13::C0(h1798, _, _, _, _, _) => {
                            h1798
                        }
                    });
                    let a1800 = 1u64;
                    if nat_eq(a1799, a1800) {
                        f263(v2)
                    } else {
                        f264(v0, v1, v2, v8, v4)
                    }
                }
            }
        }
    }
}

pub fn f247(v0: List<Adt3>, v1: Adt13) -> R<Adt13> {
    let m1802 = match v1.clone() {
        Adt13::C0(_, _, _, h1801, _, _) => {
            h1801
        }
    };
    match m1802.uncons() {
        None => {
            Ok(Adt13::C0(match v1.clone() {
                Adt13::C0(h1803, _, _, _, _, _) => {
                    h1803
                }
            }, match v1.clone() {
                Adt13::C0(_, h1804, _, _, _, _) => {
                    h1804
                }
            }, 9u64, List::<Adt14>::nil(), std::rc::Rc::new(match v1 {
                Adt13::C0(_, _, _, _, h1805, _) => {
                    (*h1805).clone()
                }
            }), None::<Adt1>))
        }
        Some((v2, v3)) => {
            let m1806 = v2;
            match m1806 {
                Adt14::C0(v4) => {
                    f265(v0, v1.clone(), List::cons(Adt14::C0(List::cons(match v1 {
                        Adt13::C0(_, _, _, _, h1807, _) => {
                            (*h1807).clone()
                        }
                    }, v4)), v3), 1u64, 4u64)
                }
                Adt14::C1(v5, v6, v7) => {
                    if f112(v7.clone(), v5.clone()) {
                        Ok(f259(v1, v6, f188(f188(f150(Str::lit("the member `")), v5), f150(Str::lit("` is written twice")))))
                    } else {
                        f265(v0, v1.clone(), List::cons(Adt14::C1(Bytes::lit(&[]), 0u64, List::cons((v5, match v1 {
                            Adt13::C0(_, _, _, _, h1808, _) => {
                                (*h1808).clone()
                            }
                        }), v7)), v3), 2u64, 5u64)
                    }
                }
            }
        }
    }
}

pub fn f248(v0: List<Adt3>, v1: u64, v2: Adt13, v3: u64, v4: Bytes) -> R<Adt13> {
    let a1810 = f134(v0.clone(), match v2.clone() {
        Adt13::C0(h1809, _, _, _, _, _) => {
            h1809
        }
    });
    let a1811 = v3;
    if nat_eq(a1810, a1811) {
        f263(v2)
    } else {
        Ok(f259(v2.clone(), f111(v0, v1, match v2 {
            Adt13::C0(h1812, _, _, _, _, _) => {
                h1812
            }
        }), v4))
    }
}

pub fn f249(v0: List<List<(Bytes, Adt0)>>) -> R<List<List<(Bytes, Adt0)>>> {
    Ok(f199({
        let (_, h1813) = {
            let (h1814, _) = f266(Fn26::F267, {
                let a1816 = {
                    let a1815 = v0.clone();
                    length_list(a1815)
                };
                let a1817 = 1u64;
                nat_add(a1816, a1817)?
            }, (v0, List::<List<(Bytes, Adt0)>>::nil()))?;
            h1814
        };
        h1813
    }))
}

pub fn f250(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1818 = f41(v0, v1);
    match m1818 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            f268(v2)
        }
    }
}

pub fn f251(v0: u64, v1: u64) -> Bytes {
    f252({
        let a1819 = v0;
        let a1820 = v1;
        let a1821 = 0u64;
        nat_quot(a1819, a1820, a1821)
    })
}

pub fn f252(v0: u64) -> Bytes {
    f47(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a1822 = v0;
        let a1823 = 16u64;
        let a1824 = 0u64;
        nat_rem(a1822, a1823, a1824)
    }, 1u64)
}

pub fn f253(v0: Adt0) -> Option<Adt18> {
    let m1825 = v0;
    match m1825 {
        Adt0::C0(_) => {
            None::<Adt18>
        }
        Adt0::C1(_, _) => {
            None::<Adt18>
        }
        Adt0::C2(_) => {
            None::<Adt18>
        }
        Adt0::C3(_) => {
            None::<Adt18>
        }
        Adt0::C4(_) => {
            None::<Adt18>
        }
        Adt0::C5 => {
            None::<Adt18>
        }
        Adt0::C6(r1826, r1827) => {
            let v1 = (*r1826).clone();
            let v2 = (*r1827).clone();
            Some(Adt18::C0(std::rc::Rc::new(v1), std::rc::Rc::new(v2)))
        }
        Adt0::C7(_, _, _) => {
            None::<Adt18>
        }
    }
}

pub fn f254(v0: u64) -> Bytes {
    let a1828 = v0;
    let a1829 = 34u64;
    if nat_eq(a1828, a1829) {
        f45(Str::lit("\\\""))
    } else {
        let a1830 = v0;
        let a1831 = 92u64;
        if nat_eq(a1830, a1831) {
            f45(Str::lit("\\\\"))
        } else {
            let a1832 = v0;
            let a1833 = 8u64;
            if nat_eq(a1832, a1833) {
                f45(Str::lit("\\b"))
            } else {
                let a1834 = v0;
                let a1835 = 12u64;
                if nat_eq(a1834, a1835) {
                    f45(Str::lit("\\f"))
                } else {
                    let a1836 = v0;
                    let a1837 = 10u64;
                    if nat_eq(a1836, a1837) {
                        f45(Str::lit("\\n"))
                    } else {
                        let a1838 = v0;
                        let a1839 = 13u64;
                        if nat_eq(a1838, a1839) {
                            f45(Str::lit("\\r"))
                        } else {
                            let a1840 = v0;
                            let a1841 = 9u64;
                            if nat_eq(a1840, a1841) {
                                f45(Str::lit("\\t"))
                            } else {
                                f208(f45(Str::lit("\\u00")), f269(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f255(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1842, _) = f70(Fn7::F270(v1, v0), {
        let a1843 = v1;
        let a1844 = v2;
        nat_sub(a1843, a1844)
    }, v2)?;
    Ok(h1842)
}

pub fn f256(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f170(v0.clone(), v1)?;
    let v3: u64 = {
        let a1847 = f170(v0.clone(), {
            let a1845 = v1;
            let a1846 = 1u64;
            nat_add(a1845, a1846)?
        })?;
        let a1848 = 128u64;
        nat_sub(a1847, a1848)
    };
    let v4: u64 = {
        let a1851 = f170(v0.clone(), {
            let a1849 = v1;
            let a1850 = 2u64;
            nat_add(a1849, a1850)?
        })?;
        let a1852 = 128u64;
        nat_sub(a1851, a1852)
    };
    let a1853 = v2;
    let a1854 = 128u64;
    if nat_lt(a1853, a1854) {
        Ok(v2)
    } else {
        let a1855 = v2;
        let a1856 = 224u64;
        if nat_lt(a1855, a1856) {
            let a1861 = {
                let a1859 = {
                    let a1857 = v2;
                    let a1858 = 192u64;
                    nat_sub(a1857, a1858)
                };
                let a1860 = 64u64;
                nat_mul(a1859, a1860)?
            };
            let a1862 = v3;
            nat_add(a1861, a1862)
        } else {
            let a1863 = v2;
            let a1864 = 240u64;
            if nat_lt(a1863, a1864) {
                let a1873 = {
                    let a1867 = {
                        let a1865 = v2;
                        let a1866 = 224u64;
                        nat_sub(a1865, a1866)
                    };
                    let a1868 = 4096u64;
                    nat_mul(a1867, a1868)?
                };
                let a1874 = {
                    let a1871 = {
                        let a1869 = v3;
                        let a1870 = 64u64;
                        nat_mul(a1869, a1870)?
                    };
                    let a1872 = v4;
                    nat_add(a1871, a1872)?
                };
                nat_add(a1873, a1874)
            } else {
                let a1891 = {
                    let a1877 = {
                        let a1875 = v2;
                        let a1876 = 240u64;
                        nat_sub(a1875, a1876)
                    };
                    let a1878 = 262144u64;
                    nat_mul(a1877, a1878)?
                };
                let a1892 = {
                    let a1889 = {
                        let a1879 = v3;
                        let a1880 = 4096u64;
                        nat_mul(a1879, a1880)?
                    };
                    let a1890 = {
                        let a1887 = {
                            let a1881 = v4;
                            let a1882 = 64u64;
                            nat_mul(a1881, a1882)?
                        };
                        let a1888 = {
                            let a1885 = f170(v0, {
                                let a1883 = v1;
                                let a1884 = 3u64;
                                nat_add(a1883, a1884)?
                            })?;
                            let a1886 = 128u64;
                            nat_sub(a1885, a1886)
                        };
                        nat_add(a1887, a1888)?
                    };
                    nat_add(a1889, a1890)?
                };
                nat_add(a1891, a1892)
            }
        }
    }
}

pub fn f257(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a1894 = {
            let a1893 = f271();
            length_bytes(a1893)
        };
        let a1895 = 6u64;
        let a1896 = 0u64;
        nat_quot(a1894, a1895, a1896)
    };
    let v2: u64 = {
        let m1899 = {
            let (h1898, _) = f272(Fn27::F273(v0), 32u64, Adt19::C0(0u64, v1))?;
            h1898
        };
        match m1899 {
            Adt19::C0(h1897, _) => {
                h1897
            }
        }
    };
    let a1900 = v2;
    let a1901 = v1;
    if nat_lt(a1900, a1901) {
        let a1902 = f274(v2, 0u64)?;
        let a1903 = v0;
        Ok(nat_le(a1902, a1903))
    } else {
        Ok(false)
    }
}

pub fn f258(v0: u64) -> Bytes {
    let a1904 = v0;
    let a1905 = 65536u64;
    if nat_lt(a1904, a1905) {
        f208(f45(Str::lit("\\u")), f232(v0))
    } else {
        f208(f45(Str::lit("\\U")), f208(f232({
            let a1906 = v0;
            let a1907 = 65536u64;
            let a1908 = 0u64;
            nat_quot(a1906, a1907, a1908)
        }), f232(v0)))
    }
}

pub fn f259(v0: Adt13, v1: u64, v2: Bytes) -> Adt13 {
    Adt13::C0(match v0.clone() {
        Adt13::C0(h1909, _, _, _, _, _) => {
            h1909
        }
    }, match v0.clone() {
        Adt13::C0(_, h1910, _, _, _, _) => {
            h1910
        }
    }, 9u64, match v0.clone() {
        Adt13::C0(_, _, _, h1911, _, _) => {
            h1911
        }
    }, std::rc::Rc::new(match v0 {
        Adt13::C0(_, _, _, _, h1912, _) => {
            (*h1912).clone()
        }
    }), Some(f275(v1, v2)))
}

pub fn f260(v0: Adt13, v1: u64, v2: Adt0) -> Adt13 {
    Adt13::C0(v1, match v0.clone() {
        Adt13::C0(_, h1913, _, _, _, _) => {
            h1913
        }
    }, 3u64, match v0 {
        Adt13::C0(_, _, _, h1914, _, _) => {
            h1914
        }
    }, std::rc::Rc::new(v2), None::<Adt1>)
}

pub fn f261(v0: Adt13, v1: u64, v2: Adt14, v3: u64) -> R<Adt13> {
    Ok(Adt13::C0(v1, {
        let a1916 = match v0.clone() {
            Adt13::C0(_, h1915, _, _, _, _) => {
                h1915
            }
        };
        let a1917 = 1u64;
        nat_add(a1916, a1917)?
    }, v3, List::cons(v2, match v0 {
        Adt13::C0(_, _, _, h1918, _, _) => {
            h1918
        }
    }), std::rc::Rc::new(Adt0::C5), None::<Adt1>))
}

pub fn f262(v0: List<Adt3>, _: u64, v2: Adt13, v3: u64) -> R<Adt13> {
    let v4: u64 = match v2.clone() {
        Adt13::C0(h1919, _, _, _, _, _) => {
            h1919
        }
    };
    let v5: Bytes = f137(v0.clone(), v4);
    let a1920 = v5.clone();
    let a1921 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a1920, a1921) {
        Ok(f260(v2, {
            let a1922 = v4;
            let a1923 = 1u64;
            nat_add(a1922, a1923)?
        }, Adt0::C0(true)))
    } else {
        let a1924 = v5.clone();
        let a1925 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        if equal(a1924, a1925) {
            Ok(f260(v2, {
                let a1926 = v4;
                let a1927 = 1u64;
                nat_add(a1926, a1927)?
            }, Adt0::C0(false)))
        } else {
            if f276(v5.clone())? {
                let m1928 = f277(v5.clone())?;
                match m1928 {
                    None => {
                        Ok(f259(v2, v3, f188(f188(f150(Str::lit("`")), v5), f150(Str::lit("` does not fit a 64-bit integer")))))
                    }
                    Some(v6) => {
                        Ok(f260(v2, {
                            let a1929 = v4;
                            let a1930 = 1u64;
                            nat_add(a1929, a1930)?
                        }, v6))
                    }
                }
            } else {
                if f86(v5.clone())? {
                    let a1933 = f134(v0, {
                        let a1931 = v4;
                        let a1932 = 1u64;
                        nat_add(a1931, a1932)?
                    });
                    let a1934 = 0u64;
                    if nat_eq(a1933, a1934) {
                        f261(v2, {
                            let a1935 = v4;
                            let a1936 = 2u64;
                            nat_add(a1935, a1936)?
                        }, Adt14::C1(Bytes::lit(&[]), 0u64, List::cons((f150(Str::lit("kind")), Adt0::C2(v5)), List::<(Bytes, Adt0)>::nil())), 2u64)
                    } else {
                        Ok(f260(v2, {
                            let a1937 = v4;
                            let a1938 = 1u64;
                            nat_add(a1937, a1938)?
                        }, Adt0::C2(v5)))
                    }
                } else {
                    Ok(f259(v2, v3, f188(f188(f150(Str::lit("`")), v5), f150(Str::lit("` is not a name; quote it to write a string")))))
                }
            }
        }
    }
}

pub fn f263(v0: Adt13) -> R<Adt13> {
    let m1940 = match v0.clone() {
        Adt13::C0(_, _, _, h1939, _, _) => {
            h1939
        }
    };
    match m1940.uncons() {
        None => {
            Ok(f259(v0, 0u64, f150(Str::lit("nothing to close"))))
        }
        Some((v1, v2)) => {
            let m1941 = v1;
            match m1941 {
                Adt14::C0(v3) => {
                    Ok(Adt13::C0({
                        let a1943 = match v0.clone() {
                            Adt13::C0(h1942, _, _, _, _, _) => {
                                h1942
                            }
                        };
                        let a1944 = 1u64;
                        nat_add(a1943, a1944)?
                    }, {
                        let a1946 = match v0 {
                            Adt13::C0(_, h1945, _, _, _, _) => {
                                h1945
                            }
                        };
                        let a1947 = 1u64;
                        nat_sub(a1946, a1947)
                    }, 3u64, v2, std::rc::Rc::new(Adt0::C3(std::rc::Rc::new(f135(v3)))), None::<Adt1>))
                }
                Adt14::C1(_, _, v6) => {
                    Ok(Adt13::C0({
                        let a1949 = match v0.clone() {
                            Adt13::C0(h1948, _, _, _, _, _) => {
                                h1948
                            }
                        };
                        let a1950 = 1u64;
                        nat_add(a1949, a1950)?
                    }, {
                        let a1952 = match v0 {
                            Adt13::C0(_, h1951, _, _, _, _) => {
                                h1951
                            }
                        };
                        let a1953 = 1u64;
                        nat_sub(a1952, a1953)
                    }, 3u64, v2, std::rc::Rc::new(Adt0::C4(std::rc::Rc::new(f162(f163(v6)?)))), None::<Adt1>))
                }
            }
        }
    }
}

pub fn f264(v0: List<Adt3>, v1: u64, v2: Adt13, v3: List<(Bytes, Adt0)>, v4: List<Adt14>) -> R<Adt13> {
    let v5: u64 = match v2.clone() {
        Adt13::C0(h1954, _, _, _, _, _) => {
            h1954
        }
    };
    let v6: u64 = f134(v0.clone(), v5);
    let v7: Bytes = f137(v0.clone(), v5);
    let a1955 = v6;
    let a1956 = 11u64;
    if if nat_eq(a1955, a1956) {
        true
    } else {
        let a1957 = v6;
        let a1958 = 12u64;
        if nat_eq(a1957, a1958) {
            f86(v7.clone())?
        } else {
            false
        }
    } {
        let a1961 = f134(v0.clone(), {
            let a1959 = v5;
            let a1960 = 1u64;
            nat_add(a1959, a1960)?
        });
        let a1962 = 7u64;
        if nat_eq(a1961, a1962) {
            Ok(Adt13::C0({
                let a1963 = v5;
                let a1964 = 2u64;
                nat_add(a1963, a1964)?
            }, match v2 {
                Adt13::C0(_, h1965, _, _, _, _) => {
                    h1965
                }
            }, 0u64, List::cons(Adt14::C1(v7, f111(v0, v1, v5), v3), v4), std::rc::Rc::new(Adt0::C5), None::<Adt1>))
        } else {
            Ok(f259(v2, f111(v0, v1, {
                let a1966 = v5;
                let a1967 = 1u64;
                nat_add(a1966, a1967)?
            }), f150(Str::lit("expected `:` after a member name"))))
        }
    } else {
        Ok(f259(v2, f111(v0, v1, v5), f150(Str::lit("expected a member name"))))
    }
}

pub fn f265(v0: List<Adt3>, v1: Adt13, v2: List<Adt14>, v3: u64, v4: u64) -> R<Adt13> {
    let a1969 = f134(v0, match v1.clone() {
        Adt13::C0(h1968, _, _, _, _, _) => {
            h1968
        }
    });
    let a1970 = 6u64;
    if nat_eq(a1969, a1970) {
        Ok(Adt13::C0({
            let a1972 = match v1.clone() {
                Adt13::C0(h1971, _, _, _, _, _) => {
                    h1971
                }
            };
            let a1973 = 1u64;
            nat_add(a1972, a1973)?
        }, match v1 {
            Adt13::C0(_, h1974, _, _, _, _) => {
                h1974
            }
        }, v3, v2, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    } else {
        Ok(Adt13::C0(match v1.clone() {
            Adt13::C0(h1975, _, _, _, _, _) => {
                h1975
            }
        }, match v1 {
            Adt13::C0(_, h1976, _, _, _, _) => {
                h1976
            }
        }, v4, v2, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    }
}

pub fn f266(v0: Fn26, p1981: u64, p1982: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)> {
    let m1980 = (p1981, p1982);
    {
        let mut m1980 = m1980;
        loop {
            let step = {
                let (v1, v2) = m1980;
                let m1977 = v1;
                if m1977 == 0 {
                    Err::<(u64, (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)), R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1977 - 1;
                    let m1979 = {
                        let c1978: Fn26 = v0.clone();
                        c1978.apply(v2.clone())?
                    };
                    match m1979 {
                        None => {
                            Err::<(u64, (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)), R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)), R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1980 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f267(v0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
    f278(v0)
}

pub fn f268(v0: u8) -> R<Option<u64>> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a2027 = {
            let a2003 = {
                let a1991 = {
                    let a1985 = {
                        let a1983 = v1;
                        let a1984 = 128u8;
                        fixed_u8::bit_and(a1983, a1984)
                    };
                    let a1986 = 128u8;
                    if equal(a1985, a1986) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a1992 = {
                    let a1989 = {
                        let a1987 = v1;
                        let a1988 = 64u8;
                        fixed_u8::bit_and(a1987, a1988)
                    };
                    let a1990 = 64u8;
                    if equal(a1989, a1990) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1991, a1992)?
            };
            let a2004 = {
                let a2001 = {
                    let a1995 = {
                        let a1993 = v1;
                        let a1994 = 32u8;
                        fixed_u8::bit_and(a1993, a1994)
                    };
                    let a1996 = 32u8;
                    if equal(a1995, a1996) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2002 = {
                    let a1999 = {
                        let a1997 = v1;
                        let a1998 = 16u8;
                        fixed_u8::bit_and(a1997, a1998)
                    };
                    let a2000 = 16u8;
                    if equal(a1999, a2000) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2001, a2002)?
            };
            nat_add(a2003, a2004)?
        };
        let a2028 = {
            let a2025 = {
                let a2013 = {
                    let a2007 = {
                        let a2005 = v1;
                        let a2006 = 8u8;
                        fixed_u8::bit_and(a2005, a2006)
                    };
                    let a2008 = 8u8;
                    if equal(a2007, a2008) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2014 = {
                    let a2011 = {
                        let a2009 = v1;
                        let a2010 = 4u8;
                        fixed_u8::bit_and(a2009, a2010)
                    };
                    let a2012 = 4u8;
                    if equal(a2011, a2012) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2013, a2014)?
            };
            let a2026 = {
                let a2023 = {
                    let a2017 = {
                        let a2015 = v1;
                        let a2016 = 2u8;
                        fixed_u8::bit_and(a2015, a2016)
                    };
                    let a2018 = 2u8;
                    if equal(a2017, a2018) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2024 = {
                    let a2021 = {
                        let a2019 = v1;
                        let a2020 = 1u8;
                        fixed_u8::bit_and(a2019, a2020)
                    };
                    let a2022 = 1u8;
                    if equal(a2021, a2022) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2023, a2024)?
            };
            nat_add(a2025, a2026)?
        };
        nat_add(a2027, a2028)?
    };
    let a2029 = v2;
    let a2030 = 48u64;
    if nat_lt(a2029, a2030) {
        Ok(None::<u64>)
    } else {
        let a2031 = v2;
        let a2032 = 57u64;
        if nat_le(a2031, a2032) {
            Ok(Some({
                let a2033 = v2;
                let a2034 = 48u64;
                nat_sub(a2033, a2034)
            }))
        } else {
            let a2035 = v2;
            let a2036 = 65u64;
            if nat_lt(a2035, a2036) {
                Ok(None::<u64>)
            } else {
                let a2037 = v2;
                let a2038 = 70u64;
                if nat_le(a2037, a2038) {
                    Ok(Some({
                        let a2039 = v2;
                        let a2040 = 55u64;
                        nat_sub(a2039, a2040)
                    }))
                } else {
                    let a2041 = v2;
                    let a2042 = 97u64;
                    if nat_lt(a2041, a2042) {
                        Ok(None::<u64>)
                    } else {
                        let a2043 = v2;
                        let a2044 = 102u64;
                        if nat_le(a2043, a2044) {
                            Ok(Some({
                                let a2045 = v2;
                                let a2046 = 87u64;
                                nat_sub(a2045, a2046)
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

pub fn f269(v0: u64) -> Bytes {
    f208(f251(v0, 16u64), f252(v0))
}

pub fn f270(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f279(v1, v0, v2)
}

pub fn f271() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f272(v0: Fn27, p2051: u64, p2052: Adt19) -> R<(Adt19, bool)> {
    let m2050 = (p2051, p2052);
    {
        let mut m2050 = m2050;
        loop {
            let step = {
                let (v1, v2) = m2050;
                let m2047 = v1;
                if m2047 == 0 {
                    Err::<(u64, Adt19), R<(Adt19, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2047 - 1;
                    let m2049 = {
                        let c2048: Fn27 = v0.clone();
                        c2048.apply(v2.clone())?
                    };
                    match m2049 {
                        None => {
                            Err::<(u64, Adt19), R<(Adt19, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt19), R<(Adt19, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2050 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f273(v0: u64, v1: Adt19) -> R<Option<Adt19>> {
    f280(v0, v1)
}

pub fn f274(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a2055 = {
            let a2053 = v0;
            let a2054 = 6u64;
            nat_mul(a2053, a2054)?
        };
        let a2056 = v1;
        nat_add(a2055, a2056)?
    };
    let a2067 = {
        let a2057 = f170(f271(), v2)?;
        let a2058 = 65536u64;
        nat_mul(a2057, a2058)?
    };
    let a2068 = {
        let a2065 = {
            let a2061 = f170(f271(), {
                let a2059 = v2;
                let a2060 = 1u64;
                nat_add(a2059, a2060)?
            })?;
            let a2062 = 256u64;
            nat_mul(a2061, a2062)?
        };
        let a2066 = f170(f271(), {
            let a2063 = v2;
            let a2064 = 2u64;
            nat_add(a2063, a2064)?
        })?;
        nat_add(a2065, a2066)?
    };
    nat_add(a2067, a2068)
}

pub fn f275(v0: u64, v1: Bytes) -> Adt1 {
    Adt1::C0(v0, v1)
}

pub fn f276(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a2069 = f139(v0.clone(), 0u64)?;
        let a2070 = 45u64;
        if nat_eq(a2069, a2070) {
            1u64
        } else {
            0u64
        }
    };
    let a2072 = v1;
    let a2073 = {
        let a2071 = v0.clone();
        length_bytes(a2071)
    };
    if nat_lt(a2072, a2073) {
        let a2075 = f142(v0.clone(), v1)?;
        let a2076 = {
            let a2074 = v0;
            length_bytes(a2074)
        };
        Ok(nat_eq(a2075, a2076))
    } else {
        Ok(false)
    }
}

pub fn f277(v0: Bytes) -> R<Option<Adt0>> {
    let v1: bool = {
        let a2077 = f139(v0.clone(), 0u64)?;
        let a2078 = 45u64;
        nat_eq(a2077, a2078)
    };
    let v2: u64 = if v1 {
        1u64
    } else {
        0u64
    };
    let v3: u64 = f281(v0.clone(), v2)?;
    let v4: Bytes = f47(v0.clone(), v3, {
        let a2080 = {
            let a2079 = v0;
            length_bytes(a2079)
        };
        let a2081 = v3;
        nat_sub(a2080, a2081)
    });
    let a2083 = {
        let a2082 = v4.clone();
        length_bytes(a2082)
    };
    let a2084 = 0u64;
    if nat_eq(a2083, a2084) {
        Ok(Some(Adt0::C1(false, 0u64)))
    } else {
        let a2086 = 19u64;
        let a2087 = {
            let a2085 = v4.clone();
            length_bytes(a2085)
        };
        if nat_lt(a2086, a2087) {
            Ok(None::<Adt0>)
        } else {
            let m2088 = f282(v4)?;
            match m2088 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v5) => {
                    if f283(v1, v5) {
                        Ok(Some(Adt0::C1(v1, v5)))
                    } else {
                        Ok(None::<Adt0>)
                    }
                }
            }
        }
    }
}

pub fn f278(v0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
    let v1: List<List<(Bytes, Adt0)>> = {
        let (h2089, _) = v0;
        h2089
    };
    let v2: List<List<(Bytes, Adt0)>> = {
        let (_, h2090) = v0;
        h2090
    };
    let m2091 = v1;
    match m2091.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>)
        }
        Some((v3, v4)) => {
            let m2092 = v4;
            match m2092.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Adt0)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f284(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f279(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a2093 = v2;
    let a2094 = v1;
    if nat_lt(a2093, a2094) {
        if f285(f170(v0, v2)?) {
            Ok(Some({
                let a2095 = v2;
                let a2096 = 1u64;
                nat_add(a2095, a2096)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f280(v0: u64, v1: Adt19) -> R<Option<Adt19>> {
    let v2: u64 = match v1.clone() {
        Adt19::C0(h2097, _) => {
            h2097
        }
    };
    let v3: u64 = match v1 {
        Adt19::C0(_, h2098) => {
            h2098
        }
    };
    let a2099 = v2;
    let a2100 = v3;
    if nat_lt(a2099, a2100) {
        let v4: u64 = {
            let a2103 = {
                let a2101 = v2;
                let a2102 = v3;
                nat_add(a2101, a2102)?
            };
            let a2104 = 2u64;
            let a2105 = 0u64;
            nat_quot(a2103, a2104, a2105)
        };
        let a2106 = f274(v4, 3u64)?;
        let a2107 = v0;
        if nat_lt(a2106, a2107) {
            Ok(Some(Adt19::C0({
                let a2108 = v4;
                let a2109 = 1u64;
                nat_add(a2108, a2109)?
            }, v3)))
        } else {
            Ok(Some(Adt19::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt19>)
    }
}

pub fn f281(v0: Bytes, v1: u64) -> R<u64> {
    let (h2110, _) = f70(Fn7::F286(v0.clone()), {
        let a2112 = {
            let a2111 = v0;
            length_bytes(a2111)
        };
        let a2113 = 1u64;
        nat_add(a2112, a2113)?
    }, v1)?;
    Ok(h2110)
}

pub fn f282(v0: Bytes) -> R<Option<u64>> {
    if f287(v0.clone())? {
        Ok(Some({
            let (_, h2114) = {
                let (h2115, _) = f288(Fn28::F289(v0.clone()), {
                    let a2116 = v0;
                    length_bytes(a2116)
                }, (0u64, 0u64))?;
                h2115
            };
            h2114
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f283(v0: bool, v1: u64) -> bool {
    if v0 {
        let a2117 = 0u64;
        let a2118 = v1;
        if nat_lt(a2117, a2118) {
            let a2119 = v1;
            let a2120 = 9223372036854775808u64;
            nat_le(a2119, a2120)
        } else {
            false
        }
    } else {
        let a2121 = v1;
        let a2122 = 9223372036854775807u64;
        nat_le(a2121, a2122)
    }
}

pub fn f284(v0: List<(Bytes, Adt0)>, v1: List<(Bytes, Adt0)>) -> R<List<(Bytes, Adt0)>> {
    let v2: u64 = {
        let a2127 = {
            let a2125 = {
                let a2123 = v0.clone();
                length_list(a2123)
            };
            let a2126 = {
                let a2124 = v1.clone();
                length_list(a2124)
            };
            nat_add(a2125, a2126)?
        };
        let a2128 = 1u64;
        nat_add(a2127, a2128)?
    };
    Ok(f198({
        let (_, h2129) = {
            let (_, h2130) = {
                let (h2131, _) = f290(Fn29::F291, v2, (v0, (v1, List::<(Bytes, Adt0)>::nil())));
                h2131
            };
            h2130
        };
        h2129
    }))
}

pub fn f285(v0: u64) -> bool {
    let a2132 = v0;
    let a2133 = 32u64;
    if nat_lt(a2132, a2133) {
        false
    } else {
        let a2134 = v0;
        let a2135 = 127u64;
        if nat_lt(a2134, a2135) {
            let a2136 = v0;
            let a2137 = 34u64;
            if nat_eq(a2136, a2137) {
                false
            } else {
                let a2138 = v0;
                let a2139 = 92u64;
                if nat_eq(a2138, a2139) {
                    false
                } else {
                    let a2142 = {
                        let a2140 = v0;
                        let a2141 = 37u64;
                        nat_eq(a2140, a2141)
                    };
                    bool_not(a2142)
                }
            }
        } else {
            false
        }
    }
}

pub fn f286(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f292(v0, v1)
}

pub fn f287(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a2143 = v0.clone();
        length_bytes(a2143)
    };
    let a2144 = 0u64;
    let a2145 = v1;
    if nat_lt(a2144, a2145) {
        let a2146 = f293(v0.clone())?;
        let a2147 = v1;
        if nat_eq(a2146, a2147) {
            let a2148 = 1u64;
            let a2149 = v1;
            if nat_lt(a2148, a2149) {
                let m2152 = {
                    let a2150 = v0;
                    let a2151 = 0u64;
                    index_bytes(a2150, a2151)
                };
                match m2152 {
                    None => {
                        Ok(false)
                    }
                    Some(v2) => {
                        let a2153 = v2;
                        let a2154 = 48u8;
                        Ok(!equal(a2153, a2154))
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

pub fn f288(v0: Fn28, p2159: u64, p2160: (u64, u64)) -> R<((u64, u64), bool)> {
    let m2158 = (p2159, p2160);
    {
        let mut m2158 = m2158;
        loop {
            let step = {
                let (v1, v2) = m2158;
                let m2155 = v1;
                if m2155 == 0 {
                    Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2155 - 1;
                    let m2157 = {
                        let c2156: Fn28 = v0.clone();
                        c2156.apply(v2)?
                    };
                    match m2157 {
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
                Ok(next) => { m2158 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f289(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    f294(v0, v1)
}

pub fn f290(v0: Fn29, p2165: u64, p2166: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool) {
    let m2164 = (p2165, p2166);
    {
        let mut m2164 = m2164;
        loop {
            let step = {
                let (v1, v2) = m2164;
                let m2161 = v1;
                if m2161 == 0 {
                    Err::<(u64, (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))), ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool)>((v2, false))
                } else {
                    let v3 = m2161 - 1;
                    let m2163 = {
                        let c2162: Fn29 = v0.clone();
                        c2162.apply(v2.clone())
                    };
                    match m2163 {
                        None => {
                            Err::<(u64, (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))), ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))), ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m2164 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f291(v0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
    f295(v0)
}

pub fn f292(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let a2167 = f139(v0, v1)?;
    let a2168 = 48u64;
    if nat_eq(a2167, a2168) {
        Ok(Some({
            let a2169 = v1;
            let a2170 = 1u64;
            nat_add(a2169, a2170)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f293(v0: Bytes) -> R<u64> {
    let (h2171, _) = f70(Fn7::F296(v0.clone()), {
        let a2172 = v0;
        length_bytes(a2172)
    }, 0u64)?;
    Ok(h2171)
}

pub fn f294(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    let m2176 = {
        let a2174 = v0;
        let a2175 = {
            let (h2173, _) = v1;
            h2173
        };
        index_bytes(a2174, a2175)
    };
    match m2176 {
        None => {
            Ok(None::<(u64, u64)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a2178 = {
                    let (h2177, _) = v1;
                    h2177
                };
                let a2179 = 1u64;
                nat_add(a2178, a2179)?
            }, {
                let a2183 = {
                    let a2181 = {
                        let (_, h2180) = v1;
                        h2180
                    };
                    let a2182 = 10u64;
                    nat_mul(a2181, a2182)?
                };
                let a2184 = f297(v2)?;
                nat_add(a2183, a2184)?
            })))
        }
    }
}

pub fn f295(v0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
    let v1: List<(Bytes, Adt0)> = {
        let (h2185, _) = v0.clone();
        h2185
    };
    let v2: List<(Bytes, Adt0)> = {
        let (h2186, _) = {
            let (_, h2187) = v0.clone();
            h2187
        };
        h2186
    };
    let v3: List<(Bytes, Adt0)> = {
        let (_, h2188) = {
            let (_, h2189) = v0;
            h2189
        };
        h2188
    };
    let m2190 = v1.clone();
    match m2190.uncons() {
        None => {
            let m2191 = v2;
            match m2191.uncons() {
                None => {
                    None::<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Adt0)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m2192 = v2.clone();
            match m2192.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Adt0)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f298({
                        let (h2193, _) = v8.clone();
                        h2193
                    }, {
                        let (h2194, _) = v6.clone();
                        h2194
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

pub fn f296(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m2197 = {
        let a2195 = v0;
        let a2196 = v1;
        index_bytes(a2195, a2196)
    };
    match m2197 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            if f299(v2)? {
                Ok(Some({
                    let a2198 = v1;
                    let a2199 = 1u64;
                    nat_add(a2198, a2199)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f297(v0: u8) -> R<u64> {
    let a2246 = {
        let v1: u8 = v0;
        let a2244 = {
            let a2220 = {
                let a2208 = {
                    let a2202 = {
                        let a2200 = v1;
                        let a2201 = 128u8;
                        fixed_u8::bit_and(a2200, a2201)
                    };
                    let a2203 = 128u8;
                    if equal(a2202, a2203) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a2209 = {
                    let a2206 = {
                        let a2204 = v1;
                        let a2205 = 64u8;
                        fixed_u8::bit_and(a2204, a2205)
                    };
                    let a2207 = 64u8;
                    if equal(a2206, a2207) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2208, a2209)?
            };
            let a2221 = {
                let a2218 = {
                    let a2212 = {
                        let a2210 = v1;
                        let a2211 = 32u8;
                        fixed_u8::bit_and(a2210, a2211)
                    };
                    let a2213 = 32u8;
                    if equal(a2212, a2213) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2219 = {
                    let a2216 = {
                        let a2214 = v1;
                        let a2215 = 16u8;
                        fixed_u8::bit_and(a2214, a2215)
                    };
                    let a2217 = 16u8;
                    if equal(a2216, a2217) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2218, a2219)?
            };
            nat_add(a2220, a2221)?
        };
        let a2245 = {
            let a2242 = {
                let a2230 = {
                    let a2224 = {
                        let a2222 = v1;
                        let a2223 = 8u8;
                        fixed_u8::bit_and(a2222, a2223)
                    };
                    let a2225 = 8u8;
                    if equal(a2224, a2225) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2231 = {
                    let a2228 = {
                        let a2226 = v1;
                        let a2227 = 4u8;
                        fixed_u8::bit_and(a2226, a2227)
                    };
                    let a2229 = 4u8;
                    if equal(a2228, a2229) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2230, a2231)?
            };
            let a2243 = {
                let a2240 = {
                    let a2234 = {
                        let a2232 = v1;
                        let a2233 = 2u8;
                        fixed_u8::bit_and(a2232, a2233)
                    };
                    let a2235 = 2u8;
                    if equal(a2234, a2235) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2241 = {
                    let a2238 = {
                        let a2236 = v1;
                        let a2237 = 1u8;
                        fixed_u8::bit_and(a2236, a2237)
                    };
                    let a2239 = 1u8;
                    if equal(a2238, a2239) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2240, a2241)?
            };
            nat_add(a2242, a2243)?
        };
        nat_add(a2244, a2245)?
    };
    let a2247 = 48u64;
    Ok(nat_sub(a2246, a2247))
}

pub fn f298(v0: Bytes, v1: Bytes) -> bool {
    let a2252 = {
        let a2248 = v0;
        let a2249 = v1;
        compare_bytes(a2248, a2249)
    };
    let a2253 = {
        let a2250 = Bytes::lit(&[]);
        let a2251 = Bytes::lit(&[0x01]);
        compare_bytes(a2250, a2251)
    };
    equal(a2252, a2253)
}

pub fn f299(v0: u8) -> R<bool> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a2298 = {
            let a2274 = {
                let a2262 = {
                    let a2256 = {
                        let a2254 = v1;
                        let a2255 = 128u8;
                        fixed_u8::bit_and(a2254, a2255)
                    };
                    let a2257 = 128u8;
                    if equal(a2256, a2257) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a2263 = {
                    let a2260 = {
                        let a2258 = v1;
                        let a2259 = 64u8;
                        fixed_u8::bit_and(a2258, a2259)
                    };
                    let a2261 = 64u8;
                    if equal(a2260, a2261) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2262, a2263)?
            };
            let a2275 = {
                let a2272 = {
                    let a2266 = {
                        let a2264 = v1;
                        let a2265 = 32u8;
                        fixed_u8::bit_and(a2264, a2265)
                    };
                    let a2267 = 32u8;
                    if equal(a2266, a2267) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2273 = {
                    let a2270 = {
                        let a2268 = v1;
                        let a2269 = 16u8;
                        fixed_u8::bit_and(a2268, a2269)
                    };
                    let a2271 = 16u8;
                    if equal(a2270, a2271) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2272, a2273)?
            };
            nat_add(a2274, a2275)?
        };
        let a2299 = {
            let a2296 = {
                let a2284 = {
                    let a2278 = {
                        let a2276 = v1;
                        let a2277 = 8u8;
                        fixed_u8::bit_and(a2276, a2277)
                    };
                    let a2279 = 8u8;
                    if equal(a2278, a2279) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2285 = {
                    let a2282 = {
                        let a2280 = v1;
                        let a2281 = 4u8;
                        fixed_u8::bit_and(a2280, a2281)
                    };
                    let a2283 = 4u8;
                    if equal(a2282, a2283) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2284, a2285)?
            };
            let a2297 = {
                let a2294 = {
                    let a2288 = {
                        let a2286 = v1;
                        let a2287 = 2u8;
                        fixed_u8::bit_and(a2286, a2287)
                    };
                    let a2289 = 2u8;
                    if equal(a2288, a2289) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2295 = {
                    let a2292 = {
                        let a2290 = v1;
                        let a2291 = 1u8;
                        fixed_u8::bit_and(a2290, a2291)
                    };
                    let a2293 = 1u8;
                    if equal(a2292, a2293) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2294, a2295)?
            };
            nat_add(a2296, a2297)?
        };
        nat_add(a2298, a2299)?
    };
    let a2300 = 48u64;
    let a2301 = v2;
    if nat_le(a2300, a2301) {
        let a2302 = v2;
        let a2303 = 57u64;
        Ok(nat_le(a2302, a2303))
    } else {
        Ok(false)
    }
}

pub fn run(p0: Adt0, p1: Bytes, p2: u64) -> R<Result<Adt0, Adt1>> {
    f0(p0, p1, p2)
}
