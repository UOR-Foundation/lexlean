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
    C0(u64, List<Adt2>, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(u64, u64, u64, List<Adt6>, std::rc::Rc<Adt0>, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(List<Adt0>),
    C1(Bytes, u64, List<(Bytes, Adt0)>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(u64, List<Bytes>, bool, Option<Adt1>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(u64, List<Bytes>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Fn0 {
    F4(u64, Bytes),
}

impl Fn0 {
    pub fn apply(&self, p0: Adt4) -> R<Option<Adt4>> {
        match self {
            Fn0::F4(k0, k1) => f4(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F12,
}

impl Fn1 {
    pub fn apply(&self, p0: List<Adt2>, p1: Adt2) -> List<Adt2> {
        match self {
            Fn1::F12 => f12(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F14(u64, List<Adt2>),
}

impl Fn2 {
    pub fn apply(&self, p0: Adt5) -> R<Option<Adt5>> {
        match self {
            Fn2::F14(k0, k1) => f14(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F35(u64, Bytes),
}

impl Fn3 {
    pub fn apply(&self, p0: Adt7) -> R<Option<Adt7>> {
        match self {
            Fn3::F35(k0, k1) => f35(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F39(u64, Bytes),
    F86(u64, Bytes),
    F115(Bytes),
    F116(Bytes),
    F120(Bytes),
    F139(Bytes),
    F151(u64, Bytes),
}

impl Fn4 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn4::F39(k0, k1) => f39(*k0, k1.clone(), p0),
            Fn4::F86(k0, k1) => f86(*k0, k1.clone(), p0),
            Fn4::F115(k0) => f115(k0.clone(), p0),
            Fn4::F116(k0) => f116(k0.clone(), p0),
            Fn4::F120(k0) => f120(k0.clone(), p0),
            Fn4::F139(k0) => f139(k0.clone(), p0),
            Fn4::F151(k0, k1) => f151(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F47,
}

impl Fn5 {
    pub fn apply(&self, p0: List<Bytes>) -> Option<List<Bytes>> {
        match self {
            Fn5::F47 => f47(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F49,
}

impl Fn6 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> List<Bytes> {
        match self {
            Fn6::F49 => f49(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F80(Bytes),
}

impl Fn7 {
    pub fn apply(&self, p0: bool, p1: (Bytes, Adt0)) -> bool {
        match self {
            Fn7::F80(k0) => f80(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F88,
}

impl Fn8 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn8::F88 => f88(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F100,
}

impl Fn9 {
    pub fn apply(&self, p0: Adt0, p1: Adt0) -> Adt0 {
        match self {
            Fn9::F100 => f100(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F102,
}

impl Fn10 {
    pub fn apply(&self, p0: Adt0, p1: (Bytes, Adt0)) -> Adt0 {
        match self {
            Fn10::F102 => f102(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F106,
}

impl Fn11 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>, p1: (Bytes, Adt0)) -> List<List<(Bytes, Adt0)>> {
        match self {
            Fn11::F106 => f106(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F108,
}

impl Fn12 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
        match self {
            Fn12::F108 => f108(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F119(Bytes),
}

impl Fn13 {
    pub fn apply(&self, p0: (u64, u64)) -> R<Option<(u64, u64)>> {
        match self {
            Fn13::F119(k0) => f119(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F122(u64, Bytes),
}

impl Fn14 {
    pub fn apply(&self, p0: Adt8) -> R<Option<Adt8>> {
        match self {
            Fn14::F122(k0, k1) => f122(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F124,
}

impl Fn15 {
    pub fn apply(&self, p0: List<(Bytes, Adt0)>, p1: (Bytes, Adt0)) -> List<(Bytes, Adt0)> {
        match self {
            Fn15::F124 => f124(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F126,
}

impl Fn16 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>, p1: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
        match self {
            Fn16::F126 => f126(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F148,
}

impl Fn17 {
    pub fn apply(&self, p0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
        match self {
            Fn17::F148 => f148(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F154(u64),
}

impl Fn18 {
    pub fn apply(&self, p0: Adt9) -> R<Option<Adt9>> {
        match self {
            Fn18::F154(k0) => f154(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F162,
}

impl Fn19 {
    pub fn apply(&self, p0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
        match self {
            Fn19::F162 => f162(p0),
        }
    }
}

pub fn f0(v0: Bytes) -> R<Result<Adt0, Adt1>> {
    let m1 = f1(v0.clone())?;
    match m1 {
        Ok(v1) => {
            f2(v1, {
                let a2 = v0;
                length_bytes(a2)
            })
        }
        Err(v2) => {
            Ok(Err::<Adt0, Adt1>(v2))
        }
    }
}

pub fn f1(v0: Bytes) -> R<Result<List<Adt2>, Adt1>> {
    let v1: u64 = {
        let a3 = v0.clone();
        length_bytes(a3)
    };
    let v2: Adt4 = {
        let (h4, _) = f3(Fn0::F4(v1, v0), {
            let a5 = v1;
            let a6 = 1u64;
            nat_add(a5, a6)?
        }, Adt4::C0(0u64, List::<Adt2>::nil(), None::<Adt1>))?;
        h4
    };
    let m8 = match v2.clone() {
        Adt4::C0(_, _, h7) => {
            h7
        }
    };
    match m8 {
        None => {
            Ok(Ok::<List<Adt2>, Adt1>(f5(match v2 {
                Adt4::C0(_, h9, _) => {
                    h9
                }
            })))
        }
        Some(v3) => {
            Ok(Err::<List<Adt2>, Adt1>(v3))
        }
    }
}

pub fn f2(v0: List<Adt2>, v1: u64) -> R<Result<Adt0, Adt1>> {
    let v2: Adt5 = f6(v0.clone(), v1, 0u64, 0u64)?;
    let m11 = match v2.clone() {
        Adt5::C0(_, _, _, _, _, h10) => {
            h10
        }
    };
    match m11 {
        None => {
            let a13 = match v2.clone() {
                Adt5::C0(_, _, h12, _, _, _) => {
                    h12
                }
            };
            let a14 = 9u64;
            if nat_eq(a13, a14) {
                let a17 = match v2.clone() {
                    Adt5::C0(h15, _, _, _, _, _) => {
                        h15
                    }
                };
                let a18 = {
                    let a16 = v0.clone();
                    length_list(a16)
                };
                if nat_lt(a17, a18) {
                    Ok(Err::<Adt0, Adt1>(f7(f8(v0, v1, match v2 {
                        Adt5::C0(h19, _, _, _, _, _) => {
                            h19
                        }
                    }), f9(Str::lit("unexpected text after the value")))))
                } else {
                    Ok(Ok::<Adt0, Adt1>(match v2 {
                        Adt5::C0(_, _, _, _, h20, _) => {
                            (*h20).clone()
                        }
                    }))
                }
            } else {
                Ok(Err::<Adt0, Adt1>(f7(v1, f9(Str::lit("the reader ran out of steps")))))
            }
        }
        Some(v3) => {
            Ok(Err::<Adt0, Adt1>(v3))
        }
    }
}

pub fn f3(v0: Fn0, p25: u64, p26: Adt4) -> R<(Adt4, bool)> {
    let m24 = (p25, p26);
    {
        let mut m24 = m24;
        loop {
            let step = {
                let (v1, v2) = m24;
                let m21 = v1;
                if m21 == 0 {
                    Err::<(u64, Adt4), R<(Adt4, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m21 - 1;
                    let m23 = {
                        let c22: Fn0 = v0.clone();
                        c22.apply(v2.clone())?
                    };
                    match m23 {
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
                Ok(next) => { m24 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f4(v0: u64, v1: Bytes, v2: Adt4) -> R<Option<Adt4>> {
    f10(v1, v0, v2)
}

pub fn f5(v0: List<Adt2>) -> List<Adt2> {
    f11(Fn1::F12, List::<Adt2>::nil(), v0)
}

pub fn f6(v0: List<Adt2>, v1: u64, v2: u64, v3: u64) -> R<Adt5> {
    let (h27, _) = f13(Fn2::F14(v1, v0.clone()), {
        let a31 = {
            let a29 = {
                let a28 = v0;
                length_list(a28)
            };
            let a30 = 4u64;
            nat_mul(a29, a30)?
        };
        let a32 = 8u64;
        nat_add(a31, a32)?
    }, Adt5::C0(v2, v3, 0u64, List::<Adt6>::nil(), std::rc::Rc::new(Adt0::C5), None::<Adt1>))?;
    Ok(h27)
}

pub fn f7(v0: u64, v1: Bytes) -> Adt1 {
    Adt1::C0(v0, v1)
}

pub fn f8(v0: List<Adt2>, v1: u64, v2: u64) -> u64 {
    let m33 = f15(v0, v2);
    match m33 {
        None => {
            v1
        }
        Some(v3) => {
            match v3 {
                Adt2::C0(_, h34, _) => {
                    h34
                }
            }
        }
    }
}

pub fn f9(v0: Str) -> Bytes {
    let a35 = v0;
    utf8_encode(a35)
}

pub fn f10(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let m37 = match v2.clone() {
        Adt4::C0(_, _, h36) => {
            h36
        }
    };
    match m37 {
        None => {
            let v4: u64 = match v2.clone() {
                Adt4::C0(h38, _, _) => {
                    h38
                }
            };
            let a39 = v4;
            let a40 = v1;
            if nat_lt(a39, a40) {
                let v5: u64 = f16(v0.clone(), v4)?;
                let a41 = 0u64;
                let a42 = v5;
                if nat_lt(a41, a42) {
                    Ok(Some(Adt4::C0({
                        let a43 = v4;
                        let a44 = v5;
                        nat_add(a43, a44)?
                    }, match v2 {
                        Adt4::C0(_, h45, _) => {
                            h45
                        }
                    }, None::<Adt1>)))
                } else {
                    if f17(v0.clone(), v4, 123u8) {
                        Ok(f18(v2, Adt3::C0, {
                            let a46 = v4;
                            let a47 = 1u64;
                            nat_add(a46, a47)?
                        }))
                    } else {
                        if f17(v0.clone(), v4, 125u8) {
                            Ok(f18(v2, Adt3::C1, {
                                let a48 = v4;
                                let a49 = 1u64;
                                nat_add(a48, a49)?
                            }))
                        } else {
                            if f17(v0.clone(), v4, 91u8) {
                                Ok(f18(v2, Adt3::C2, {
                                    let a50 = v4;
                                    let a51 = 1u64;
                                    nat_add(a50, a51)?
                                }))
                            } else {
                                if f17(v0.clone(), v4, 93u8) {
                                    Ok(f18(v2, Adt3::C3, {
                                        let a52 = v4;
                                        let a53 = 1u64;
                                        nat_add(a52, a53)?
                                    }))
                                } else {
                                    if f17(v0.clone(), v4, 40u8) {
                                        Ok(f18(v2, Adt3::C4, {
                                            let a54 = v4;
                                            let a55 = 1u64;
                                            nat_add(a54, a55)?
                                        }))
                                    } else {
                                        if f17(v0.clone(), v4, 41u8) {
                                            Ok(f18(v2, Adt3::C5, {
                                                let a56 = v4;
                                                let a57 = 1u64;
                                                nat_add(a56, a57)?
                                            }))
                                        } else {
                                            if f17(v0.clone(), v4, 44u8) {
                                                Ok(f18(v2, Adt3::C6, {
                                                    let a58 = v4;
                                                    let a59 = 1u64;
                                                    nat_add(a58, a59)?
                                                }))
                                            } else {
                                                if f17(v0.clone(), v4, 59u8) {
                                                    Ok(f18(v2, Adt3::C10, {
                                                        let a60 = v4;
                                                        let a61 = 1u64;
                                                        nat_add(a60, a61)?
                                                    }))
                                                } else {
                                                    if f17(v0.clone(), v4, 58u8) {
                                                        f19(v0, v2)
                                                    } else {
                                                        if f17(v0.clone(), v4, 34u8) {
                                                            f20(v0, v1, v2)
                                                        } else {
                                                            f21(v0, v1, v2)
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

pub fn f11(v0: Fn1, p65: List<Adt2>, p66: List<Adt2>) -> List<Adt2> {
    let m64 = (p65, p66);
    {
        let mut m64 = m64;
        loop {
            let step = {
                let (v1, v2) = m64;
                let m62 = v2;
                match m62.uncons() {
                    None => {
                        Err::<(List<Adt2>, List<Adt2>), List<Adt2>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt2>, List<Adt2>), List<Adt2>>(({
                            let c63: Fn1 = v0.clone();
                            c63.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m64 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f12(v0: List<Adt2>, v1: Adt2) -> List<Adt2> {
    List::cons(v1, v0)
}

pub fn f13(v0: Fn2, p71: u64, p72: Adt5) -> R<(Adt5, bool)> {
    let m70 = (p71, p72);
    {
        let mut m70 = m70;
        loop {
            let step = {
                let (v1, v2) = m70;
                let m67 = v1;
                if m67 == 0 {
                    Err::<(u64, Adt5), R<(Adt5, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m67 - 1;
                    let m69 = {
                        let c68: Fn2 = v0.clone();
                        c68.apply(v2.clone())?
                    };
                    match m69 {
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
                Ok(next) => { m70 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f14(v0: u64, v1: List<Adt2>, v2: Adt5) -> R<Option<Adt5>> {
    f22(v1, v0, v2)
}

pub fn f15(v0: List<Adt2>, v1: u64) -> Option<Adt2> {
    let a73 = v0;
    let a74 = v1;
    index_list(a73, a74)
}

pub fn f16(v0: Bytes, v1: u64) -> R<u64> {
    if if f23(v0.clone(), v1, 9u8, 13u8) {
        true
    } else {
        f24(v0.clone(), v1, 32u8)
    } {
        Ok(1u64)
    } else {
        if f24(v0.clone(), v1, 194u8) {
            if if f24(v0.clone(), {
                let a75 = v1;
                let a76 = 1u64;
                nat_add(a75, a76)?
            }, 133u8) {
                true
            } else {
                f24(v0, {
                    let a77 = v1;
                    let a78 = 1u64;
                    nat_add(a77, a78)?
                }, 160u8)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            if f24(v0.clone(), v1, 225u8) {
                if if f24(v0.clone(), {
                    let a79 = v1;
                    let a80 = 1u64;
                    nat_add(a79, a80)?
                }, 154u8) {
                    f24(v0, {
                        let a81 = v1;
                        let a82 = 2u64;
                        nat_add(a81, a82)?
                    }, 128u8)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                if f24(v0.clone(), v1, 226u8) {
                    if f24(v0.clone(), {
                        let a83 = v1;
                        let a84 = 1u64;
                        nat_add(a83, a84)?
                    }, 128u8) {
                        if if f23(v0.clone(), {
                            let a85 = v1;
                            let a86 = 2u64;
                            nat_add(a85, a86)?
                        }, 128u8, 138u8) {
                            true
                        } else {
                            if f24(v0.clone(), {
                                let a87 = v1;
                                let a88 = 2u64;
                                nat_add(a87, a88)?
                            }, 168u8) {
                                true
                            } else {
                                if f24(v0.clone(), {
                                    let a89 = v1;
                                    let a90 = 2u64;
                                    nat_add(a89, a90)?
                                }, 169u8) {
                                    true
                                } else {
                                    f24(v0, {
                                        let a91 = v1;
                                        let a92 = 2u64;
                                        nat_add(a91, a92)?
                                    }, 175u8)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        if if f24(v0.clone(), {
                            let a93 = v1;
                            let a94 = 1u64;
                            nat_add(a93, a94)?
                        }, 129u8) {
                            f24(v0, {
                                let a95 = v1;
                                let a96 = 2u64;
                                nat_add(a95, a96)?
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
                    if f24(v0.clone(), v1, 227u8) {
                        if if f24(v0.clone(), {
                            let a97 = v1;
                            let a98 = 1u64;
                            nat_add(a97, a98)?
                        }, 128u8) {
                            f24(v0, {
                                let a99 = v1;
                                let a100 = 2u64;
                                nat_add(a99, a100)?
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

pub fn f17(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m101 = f25(v0, v1);
    match m101 {
        None => {
            false
        }
        Some(v3) => {
            let a102 = v3;
            let a103 = v2;
            equal(a102, a103)
        }
    }
}

pub fn f18(v0: Adt4, v1: Adt3, v2: u64) -> Option<Adt4> {
    Some(Adt4::C0(v2, List::cons(Adt2::C0(std::rc::Rc::new(v1), match v0.clone() {
        Adt4::C0(h104, _, _) => {
            h104
        }
    }, v2), match v0 {
        Adt4::C0(_, h105, _) => {
            h105
        }
    }), None::<Adt1>))
}

pub fn f19(v0: Bytes, v1: Adt4) -> R<Option<Adt4>> {
    let v2: u64 = match v1.clone() {
        Adt4::C0(h106, _, _) => {
            h106
        }
    };
    if f17(v0.clone(), {
        let a107 = v2;
        let a108 = 1u64;
        nat_add(a107, a108)?
    }, 61u8) {
        Ok(f18(v1, Adt3::C8, {
            let a109 = v2;
            let a110 = 2u64;
            nat_add(a109, a110)?
        }))
    } else {
        if f17(v0, {
            let a111 = v2;
            let a112 = 1u64;
            nat_add(a111, a112)?
        }, 58u8) {
            Ok(f18(v1, Adt3::C9, {
                let a113 = v2;
                let a114 = 2u64;
                nat_add(a113, a114)?
            }))
        } else {
            Ok(f18(v1, Adt3::C7, {
                let a115 = v2;
                let a116 = 1u64;
                nat_add(a115, a116)?
            }))
        }
    }
}

pub fn f20(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let v3: u64 = match v2.clone() {
        Adt4::C0(h117, _, _) => {
            h117
        }
    };
    let v4: Adt7 = f26(v0, v1, v3)?;
    let m119 = match v4.clone() {
        Adt7::C0(_, _, _, h118) => {
            h118
        }
    };
    match m119 {
        None => {
            if match v4.clone() {
                Adt7::C0(_, _, h121, _) => {
                    h121
                }
            } {
                Ok(f18(v2, Adt3::C11(f27(match v4.clone() {
                    Adt7::C0(_, h122, _, _) => {
                        h122
                    }
                })), match v4 {
                    Adt7::C0(h123, _, _, _) => {
                        h123
                    }
                }))
            } else {
                Ok(Some(Adt4::C0(v3, match v2 {
                    Adt4::C0(_, h124, _) => {
                        h124
                    }
                }, Some(f28(v3, f29(Str::lit("unterminated string")))))))
            }
        }
        Some(v5) => {
            Ok(Some(Adt4::C0(v3, match v2 {
                Adt4::C0(_, h120, _) => {
                    h120
                }
            }, Some(v5))))
        }
    }
}

pub fn f21(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let v3: u64 = match v2.clone() {
        Adt4::C0(h125, _, _) => {
            h125
        }
    };
    let v4: u64 = f30(v0.clone(), v1, v3)?;
    Ok(f18(v2, Adt3::C12(f31(v0, v3, {
        let a126 = v4;
        let a127 = v3;
        nat_sub(a126, a127)
    })), v4))
}

pub fn f22(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Option<Adt5>> {
    let m129 = match v2.clone() {
        Adt5::C0(_, _, _, _, _, h128) => {
            h128
        }
    };
    match m129 {
        None => {
            let a131 = match v2.clone() {
                Adt5::C0(_, _, h130, _, _, _) => {
                    h130
                }
            };
            let a132 = 9u64;
            if nat_eq(a131, a132) {
                Ok(None::<Adt5>)
            } else {
                Ok(Some(f32(v0, v1, v2)?))
            }
        }
        Some(_) => {
            Ok(None::<Adt5>)
        }
    }
}

pub fn f23(v0: Bytes, v1: u64, v2: u8, v3: u8) -> bool {
    let m133 = f25(v0, v1);
    match m133 {
        None => {
            false
        }
        Some(v4) => {
            f33(v4, v2, v3)
        }
    }
}

pub fn f24(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m134 = f25(v0, v1);
    match m134 {
        None => {
            false
        }
        Some(v3) => {
            let a135 = v3;
            let a136 = v2;
            equal(a135, a136)
        }
    }
}

pub fn f25(v0: Bytes, v1: u64) -> Option<u8> {
    let a137 = v0;
    let a138 = v1;
    index_bytes(a137, a138)
}

pub fn f26(v0: Bytes, v1: u64, v2: u64) -> R<Adt7> {
    let (h139, _) = f34(Fn3::F35(v1, v0), {
        let a142 = {
            let a140 = v1;
            let a141 = v2;
            nat_sub(a140, a141)
        };
        let a143 = 1u64;
        nat_add(a142, a143)?
    }, Adt7::C0({
        let a144 = v2;
        let a145 = 1u64;
        nat_add(a144, a145)?
    }, List::<Bytes>::nil(), false, None::<Adt1>))?;
    Ok(h139)
}

pub fn f27(v0: List<Bytes>) -> Bytes {
    f36(f37(v0))
}

pub fn f28(v0: u64, v1: Bytes) -> Adt1 {
    Adt1::C0(v0, v1)
}

pub fn f29(v0: Str) -> Bytes {
    let a146 = v0;
    utf8_encode(a146)
}

pub fn f30(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h147, _) = f38(Fn4::F39(v1, v0), {
        let a148 = v1;
        let a149 = v2;
        nat_sub(a148, a149)
    }, v2)?;
    Ok(h147)
}

pub fn f31(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m153 = {
        let a150 = v0;
        let a151 = v1;
        let a152 = v2;
        slice_bytes(a150, a151, a152)
    };
    match m153 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f32(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(_, _, h154, _, _, _) => {
            h154
        }
    };
    let a155 = v3;
    let a156 = 0u64;
    if nat_eq(a155, a156) {
        f40(v0, v1, v2)
    } else {
        let a157 = v3;
        let a158 = 1u64;
        if nat_eq(a157, a158) {
            f41(v0, v2)
        } else {
            let a159 = v3;
            let a160 = 2u64;
            if nat_eq(a159, a160) {
                f42(v0, v1, v2)
            } else {
                let a161 = v3;
                let a162 = 3u64;
                if nat_eq(a161, a162) {
                    f43(v0, v2)
                } else {
                    let a163 = v3;
                    let a164 = 4u64;
                    if nat_eq(a163, a164) {
                        f44(v0, v1, v2, 3u64, f9(Str::lit("expected `,` or `]`")))
                    } else {
                        f44(v0, v1, v2, 1u64, f9(Str::lit("expected `,` or `}`")))
                    }
                }
            }
        }
    }
}

pub fn f33(v0: u8, v1: u8, v2: u8) -> bool {
    let m167 = {
        let a165 = v0;
        let a166 = v1;
        fixed_u8::checked_sub(a165, a166)
    };
    match m167 {
        None => {
            false
        }
        Some(_) => {
            let m170 = {
                let a168 = v2;
                let a169 = v0;
                fixed_u8::checked_sub(a168, a169)
            };
            match m170 {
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

pub fn f34(v0: Fn3, p175: u64, p176: Adt7) -> R<(Adt7, bool)> {
    let m174 = (p175, p176);
    {
        let mut m174 = m174;
        loop {
            let step = {
                let (v1, v2) = m174;
                let m171 = v1;
                if m171 == 0 {
                    Err::<(u64, Adt7), R<(Adt7, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m171 - 1;
                    let m173 = {
                        let c172: Fn3 = v0.clone();
                        c172.apply(v2.clone())?
                    };
                    match m173 {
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
                Ok(next) => { m174 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f35(v0: u64, v1: Bytes, v2: Adt7) -> R<Option<Adt7>> {
    f45(v1, v0, v2)
}

pub fn f36(v0: List<Bytes>) -> Bytes {
    let m179 = {
        let (h177, _) = f46(Fn5::F47, {
            let a178 = v0.clone();
            length_list(a178)
        }, v0);
        h177
    };
    match m179.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, _)) => {
            v1
        }
    }
}

pub fn f37(v0: List<Bytes>) -> List<Bytes> {
    f48(Fn6::F49, List::<Bytes>::nil(), v0)
}

pub fn f38(v0: Fn4, p184: u64, p185: u64) -> R<(u64, bool)> {
    let m183 = (p184, p185);
    {
        let mut m183 = m183;
        loop {
            let step = {
                let (v1, v2) = m183;
                let m180 = v1;
                if m180 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m180 - 1;
                    let m182 = {
                        let c181: Fn4 = v0.clone();
                        c181.apply(v2)?
                    };
                    match m182 {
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
                Ok(next) => { m183 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f39(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f50(v1, v0, v2)
}

pub fn f40(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h186, _, _, _, _, _) => {
            h186
        }
    };
    let a188 = 256u64;
    let a189 = match v2.clone() {
        Adt5::C0(_, h187, _, _, _, _) => {
            h187
        }
    };
    if nat_lt(a188, a189) {
        Ok(f51(v2, f8(v0, v1, v3), f9(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v4: u64 = f52(v0.clone(), v3);
        let a190 = v4;
        let a191 = 99u64;
        if nat_eq(a190, a191) {
            Ok(f51(v2, v1, f9(Str::lit("expected a value, found the end of the text"))))
        } else {
            let a192 = v4;
            let a193 = 11u64;
            if nat_eq(a192, a193) {
                Ok(f53(v2, {
                    let a194 = v3;
                    let a195 = 1u64;
                    nat_add(a194, a195)?
                }, Adt0::C2(f54(v0, v3))))
            } else {
                let a196 = v4;
                let a197 = 2u64;
                if nat_eq(a196, a197) {
                    f55(v2, {
                        let a198 = v3;
                        let a199 = 1u64;
                        nat_add(a198, a199)?
                    }, Adt6::C0(List::<Adt0>::nil()), 1u64)
                } else {
                    let a200 = v4;
                    let a201 = 0u64;
                    if nat_eq(a200, a201) {
                        f55(v2, {
                            let a202 = v3;
                            let a203 = 1u64;
                            nat_add(a202, a203)?
                        }, Adt6::C1(Bytes::lit(&[]), 0u64, List::<(Bytes, Adt0)>::nil()), 2u64)
                    } else {
                        let a204 = v4;
                        let a205 = 12u64;
                        if nat_eq(a204, a205) {
                            f56(v0.clone(), v1, v2, f8(v0, v1, v3))
                        } else {
                            Ok(f51(v2, f8(v0.clone(), v1, v3), f57(f9(Str::lit("expected a value, found ")), f58(v0, v3)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f41(v0: List<Adt2>, v1: Adt5) -> R<Adt5> {
    let a207 = f52(v0, match v1.clone() {
        Adt5::C0(h206, _, _, _, _, _) => {
            h206
        }
    });
    let a208 = 3u64;
    if nat_eq(a207, a208) {
        f59(v1)
    } else {
        Ok(Adt5::C0(match v1.clone() {
            Adt5::C0(h209, _, _, _, _, _) => {
                h209
            }
        }, match v1.clone() {
            Adt5::C0(_, h210, _, _, _, _) => {
                h210
            }
        }, 0u64, match v1 {
            Adt5::C0(_, _, _, h211, _, _) => {
                h211
            }
        }, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    }
}

pub fn f42(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let m213 = match v2.clone() {
        Adt5::C0(_, _, _, h212, _, _) => {
            h212
        }
    };
    match m213.uncons() {
        None => {
            Ok(f51(v2, 0u64, f9(Str::lit("no object is open"))))
        }
        Some((v3, v4)) => {
            let m214 = v3;
            match m214 {
                Adt6::C0(_) => {
                    Ok(f51(v2, 0u64, f9(Str::lit("no object is open"))))
                }
                Adt6::C1(_, _, v8) => {
                    let a216 = f52(v0.clone(), match v2.clone() {
                        Adt5::C0(h215, _, _, _, _, _) => {
                            h215
                        }
                    });
                    let a217 = 1u64;
                    if nat_eq(a216, a217) {
                        f59(v2)
                    } else {
                        f60(v0, v1, v2, v8, v4)
                    }
                }
            }
        }
    }
}

pub fn f43(v0: List<Adt2>, v1: Adt5) -> R<Adt5> {
    let m219 = match v1.clone() {
        Adt5::C0(_, _, _, h218, _, _) => {
            h218
        }
    };
    match m219.uncons() {
        None => {
            Ok(Adt5::C0(match v1.clone() {
                Adt5::C0(h220, _, _, _, _, _) => {
                    h220
                }
            }, match v1.clone() {
                Adt5::C0(_, h221, _, _, _, _) => {
                    h221
                }
            }, 9u64, List::<Adt6>::nil(), std::rc::Rc::new(match v1 {
                Adt5::C0(_, _, _, _, h222, _) => {
                    (*h222).clone()
                }
            }), None::<Adt1>))
        }
        Some((v2, v3)) => {
            let m223 = v2;
            match m223 {
                Adt6::C0(v4) => {
                    f61(v0, v1.clone(), List::cons(Adt6::C0(List::cons(match v1 {
                        Adt5::C0(_, _, _, _, h224, _) => {
                            (*h224).clone()
                        }
                    }, v4)), v3), 1u64, 4u64)
                }
                Adt6::C1(v5, v6, v7) => {
                    if f62(v7.clone(), v5.clone()) {
                        Ok(f51(v1, v6, f57(f57(f9(Str::lit("the member `")), v5), f9(Str::lit("` is written twice")))))
                    } else {
                        f61(v0, v1.clone(), List::cons(Adt6::C1(Bytes::lit(&[]), 0u64, List::cons((v5, match v1 {
                            Adt5::C0(_, _, _, _, h225, _) => {
                                (*h225).clone()
                            }
                        }), v7)), v3), 2u64, 5u64)
                    }
                }
            }
        }
    }
}

pub fn f44(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: Bytes) -> R<Adt5> {
    let a227 = f52(v0.clone(), match v2.clone() {
        Adt5::C0(h226, _, _, _, _, _) => {
            h226
        }
    });
    let a228 = v3;
    if nat_eq(a227, a228) {
        f59(v2)
    } else {
        Ok(f51(v2.clone(), f8(v0, v1, match v2 {
            Adt5::C0(h229, _, _, _, _, _) => {
                h229
            }
        }), v4))
    }
}

pub fn f45(v0: Bytes, v1: u64, v2: Adt7) -> R<Option<Adt7>> {
    let m231 = match v2.clone() {
        Adt7::C0(_, _, _, h230) => {
            h230
        }
    };
    match m231 {
        None => {
            if match v2.clone() {
                Adt7::C0(_, _, h232, _) => {
                    h232
                }
            } {
                Ok(None::<Adt7>)
            } else {
                let v4: u64 = match v2.clone() {
                    Adt7::C0(h233, _, _, _) => {
                        h233
                    }
                };
                let a234 = v4;
                let a235 = v1;
                if nat_lt(a234, a235) {
                    if f17(v0.clone(), v4, 34u8) {
                        Ok(Some(Adt7::C0({
                            let a236 = v4;
                            let a237 = 1u64;
                            nat_add(a236, a237)?
                        }, match v2 {
                            Adt7::C0(_, h238, _, _) => {
                                h238
                            }
                        }, true, None::<Adt1>)))
                    } else {
                        if f17(v0.clone(), v4, 92u8) {
                            Ok(Some(f63(v0, v1, v2)?))
                        } else {
                            let a239 = f64(v0.clone(), v4)?;
                            let a240 = 32u64;
                            if nat_lt(a239, a240) {
                                Ok(Some(f65(v2, v4, f29(Str::lit("a control character must be escaped in a string")))))
                            } else {
                                let v5: u64 = f66(v0.clone(), v1, v4)?;
                                Ok(Some(f67(v2, v5, f31(v0, v4, {
                                    let a241 = v5;
                                    let a242 = v4;
                                    nat_sub(a241, a242)
                                }))))
                            }
                        }
                    }
                } else {
                    Ok(None::<Adt7>)
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt7>)
        }
    }
}

pub fn f46(v0: Fn5, p247: u64, p248: List<Bytes>) -> (List<Bytes>, bool) {
    let m246 = (p247, p248);
    {
        let mut m246 = m246;
        loop {
            let step = {
                let (v1, v2) = m246;
                let m243 = v1;
                if m243 == 0 {
                    Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, false))
                } else {
                    let v3 = m243 - 1;
                    let m245 = {
                        let c244: Fn5 = v0.clone();
                        c244.apply(v2.clone())
                    };
                    match m245 {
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
                Ok(next) => { m246 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f47(v0: List<Bytes>) -> Option<List<Bytes>> {
    f68(v0)
}

pub fn f48(v0: Fn6, p252: List<Bytes>, p253: List<Bytes>) -> List<Bytes> {
    let m251 = (p252, p253);
    {
        let mut m251 = m251;
        loop {
            let step = {
                let (v1, v2) = m251;
                let m249 = v2;
                match m249.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), List<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), List<Bytes>>(({
                            let c250: Fn6 = v0.clone();
                            c250.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m251 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f49(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f50(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a254 = v2;
    let a255 = v1;
    if nat_lt(a254, a255) {
        if f69(v0, v2)? {
            Ok(None::<u64>)
        } else {
            Ok(Some({
                let a256 = v2;
                let a257 = 1u64;
                nat_add(a256, a257)?
            }))
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f51(v0: Adt5, v1: u64, v2: Bytes) -> Adt5 {
    Adt5::C0(match v0.clone() {
        Adt5::C0(h258, _, _, _, _, _) => {
            h258
        }
    }, match v0.clone() {
        Adt5::C0(_, h259, _, _, _, _) => {
            h259
        }
    }, 9u64, match v0.clone() {
        Adt5::C0(_, _, _, h260, _, _) => {
            h260
        }
    }, std::rc::Rc::new(match v0 {
        Adt5::C0(_, _, _, _, h261, _) => {
            (*h261).clone()
        }
    }), Some(f7(v1, v2)))
}

pub fn f52(v0: List<Adt2>, v1: u64) -> u64 {
    let m262 = f15(v0, v1);
    match m262 {
        None => {
            99u64
        }
        Some(v2) => {
            f70(match v2 {
                Adt2::C0(h263, _, _) => {
                    (*h263).clone()
                }
            })
        }
    }
}

pub fn f53(v0: Adt5, v1: u64, v2: Adt0) -> Adt5 {
    Adt5::C0(v1, match v0.clone() {
        Adt5::C0(_, h264, _, _, _, _) => {
            h264
        }
    }, 3u64, match v0 {
        Adt5::C0(_, _, _, h265, _, _) => {
            h265
        }
    }, std::rc::Rc::new(v2), None::<Adt1>)
}

pub fn f54(v0: List<Adt2>, v1: u64) -> Bytes {
    let m266 = f15(v0, v1);
    match m266 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            f71(match v2 {
                Adt2::C0(h267, _, _) => {
                    (*h267).clone()
                }
            })
        }
    }
}

pub fn f55(v0: Adt5, v1: u64, v2: Adt6, v3: u64) -> R<Adt5> {
    Ok(Adt5::C0(v1, {
        let a269 = match v0.clone() {
            Adt5::C0(_, h268, _, _, _, _) => {
                h268
            }
        };
        let a270 = 1u64;
        nat_add(a269, a270)?
    }, v3, List::cons(v2, match v0 {
        Adt5::C0(_, _, _, h271, _, _) => {
            h271
        }
    }), std::rc::Rc::new(Adt0::C5), None::<Adt1>))
}

pub fn f56(v0: List<Adt2>, _: u64, v2: Adt5, v3: u64) -> R<Adt5> {
    let v4: u64 = match v2.clone() {
        Adt5::C0(h272, _, _, _, _, _) => {
            h272
        }
    };
    let v5: Bytes = f54(v0.clone(), v4);
    let a273 = v5.clone();
    let a274 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a273, a274) {
        Ok(f53(v2, {
            let a275 = v4;
            let a276 = 1u64;
            nat_add(a275, a276)?
        }, Adt0::C0(true)))
    } else {
        let a277 = v5.clone();
        let a278 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        if equal(a277, a278) {
            Ok(f53(v2, {
                let a279 = v4;
                let a280 = 1u64;
                nat_add(a279, a280)?
            }, Adt0::C0(false)))
        } else {
            if f72(v5.clone())? {
                let m281 = f73(v5.clone())?;
                match m281 {
                    None => {
                        Ok(f51(v2, v3, f57(f57(f9(Str::lit("`")), v5), f9(Str::lit("` does not fit a 64-bit integer")))))
                    }
                    Some(v6) => {
                        Ok(f53(v2, {
                            let a282 = v4;
                            let a283 = 1u64;
                            nat_add(a282, a283)?
                        }, v6))
                    }
                }
            } else {
                if f74(v5.clone())? {
                    let a286 = f52(v0, {
                        let a284 = v4;
                        let a285 = 1u64;
                        nat_add(a284, a285)?
                    });
                    let a287 = 0u64;
                    if nat_eq(a286, a287) {
                        f55(v2, {
                            let a288 = v4;
                            let a289 = 2u64;
                            nat_add(a288, a289)?
                        }, Adt6::C1(Bytes::lit(&[]), 0u64, List::cons((f9(Str::lit("kind")), Adt0::C2(v5)), List::<(Bytes, Adt0)>::nil())), 2u64)
                    } else {
                        Ok(f53(v2, {
                            let a290 = v4;
                            let a291 = 1u64;
                            nat_add(a290, a291)?
                        }, Adt0::C2(v5)))
                    }
                } else {
                    Ok(f51(v2, v3, f57(f57(f9(Str::lit("`")), v5), f9(Str::lit("` is not a name; quote it to write a string")))))
                }
            }
        }
    }
}

pub fn f57(v0: Bytes, v1: Bytes) -> Bytes {
    let a292 = v0;
    let a293 = v1;
    append_bytes(a292, a293)
}

pub fn f58(v0: List<Adt2>, v1: u64) -> R<Bytes> {
    let m294 = f15(v0, v1);
    match m294 {
        None => {
            Ok(f9(Str::lit("the end of the text")))
        }
        Some(v2) => {
            f75(match v2 {
                Adt2::C0(h295, _, _) => {
                    (*h295).clone()
                }
            })
        }
    }
}

pub fn f59(v0: Adt5) -> R<Adt5> {
    let m297 = match v0.clone() {
        Adt5::C0(_, _, _, h296, _, _) => {
            h296
        }
    };
    match m297.uncons() {
        None => {
            Ok(f51(v0, 0u64, f9(Str::lit("nothing to close"))))
        }
        Some((v1, v2)) => {
            let m298 = v1;
            match m298 {
                Adt6::C0(v3) => {
                    Ok(Adt5::C0({
                        let a300 = match v0.clone() {
                            Adt5::C0(h299, _, _, _, _, _) => {
                                h299
                            }
                        };
                        let a301 = 1u64;
                        nat_add(a300, a301)?
                    }, {
                        let a303 = match v0 {
                            Adt5::C0(_, h302, _, _, _, _) => {
                                h302
                            }
                        };
                        let a304 = 1u64;
                        nat_sub(a303, a304)
                    }, 3u64, v2, std::rc::Rc::new(Adt0::C3(std::rc::Rc::new(f76(v3)))), None::<Adt1>))
                }
                Adt6::C1(_, _, v6) => {
                    Ok(Adt5::C0({
                        let a306 = match v0.clone() {
                            Adt5::C0(h305, _, _, _, _, _) => {
                                h305
                            }
                        };
                        let a307 = 1u64;
                        nat_add(a306, a307)?
                    }, {
                        let a309 = match v0 {
                            Adt5::C0(_, h308, _, _, _, _) => {
                                h308
                            }
                        };
                        let a310 = 1u64;
                        nat_sub(a309, a310)
                    }, 3u64, v2, std::rc::Rc::new(Adt0::C4(std::rc::Rc::new(f77(f78(v6)?)))), None::<Adt1>))
                }
            }
        }
    }
}

pub fn f60(v0: List<Adt2>, v1: u64, v2: Adt5, v3: List<(Bytes, Adt0)>, v4: List<Adt6>) -> R<Adt5> {
    let v5: u64 = match v2.clone() {
        Adt5::C0(h311, _, _, _, _, _) => {
            h311
        }
    };
    let v6: u64 = f52(v0.clone(), v5);
    let v7: Bytes = f54(v0.clone(), v5);
    let a312 = v6;
    let a313 = 11u64;
    if if nat_eq(a312, a313) {
        true
    } else {
        let a314 = v6;
        let a315 = 12u64;
        if nat_eq(a314, a315) {
            f74(v7.clone())?
        } else {
            false
        }
    } {
        let a318 = f52(v0.clone(), {
            let a316 = v5;
            let a317 = 1u64;
            nat_add(a316, a317)?
        });
        let a319 = 7u64;
        if nat_eq(a318, a319) {
            Ok(Adt5::C0({
                let a320 = v5;
                let a321 = 2u64;
                nat_add(a320, a321)?
            }, match v2 {
                Adt5::C0(_, h322, _, _, _, _) => {
                    h322
                }
            }, 0u64, List::cons(Adt6::C1(v7, f8(v0, v1, v5), v3), v4), std::rc::Rc::new(Adt0::C5), None::<Adt1>))
        } else {
            Ok(f51(v2, f8(v0, v1, {
                let a323 = v5;
                let a324 = 1u64;
                nat_add(a323, a324)?
            }), f9(Str::lit("expected `:` after a member name"))))
        }
    } else {
        Ok(f51(v2, f8(v0, v1, v5), f9(Str::lit("expected a member name"))))
    }
}

pub fn f61(v0: List<Adt2>, v1: Adt5, v2: List<Adt6>, v3: u64, v4: u64) -> R<Adt5> {
    let a326 = f52(v0, match v1.clone() {
        Adt5::C0(h325, _, _, _, _, _) => {
            h325
        }
    });
    let a327 = 6u64;
    if nat_eq(a326, a327) {
        Ok(Adt5::C0({
            let a329 = match v1.clone() {
                Adt5::C0(h328, _, _, _, _, _) => {
                    h328
                }
            };
            let a330 = 1u64;
            nat_add(a329, a330)?
        }, match v1 {
            Adt5::C0(_, h331, _, _, _, _) => {
                h331
            }
        }, v3, v2, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    } else {
        Ok(Adt5::C0(match v1.clone() {
            Adt5::C0(h332, _, _, _, _, _) => {
                h332
            }
        }, match v1 {
            Adt5::C0(_, h333, _, _, _, _) => {
                h333
            }
        }, v4, v2, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    }
}

pub fn f62(v0: List<(Bytes, Adt0)>, v1: Bytes) -> bool {
    f79(Fn7::F80(v1), false, v0)
}

pub fn f63(v0: Bytes, v1: u64, v2: Adt7) -> R<Adt7> {
    let v3: u64 = match v2.clone() {
        Adt7::C0(h334, _, _, _) => {
            h334
        }
    };
    let m337 = f25(v0.clone(), {
        let a335 = v3;
        let a336 = 1u64;
        nat_add(a335, a336)?
    });
    match m337 {
        None => {
            Ok(Adt7::C0(v1, match v2 {
                Adt7::C0(_, h338, _, _) => {
                    h338
                }
            }, false, None::<Adt1>))
        }
        Some(v4) => {
            let a339 = v4;
            let a340 = 34u8;
            if equal(a339, a340) {
                Ok(f67(v2, {
                    let a341 = v3;
                    let a342 = 2u64;
                    nat_add(a341, a342)?
                }, f29(Str::lit("\""))))
            } else {
                let a343 = v4;
                let a344 = 92u8;
                if equal(a343, a344) {
                    Ok(f67(v2, {
                        let a345 = v3;
                        let a346 = 2u64;
                        nat_add(a345, a346)?
                    }, f29(Str::lit("\\"))))
                } else {
                    let a347 = v4;
                    let a348 = 47u8;
                    if equal(a347, a348) {
                        Ok(f67(v2, {
                            let a349 = v3;
                            let a350 = 2u64;
                            nat_add(a349, a350)?
                        }, f29(Str::lit("/"))))
                    } else {
                        let a351 = v4;
                        let a352 = 98u8;
                        if equal(a351, a352) {
                            Ok(f67(v2, {
                                let a353 = v3;
                                let a354 = 2u64;
                                nat_add(a353, a354)?
                            }, f81(8u64)))
                        } else {
                            let a355 = v4;
                            let a356 = 102u8;
                            if equal(a355, a356) {
                                Ok(f67(v2, {
                                    let a357 = v3;
                                    let a358 = 2u64;
                                    nat_add(a357, a358)?
                                }, f81(12u64)))
                            } else {
                                let a359 = v4;
                                let a360 = 110u8;
                                if equal(a359, a360) {
                                    Ok(f67(v2, {
                                        let a361 = v3;
                                        let a362 = 2u64;
                                        nat_add(a361, a362)?
                                    }, f81(10u64)))
                                } else {
                                    let a363 = v4;
                                    let a364 = 114u8;
                                    if equal(a363, a364) {
                                        Ok(f67(v2, {
                                            let a365 = v3;
                                            let a366 = 2u64;
                                            nat_add(a365, a366)?
                                        }, f81(13u64)))
                                    } else {
                                        let a367 = v4;
                                        let a368 = 116u8;
                                        if equal(a367, a368) {
                                            Ok(f67(v2, {
                                                let a369 = v3;
                                                let a370 = 2u64;
                                                nat_add(a369, a370)?
                                            }, f81(9u64)))
                                        } else {
                                            let a371 = v4;
                                            let a372 = 117u8;
                                            if equal(a371, a372) {
                                                f82(v0, v2)
                                            } else {
                                                let a373 = v4;
                                                let a374 = 85u8;
                                                if equal(a373, a374) {
                                                    f83(v0, v2)
                                                } else {
                                                    Ok(f65(v2, v3, f84(f84(f29(Str::lit("`\\")), f31(v0.clone(), {
                                                        let a375 = v3;
                                                        let a376 = 1u64;
                                                        nat_add(a375, a376)?
                                                    }, f85(v0, {
                                                        let a377 = v3;
                                                        let a378 = 1u64;
                                                        nat_add(a377, a378)?
                                                    })?)), f29(Str::lit("` is not an escape")))))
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

pub fn f64(v0: Bytes, v1: u64) -> R<u64> {
    let m379 = f25(v0, v1);
    match m379 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a424 = {
                let a400 = {
                    let a388 = {
                        let a382 = {
                            let a380 = v3;
                            let a381 = 128u8;
                            fixed_u8::bit_and(a380, a381)
                        };
                        let a383 = 128u8;
                        if equal(a382, a383) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a389 = {
                        let a386 = {
                            let a384 = v3;
                            let a385 = 64u8;
                            fixed_u8::bit_and(a384, a385)
                        };
                        let a387 = 64u8;
                        if equal(a386, a387) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a388, a389)?
                };
                let a401 = {
                    let a398 = {
                        let a392 = {
                            let a390 = v3;
                            let a391 = 32u8;
                            fixed_u8::bit_and(a390, a391)
                        };
                        let a393 = 32u8;
                        if equal(a392, a393) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a399 = {
                        let a396 = {
                            let a394 = v3;
                            let a395 = 16u8;
                            fixed_u8::bit_and(a394, a395)
                        };
                        let a397 = 16u8;
                        if equal(a396, a397) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a398, a399)?
                };
                nat_add(a400, a401)?
            };
            let a425 = {
                let a422 = {
                    let a410 = {
                        let a404 = {
                            let a402 = v3;
                            let a403 = 8u8;
                            fixed_u8::bit_and(a402, a403)
                        };
                        let a405 = 8u8;
                        if equal(a404, a405) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a411 = {
                        let a408 = {
                            let a406 = v3;
                            let a407 = 4u8;
                            fixed_u8::bit_and(a406, a407)
                        };
                        let a409 = 4u8;
                        if equal(a408, a409) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a410, a411)?
                };
                let a423 = {
                    let a420 = {
                        let a414 = {
                            let a412 = v3;
                            let a413 = 2u8;
                            fixed_u8::bit_and(a412, a413)
                        };
                        let a415 = 2u8;
                        if equal(a414, a415) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a421 = {
                        let a418 = {
                            let a416 = v3;
                            let a417 = 1u8;
                            fixed_u8::bit_and(a416, a417)
                        };
                        let a419 = 1u8;
                        if equal(a418, a419) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a420, a421)?
                };
                nat_add(a422, a423)?
            };
            nat_add(a424, a425)
        }
    }
}

pub fn f65(v0: Adt7, v1: u64, v2: Bytes) -> Adt7 {
    Adt7::C0(match v0.clone() {
        Adt7::C0(h426, _, _, _) => {
            h426
        }
    }, match v0 {
        Adt7::C0(_, h427, _, _) => {
            h427
        }
    }, false, Some(f28(v1, v2)))
}

pub fn f66(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h428, _) = f38(Fn4::F86(v1, v0), {
        let a429 = v1;
        let a430 = v2;
        nat_sub(a429, a430)
    }, v2)?;
    Ok(h428)
}

pub fn f67(v0: Adt7, v1: u64, v2: Bytes) -> Adt7 {
    Adt7::C0(v1, List::cons(v2, match v0 {
        Adt7::C0(_, h431, _, _) => {
            h431
        }
    }), false, None::<Adt1>)
}

pub fn f68(v0: List<Bytes>) -> Option<List<Bytes>> {
    let m432 = v0.clone();
    match m432.uncons() {
        None => {
            None::<List<Bytes>>
        }
        Some((_, v2)) => {
            let m433 = v2;
            match m433.uncons() {
                None => {
                    None::<List<Bytes>>
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f87(Fn8::F88, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m435 = {
                        let (h434, _) = v5;
                        h434
                    };
                    match m435 {
                        None => {
                            Some(f37({
                                let (_, h437) = v5;
                                h437
                            }))
                        }
                        Some(v6) => {
                            Some(f37(List::cons(v6, {
                                let (_, h436) = v5;
                                h436
                            })))
                        }
                    }
                }
            }
        }
    }
}

pub fn f69(v0: Bytes, v1: u64) -> R<bool> {
    let a438 = 0u64;
    let a439 = f16(v0.clone(), v1)?;
    if nat_lt(a438, a439) {
        Ok(true)
    } else {
        Ok(f89(v0, v1))
    }
}

pub fn f70(v0: Adt3) -> u64 {
    let m440 = v0;
    match m440 {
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

pub fn f71(v0: Adt3) -> Bytes {
    let m441 = v0;
    match m441 {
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

pub fn f72(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a442 = f90(v0.clone(), 0u64)?;
        let a443 = 45u64;
        if nat_eq(a442, a443) {
            1u64
        } else {
            0u64
        }
    };
    let a445 = v1;
    let a446 = {
        let a444 = v0.clone();
        length_bytes(a444)
    };
    if nat_lt(a445, a446) {
        let a448 = f91(v0.clone(), v1)?;
        let a449 = {
            let a447 = v0;
            length_bytes(a447)
        };
        Ok(nat_eq(a448, a449))
    } else {
        Ok(false)
    }
}

pub fn f73(v0: Bytes) -> R<Option<Adt0>> {
    let v1: bool = {
        let a450 = f90(v0.clone(), 0u64)?;
        let a451 = 45u64;
        nat_eq(a450, a451)
    };
    let v2: u64 = if v1 {
        1u64
    } else {
        0u64
    };
    let v3: u64 = f92(v0.clone(), v2)?;
    let v4: Bytes = f31(v0.clone(), v3, {
        let a453 = {
            let a452 = v0;
            length_bytes(a452)
        };
        let a454 = v3;
        nat_sub(a453, a454)
    });
    let a456 = {
        let a455 = v4.clone();
        length_bytes(a455)
    };
    let a457 = 0u64;
    if nat_eq(a456, a457) {
        Ok(Some(Adt0::C1(false, 0u64)))
    } else {
        let a459 = 19u64;
        let a460 = {
            let a458 = v4.clone();
            length_bytes(a458)
        };
        if nat_lt(a459, a460) {
            Ok(None::<Adt0>)
        } else {
            let m461 = f93(v4)?;
            match m461 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v5) => {
                    if f94(v1, v5) {
                        Ok(Some(Adt0::C1(v1, v5)))
                    } else {
                        Ok(None::<Adt0>)
                    }
                }
            }
        }
    }
}

pub fn f74(v0: Bytes) -> R<bool> {
    let a463 = {
        let a462 = v0.clone();
        length_bytes(a462)
    };
    let a464 = 0u64;
    if nat_eq(a463, a464) {
        Ok(false)
    } else {
        if f95(f90(v0.clone(), 0u64)?) {
            let a466 = f96(v0.clone(), 1u64)?;
            let a467 = {
                let a465 = v0.clone();
                length_bytes(a465)
            };
            if nat_eq(a466, a467) {
                let a468 = f97(v0);
                Ok(bool_not(a468))
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

pub fn f75(v0: Adt3) -> R<Bytes> {
    let m469 = v0;
    match m469 {
        Adt3::C0 => {
            Ok(f9(Str::lit("`{`")))
        }
        Adt3::C1 => {
            Ok(f9(Str::lit("`}`")))
        }
        Adt3::C2 => {
            Ok(f9(Str::lit("`[`")))
        }
        Adt3::C3 => {
            Ok(f9(Str::lit("`]`")))
        }
        Adt3::C4 => {
            Ok(f9(Str::lit("`(`")))
        }
        Adt3::C5 => {
            Ok(f9(Str::lit("`)`")))
        }
        Adt3::C6 => {
            Ok(f9(Str::lit("`,`")))
        }
        Adt3::C7 => {
            Ok(f9(Str::lit("`:`")))
        }
        Adt3::C8 => {
            Ok(f9(Str::lit("`:=`")))
        }
        Adt3::C9 => {
            Ok(f9(Str::lit("`::`")))
        }
        Adt3::C10 => {
            Ok(f9(Str::lit("`;`")))
        }
        Adt3::C11(v1) => {
            Ok(f57(f9(Str::lit("the string ")), f98(v1)?))
        }
        Adt3::C12(v2) => {
            Ok(f57(f57(f9(Str::lit("`")), v2), f9(Str::lit("`"))))
        }
    }
}

pub fn f76(v0: List<Adt0>) -> Adt0 {
    f99(Fn9::F100, Adt0::C5, v0)
}

pub fn f77(v0: List<(Bytes, Adt0)>) -> Adt0 {
    f101(Fn10::F102, Adt0::C5, f103(v0))
}

pub fn f78(v0: List<(Bytes, Adt0)>) -> R<List<(Bytes, Adt0)>> {
    let v1: List<List<(Bytes, Adt0)>> = f104(f105(Fn11::F106, List::<List<(Bytes, Adt0)>>::nil(), v0.clone()));
    let m474 = {
        let (h470, _) = f107(Fn12::F108, {
            let a472 = {
                let a471 = v0;
                length_list(a471)
            };
            let a473 = 1u64;
            nat_add(a472, a473)?
        }, v1)?;
        h470
    };
    match m474.uncons() {
        None => {
            Ok(List::<(Bytes, Adt0)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f79(v0: Fn7, p478: bool, p479: List<(Bytes, Adt0)>) -> bool {
    let m477 = (p478, p479);
    {
        let mut m477 = m477;
        loop {
            let step = {
                let (v1, v2) = m477;
                let m475 = v2;
                match m475.uncons() {
                    None => {
                        Err::<(bool, List<(Bytes, Adt0)>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<(Bytes, Adt0)>), bool>(({
                            let c476: Fn7 = v0.clone();
                            c476.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m477 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f80(v0: Bytes, v1: bool, v2: (Bytes, Adt0)) -> bool {
    if v1 {
        true
    } else {
        let a481 = {
            let (h480, _) = v2;
            h480
        };
        let a482 = v0;
        equal(a481, a482)
    }
}

pub fn f81(v0: u64) -> Bytes {
    f31(Bytes::lit(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xff]), v0, 1u64)
}

pub fn f82(v0: Bytes, v1: Adt7) -> R<Adt7> {
    let v2: u64 = match v1.clone() {
        Adt7::C0(h483, _, _, _) => {
            h483
        }
    };
    let m486 = f109(v0, {
        let a484 = v2;
        let a485 = 2u64;
        nat_add(a484, a485)?
    })?;
    match m486 {
        None => {
            Ok(f65(v1, v2, f29(Str::lit("a `\\u` escape takes four hexadecimal digits"))))
        }
        Some(v3) => {
            let a487 = 55296u64;
            let a488 = v3;
            if nat_le(a487, a488) {
                let a489 = v3;
                let a490 = 57343u64;
                if nat_le(a489, a490) {
                    Ok(f65(v1, v2, f84(f84(f29(Str::lit("`\\u")), f110(v3)), f29(Str::lit("` is not a Unicode scalar value")))))
                } else {
                    Ok(f67(v1, {
                        let a491 = v2;
                        let a492 = 6u64;
                        nat_add(a491, a492)?
                    }, f111(v3)?))
                }
            } else {
                Ok(f67(v1, {
                    let a493 = v2;
                    let a494 = 6u64;
                    nat_add(a493, a494)?
                }, f111(v3)?))
            }
        }
    }
}

pub fn f83(v0: Bytes, v1: Adt7) -> R<Adt7> {
    let v2: u64 = match v1.clone() {
        Adt7::C0(h495, _, _, _) => {
            h495
        }
    };
    let m498 = f109(v0.clone(), {
        let a496 = v2;
        let a497 = 2u64;
        nat_add(a496, a497)?
    })?;
    match m498 {
        None => {
            Ok(f65(v1, v2, f29(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
        }
        Some(v3) => {
            let m501 = f109(v0, {
                let a499 = v2;
                let a500 = 6u64;
                nat_add(a499, a500)?
            })?;
            match m501 {
                None => {
                    Ok(f65(v1, v2, f29(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
                }
                Some(v4) => {
                    let v5: u64 = {
                        let a504 = {
                            let a502 = v3;
                            let a503 = 65536u64;
                            nat_mul(a502, a503)?
                        };
                        let a505 = v4;
                        nat_add(a504, a505)?
                    };
                    let a506 = v5;
                    let a507 = 55296u64;
                    if nat_lt(a506, a507) {
                        Ok(f67(v1, {
                            let a508 = v2;
                            let a509 = 10u64;
                            nat_add(a508, a509)?
                        }, f111(v5)?))
                    } else {
                        let a510 = v5;
                        let a511 = 57344u64;
                        if nat_lt(a510, a511) {
                            Ok(f65(v1, v2, f112(v5)))
                        } else {
                            let a512 = v5;
                            let a513 = 1114112u64;
                            if nat_lt(a512, a513) {
                                Ok(f67(v1, {
                                    let a514 = v2;
                                    let a515 = 10u64;
                                    nat_add(a514, a515)?
                                }, f111(v5)?))
                            } else {
                                Ok(f65(v1, v2, f112(v5)))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f84(v0: Bytes, v1: Bytes) -> Bytes {
    let a516 = v0;
    let a517 = v1;
    append_bytes(a516, a517)
}

pub fn f85(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f64(v0, v1)?;
    let a518 = v2;
    let a519 = 128u64;
    if nat_lt(a518, a519) {
        Ok(1u64)
    } else {
        let a520 = v2;
        let a521 = 224u64;
        if nat_lt(a520, a521) {
            Ok(2u64)
        } else {
            let a522 = v2;
            let a523 = 240u64;
            if nat_lt(a522, a523) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f86(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f113(v1, v0, v2)
}

pub fn f87(v0: Fn8, p527: (Option<Bytes>, List<Bytes>), p528: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m526 = (p527, p528);
    {
        let mut m526 = m526;
        loop {
            let step = {
                let (v1, v2) = m526;
                let m524 = v2;
                match m524.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c525: Fn8 = v0.clone();
                            c525.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m526 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f88(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f114(v0, v1)
}

pub fn f89(v0: Bytes, v1: u64) -> bool {
    if f17(v0.clone(), v1, 123u8) {
        true
    } else {
        if f17(v0.clone(), v1, 125u8) {
            true
        } else {
            if f17(v0.clone(), v1, 91u8) {
                true
            } else {
                if f17(v0.clone(), v1, 93u8) {
                    true
                } else {
                    if f17(v0.clone(), v1, 40u8) {
                        true
                    } else {
                        if f17(v0.clone(), v1, 41u8) {
                            true
                        } else {
                            if f17(v0.clone(), v1, 44u8) {
                                true
                            } else {
                                if f17(v0.clone(), v1, 58u8) {
                                    true
                                } else {
                                    if f17(v0.clone(), v1, 59u8) {
                                        true
                                    } else {
                                        f17(v0, v1, 34u8)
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

pub fn f90(v0: Bytes, v1: u64) -> R<u64> {
    let m529 = f25(v0, v1);
    match m529 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a574 = {
                let a550 = {
                    let a538 = {
                        let a532 = {
                            let a530 = v3;
                            let a531 = 128u8;
                            fixed_u8::bit_and(a530, a531)
                        };
                        let a533 = 128u8;
                        if equal(a532, a533) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a539 = {
                        let a536 = {
                            let a534 = v3;
                            let a535 = 64u8;
                            fixed_u8::bit_and(a534, a535)
                        };
                        let a537 = 64u8;
                        if equal(a536, a537) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a538, a539)?
                };
                let a551 = {
                    let a548 = {
                        let a542 = {
                            let a540 = v3;
                            let a541 = 32u8;
                            fixed_u8::bit_and(a540, a541)
                        };
                        let a543 = 32u8;
                        if equal(a542, a543) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a549 = {
                        let a546 = {
                            let a544 = v3;
                            let a545 = 16u8;
                            fixed_u8::bit_and(a544, a545)
                        };
                        let a547 = 16u8;
                        if equal(a546, a547) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a548, a549)?
                };
                nat_add(a550, a551)?
            };
            let a575 = {
                let a572 = {
                    let a560 = {
                        let a554 = {
                            let a552 = v3;
                            let a553 = 8u8;
                            fixed_u8::bit_and(a552, a553)
                        };
                        let a555 = 8u8;
                        if equal(a554, a555) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a561 = {
                        let a558 = {
                            let a556 = v3;
                            let a557 = 4u8;
                            fixed_u8::bit_and(a556, a557)
                        };
                        let a559 = 4u8;
                        if equal(a558, a559) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a560, a561)?
                };
                let a573 = {
                    let a570 = {
                        let a564 = {
                            let a562 = v3;
                            let a563 = 2u8;
                            fixed_u8::bit_and(a562, a563)
                        };
                        let a565 = 2u8;
                        if equal(a564, a565) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a571 = {
                        let a568 = {
                            let a566 = v3;
                            let a567 = 1u8;
                            fixed_u8::bit_and(a566, a567)
                        };
                        let a569 = 1u8;
                        if equal(a568, a569) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a570, a571)?
                };
                nat_add(a572, a573)?
            };
            nat_add(a574, a575)
        }
    }
}

pub fn f91(v0: Bytes, v1: u64) -> R<u64> {
    let (h576, _) = f38(Fn4::F115(v0.clone()), {
        let a578 = {
            let a577 = v0;
            length_bytes(a577)
        };
        let a579 = 1u64;
        nat_add(a578, a579)?
    }, v1)?;
    Ok(h576)
}

pub fn f92(v0: Bytes, v1: u64) -> R<u64> {
    let (h580, _) = f38(Fn4::F116(v0.clone()), {
        let a582 = {
            let a581 = v0;
            length_bytes(a581)
        };
        let a583 = 1u64;
        nat_add(a582, a583)?
    }, v1)?;
    Ok(h580)
}

pub fn f93(v0: Bytes) -> R<Option<u64>> {
    if f117(v0.clone())? {
        Ok(Some({
            let (_, h584) = {
                let (h585, _) = f118(Fn13::F119(v0.clone()), {
                    let a586 = v0;
                    length_bytes(a586)
                }, (0u64, 0u64))?;
                h585
            };
            h584
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f94(v0: bool, v1: u64) -> bool {
    if v0 {
        let a587 = 0u64;
        let a588 = v1;
        if nat_lt(a587, a588) {
            let a589 = v1;
            let a590 = 9223372036854775808u64;
            nat_le(a589, a590)
        } else {
            false
        }
    } else {
        let a591 = v1;
        let a592 = 9223372036854775807u64;
        nat_le(a591, a592)
    }
}

pub fn f95(v0: u64) -> bool {
    let a593 = 64u64;
    let a594 = v0;
    if if nat_lt(a593, a594) {
        let a595 = v0;
        let a596 = 91u64;
        nat_lt(a595, a596)
    } else {
        false
    } {
        true
    } else {
        let a597 = 96u64;
        let a598 = v0;
        if if nat_lt(a597, a598) {
            let a599 = v0;
            let a600 = 123u64;
            nat_lt(a599, a600)
        } else {
            false
        } {
            true
        } else {
            let a601 = v0;
            let a602 = 95u64;
            nat_eq(a601, a602)
        }
    }
}

pub fn f96(v0: Bytes, v1: u64) -> R<u64> {
    let (h603, _) = f38(Fn4::F120(v0.clone()), {
        let a605 = {
            let a604 = v0;
            length_bytes(a604)
        };
        let a606 = 1u64;
        nat_add(a605, a606)?
    }, v1)?;
    Ok(h603)
}

pub fn f97(v0: Bytes) -> bool {
    let a607 = v0.clone();
    let a608 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a607, a608) {
        true
    } else {
        let a609 = v0;
        let a610 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        equal(a609, a610)
    }
}

pub fn f98(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a611 = v0.clone();
        length_bytes(a611)
    };
    let v2: Adt8 = {
        let (h612, _) = f121(Fn14::F122(v1, v0), {
            let a613 = v1;
            let a614 = 1u64;
            nat_add(a613, a614)?
        }, Adt8::C0(0u64, List::<Bytes>::nil()))?;
        h612
    };
    Ok(f84(f84(f29(Str::lit("\"")), f27(match v2 {
        Adt8::C0(_, h615) => {
            h615
        }
    })), f29(Str::lit("\""))))
}

pub fn f99(v0: Fn9, p619: Adt0, p620: List<Adt0>) -> Adt0 {
    let m618 = (p619, p620);
    {
        let mut m618 = m618;
        loop {
            let step = {
                let (v1, v2) = m618;
                let m616 = v2;
                match m616.uncons() {
                    None => {
                        Err::<(Adt0, List<Adt0>), Adt0>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt0, List<Adt0>), Adt0>(({
                            let c617: Fn9 = v0.clone();
                            c617.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m618 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f100(v0: Adt0, v1: Adt0) -> Adt0 {
    Adt0::C6(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f101(v0: Fn10, p624: Adt0, p625: List<(Bytes, Adt0)>) -> Adt0 {
    let m623 = (p624, p625);
    {
        let mut m623 = m623;
        loop {
            let step = {
                let (v1, v2) = m623;
                let m621 = v2;
                match m621.uncons() {
                    None => {
                        Err::<(Adt0, List<(Bytes, Adt0)>), Adt0>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt0, List<(Bytes, Adt0)>), Adt0>(({
                            let c622: Fn10 = v0.clone();
                            c622.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m623 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f102(v0: Adt0, v1: (Bytes, Adt0)) -> Adt0 {
    Adt0::C7({
        let (h626, _) = v1;
        h626
    }, std::rc::Rc::new({
        let (_, h627) = v1;
        h627
    }), std::rc::Rc::new(v0))
}

pub fn f103(v0: List<(Bytes, Adt0)>) -> List<(Bytes, Adt0)> {
    f123(Fn15::F124, List::<(Bytes, Adt0)>::nil(), v0)
}

pub fn f104(v0: List<List<(Bytes, Adt0)>>) -> List<List<(Bytes, Adt0)>> {
    f125(Fn16::F126, List::<List<(Bytes, Adt0)>>::nil(), v0)
}

pub fn f105(v0: Fn11, p631: List<List<(Bytes, Adt0)>>, p632: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
    let m630 = (p631, p632);
    {
        let mut m630 = m630;
        loop {
            let step = {
                let (v1, v2) = m630;
                let m628 = v2;
                match m628.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt0)>>, List<(Bytes, Adt0)>), List<List<(Bytes, Adt0)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt0)>>, List<(Bytes, Adt0)>), List<List<(Bytes, Adt0)>>>(({
                            let c629: Fn11 = v0.clone();
                            c629.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m630 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f106(v0: List<List<(Bytes, Adt0)>>, v1: (Bytes, Adt0)) -> List<List<(Bytes, Adt0)>> {
    List::cons(List::cons(v1, List::<(Bytes, Adt0)>::nil()), v0)
}

pub fn f107(v0: Fn12, p637: u64, p638: List<List<(Bytes, Adt0)>>) -> R<(List<List<(Bytes, Adt0)>>, bool)> {
    let m636 = (p637, p638);
    {
        let mut m636 = m636;
        loop {
            let step = {
                let (v1, v2) = m636;
                let m633 = v1;
                if m633 == 0 {
                    Err::<(u64, List<List<(Bytes, Adt0)>>), R<(List<List<(Bytes, Adt0)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m633 - 1;
                    let m635 = {
                        let c634: Fn12 = v0.clone();
                        c634.apply(v2.clone())?
                    };
                    match m635 {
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
                Ok(next) => { m636 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f108(v0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
    f127(v0)
}

pub fn f109(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m639 = f128(v0.clone(), v1)?;
    match m639 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let m642 = f128(v0.clone(), {
                let a640 = v1;
                let a641 = 1u64;
                nat_add(a640, a641)?
            })?;
            match m642 {
                None => {
                    Ok(None::<u64>)
                }
                Some(v3) => {
                    let m645 = f128(v0.clone(), {
                        let a643 = v1;
                        let a644 = 2u64;
                        nat_add(a643, a644)?
                    })?;
                    match m645 {
                        None => {
                            Ok(None::<u64>)
                        }
                        Some(v4) => {
                            let m648 = f128(v0, {
                                let a646 = v1;
                                let a647 = 3u64;
                                nat_add(a646, a647)?
                            })?;
                            match m648 {
                                None => {
                                    Ok(None::<u64>)
                                }
                                Some(v5) => {
                                    Ok(Some({
                                        let a659 = {
                                            let a657 = {
                                                let a655 = {
                                                    let a653 = {
                                                        let a651 = {
                                                            let a649 = v2;
                                                            let a650 = 16u64;
                                                            nat_mul(a649, a650)?
                                                        };
                                                        let a652 = v3;
                                                        nat_add(a651, a652)?
                                                    };
                                                    let a654 = 16u64;
                                                    nat_mul(a653, a654)?
                                                };
                                                let a656 = v4;
                                                nat_add(a655, a656)?
                                            };
                                            let a658 = 16u64;
                                            nat_mul(a657, a658)?
                                        };
                                        let a660 = v5;
                                        nat_add(a659, a660)?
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

pub fn f110(v0: u64) -> Bytes {
    f84(f84(f129(v0, 4096u64), f129(v0, 256u64)), f84(f129(v0, 16u64), f130(v0)))
}

pub fn f111(v0: u64) -> R<Bytes> {
    let a661 = v0;
    let a662 = 128u64;
    if nat_lt(a661, a662) {
        Ok(f81(v0))
    } else {
        let a663 = v0;
        let a664 = 2048u64;
        if nat_lt(a663, a664) {
            Ok(f84(f81({
                let a668 = 192u64;
                let a669 = {
                    let a665 = v0;
                    let a666 = 64u64;
                    let a667 = 0u64;
                    nat_quot(a665, a666, a667)
                };
                nat_add(a668, a669)?
            }), f81({
                let a673 = 128u64;
                let a674 = {
                    let a670 = v0;
                    let a671 = 64u64;
                    let a672 = 0u64;
                    nat_rem(a670, a671, a672)
                };
                nat_add(a673, a674)?
            })))
        } else {
            let a675 = v0;
            let a676 = 65536u64;
            if nat_lt(a675, a676) {
                Ok(f84(f81({
                    let a680 = 224u64;
                    let a681 = {
                        let a677 = v0;
                        let a678 = 4096u64;
                        let a679 = 0u64;
                        nat_quot(a677, a678, a679)
                    };
                    nat_add(a680, a681)?
                }), f84(f81({
                    let a688 = 128u64;
                    let a689 = {
                        let a685 = {
                            let a682 = v0;
                            let a683 = 64u64;
                            let a684 = 0u64;
                            nat_quot(a682, a683, a684)
                        };
                        let a686 = 64u64;
                        let a687 = 0u64;
                        nat_rem(a685, a686, a687)
                    };
                    nat_add(a688, a689)?
                }), f81({
                    let a693 = 128u64;
                    let a694 = {
                        let a690 = v0;
                        let a691 = 64u64;
                        let a692 = 0u64;
                        nat_rem(a690, a691, a692)
                    };
                    nat_add(a693, a694)?
                }))))
            } else {
                Ok(f84(f81({
                    let a698 = 240u64;
                    let a699 = {
                        let a695 = v0;
                        let a696 = 262144u64;
                        let a697 = 0u64;
                        nat_quot(a695, a696, a697)
                    };
                    nat_add(a698, a699)?
                }), f84(f81({
                    let a706 = 128u64;
                    let a707 = {
                        let a703 = {
                            let a700 = v0;
                            let a701 = 4096u64;
                            let a702 = 0u64;
                            nat_quot(a700, a701, a702)
                        };
                        let a704 = 64u64;
                        let a705 = 0u64;
                        nat_rem(a703, a704, a705)
                    };
                    nat_add(a706, a707)?
                }), f84(f81({
                    let a714 = 128u64;
                    let a715 = {
                        let a711 = {
                            let a708 = v0;
                            let a709 = 64u64;
                            let a710 = 0u64;
                            nat_quot(a708, a709, a710)
                        };
                        let a712 = 64u64;
                        let a713 = 0u64;
                        nat_rem(a711, a712, a713)
                    };
                    nat_add(a714, a715)?
                }), f81({
                    let a719 = 128u64;
                    let a720 = {
                        let a716 = v0;
                        let a717 = 64u64;
                        let a718 = 0u64;
                        nat_rem(a716, a717, a718)
                    };
                    nat_add(a719, a720)?
                })))))
            }
        }
    }
}

pub fn f112(v0: u64) -> Bytes {
    f84(f84(f29(Str::lit("`\\U")), f84(f110({
        let a721 = v0;
        let a722 = 65536u64;
        let a723 = 0u64;
        nat_quot(a721, a722, a723)
    }), f110(v0))), f29(Str::lit("` is not a Unicode scalar value")))
}

pub fn f113(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a724 = v2;
    let a725 = v1;
    if nat_lt(a724, a725) {
        let v3: u64 = f64(v0, v2)?;
        let a726 = v3;
        let a727 = 32u64;
        if nat_lt(a726, a727) {
            Ok(None::<u64>)
        } else {
            let a728 = v3;
            let a729 = 34u64;
            if nat_eq(a728, a729) {
                Ok(None::<u64>)
            } else {
                let a730 = v3;
                let a731 = 92u64;
                if nat_eq(a730, a731) {
                    Ok(None::<u64>)
                } else {
                    Ok(Some({
                        let a732 = v2;
                        let a733 = 1u64;
                        nat_add(a732, a733)?
                    }))
                }
            }
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f114(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m735 = {
        let (h734, _) = v0;
        h734
    };
    match m735 {
        None => {
            (Some(v1), {
                let (_, h736) = v0;
                h736
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a737 = v2;
                let a738 = v1;
                append_bytes(a737, a738)
            }, {
                let (_, h739) = v0;
                h739
            }))
        }
    }
}

pub fn f115(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f131(v0, v1)
}

pub fn f116(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f132(v0, v1)
}

pub fn f117(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a740 = v0.clone();
        length_bytes(a740)
    };
    let a741 = 0u64;
    let a742 = v1;
    if nat_lt(a741, a742) {
        let a743 = f133(v0.clone())?;
        let a744 = v1;
        if nat_eq(a743, a744) {
            let a745 = 1u64;
            let a746 = v1;
            if nat_lt(a745, a746) {
                let m749 = {
                    let a747 = v0;
                    let a748 = 0u64;
                    index_bytes(a747, a748)
                };
                match m749 {
                    None => {
                        Ok(false)
                    }
                    Some(v2) => {
                        let a750 = v2;
                        let a751 = 48u8;
                        Ok(!equal(a750, a751))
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

pub fn f118(v0: Fn13, p756: u64, p757: (u64, u64)) -> R<((u64, u64), bool)> {
    let m755 = (p756, p757);
    {
        let mut m755 = m755;
        loop {
            let step = {
                let (v1, v2) = m755;
                let m752 = v1;
                if m752 == 0 {
                    Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m752 - 1;
                    let m754 = {
                        let c753: Fn13 = v0.clone();
                        c753.apply(v2)?
                    };
                    match m754 {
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
                Ok(next) => { m755 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f119(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    f134(v0, v1)
}

pub fn f120(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f135(v0, v1)
}

pub fn f121(v0: Fn14, p762: u64, p763: Adt8) -> R<(Adt8, bool)> {
    let m761 = (p762, p763);
    {
        let mut m761 = m761;
        loop {
            let step = {
                let (v1, v2) = m761;
                let m758 = v1;
                if m758 == 0 {
                    Err::<(u64, Adt8), R<(Adt8, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m758 - 1;
                    let m760 = {
                        let c759: Fn14 = v0.clone();
                        c759.apply(v2.clone())?
                    };
                    match m760 {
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
                Ok(next) => { m761 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f122(v0: u64, v1: Bytes, v2: Adt8) -> R<Option<Adt8>> {
    f136(v1, v0, v2)
}

pub fn f123(v0: Fn15, p767: List<(Bytes, Adt0)>, p768: List<(Bytes, Adt0)>) -> List<(Bytes, Adt0)> {
    let m766 = (p767, p768);
    {
        let mut m766 = m766;
        loop {
            let step = {
                let (v1, v2) = m766;
                let m764 = v2;
                match m764.uncons() {
                    None => {
                        Err::<(List<(Bytes, Adt0)>, List<(Bytes, Adt0)>), List<(Bytes, Adt0)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Adt0)>, List<(Bytes, Adt0)>), List<(Bytes, Adt0)>>(({
                            let c765: Fn15 = v0.clone();
                            c765.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m766 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f124(v0: List<(Bytes, Adt0)>, v1: (Bytes, Adt0)) -> List<(Bytes, Adt0)> {
    List::cons(v1, v0)
}

pub fn f125(v0: Fn16, p772: List<List<(Bytes, Adt0)>>, p773: List<List<(Bytes, Adt0)>>) -> List<List<(Bytes, Adt0)>> {
    let m771 = (p772, p773);
    {
        let mut m771 = m771;
        loop {
            let step = {
                let (v1, v2) = m771;
                let m769 = v2;
                match m769.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), List<List<(Bytes, Adt0)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), List<List<(Bytes, Adt0)>>>(({
                            let c770: Fn16 = v0.clone();
                            c770.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m771 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f126(v0: List<List<(Bytes, Adt0)>>, v1: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
    List::cons(v1, v0)
}

pub fn f127(v0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
    let a775 = {
        let a774 = v0.clone();
        length_list(a774)
    };
    let a776 = 1u64;
    if nat_le(a775, a776) {
        Ok(None::<List<List<(Bytes, Adt0)>>>)
    } else {
        Ok(Some(f137(v0)?))
    }
}

pub fn f128(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m777 = f25(v0, v1);
    match m777 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            f138(v2)
        }
    }
}

pub fn f129(v0: u64, v1: u64) -> Bytes {
    f130({
        let a778 = v0;
        let a779 = v1;
        let a780 = 0u64;
        nat_quot(a778, a779, a780)
    })
}

pub fn f130(v0: u64) -> Bytes {
    f31(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a781 = v0;
        let a782 = 16u64;
        let a783 = 0u64;
        nat_rem(a781, a782, a783)
    }, 1u64)
}

pub fn f131(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let v2: u64 = f90(v0, v1)?;
    let a784 = 47u64;
    let a785 = v2;
    if nat_lt(a784, a785) {
        let a786 = v2;
        let a787 = 58u64;
        if nat_lt(a786, a787) {
            Ok(Some({
                let a788 = v1;
                let a789 = 1u64;
                nat_add(a788, a789)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f132(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let a790 = f90(v0, v1)?;
    let a791 = 48u64;
    if nat_eq(a790, a791) {
        Ok(Some({
            let a792 = v1;
            let a793 = 1u64;
            nat_add(a792, a793)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f133(v0: Bytes) -> R<u64> {
    let (h794, _) = f38(Fn4::F139(v0.clone()), {
        let a795 = v0;
        length_bytes(a795)
    }, 0u64)?;
    Ok(h794)
}

pub fn f134(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    let m799 = {
        let a797 = v0;
        let a798 = {
            let (h796, _) = v1;
            h796
        };
        index_bytes(a797, a798)
    };
    match m799 {
        None => {
            Ok(None::<(u64, u64)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a801 = {
                    let (h800, _) = v1;
                    h800
                };
                let a802 = 1u64;
                nat_add(a801, a802)?
            }, {
                let a806 = {
                    let a804 = {
                        let (_, h803) = v1;
                        h803
                    };
                    let a805 = 10u64;
                    nat_mul(a804, a805)?
                };
                let a807 = f140(v2)?;
                nat_add(a806, a807)?
            })))
        }
    }
}

pub fn f135(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f141(f90(v0, v1)?) {
        Ok(Some({
            let a808 = v1;
            let a809 = 1u64;
            nat_add(a808, a809)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f136(v0: Bytes, v1: u64, v2: Adt8) -> R<Option<Adt8>> {
    let v3: u64 = match v2.clone() {
        Adt8::C0(h810, _) => {
            h810
        }
    };
    let a811 = v3;
    let a812 = v1;
    if nat_lt(a811, a812) {
        let v4: u64 = f64(v0.clone(), v3)?;
        let a813 = v4;
        let a814 = 32u64;
        if if nat_lt(a813, a814) {
            true
        } else {
            let a815 = v4;
            let a816 = 34u64;
            if nat_eq(a815, a816) {
                true
            } else {
                let a817 = v4;
                let a818 = 92u64;
                if nat_eq(a817, a818) {
                    true
                } else {
                    let a819 = v4;
                    let a820 = 37u64;
                    if nat_eq(a819, a820) {
                        true
                    } else {
                        let a821 = v4;
                        let a822 = 127u64;
                        nat_eq(a821, a822)
                    }
                }
            }
        } {
            Ok(Some(Adt8::C0({
                let a823 = v3;
                let a824 = 1u64;
                nat_add(a823, a824)?
            }, List::cons(f142(v4), match v2 {
                Adt8::C0(_, h825) => {
                    h825
                }
            }))))
        } else {
            let a826 = v4;
            let a827 = 128u64;
            if nat_lt(a826, a827) {
                let v5: u64 = f143(v0.clone(), v1, v3)?;
                Ok(Some(Adt8::C0(v5, List::cons(f31(v0, v3, {
                    let a828 = v5;
                    let a829 = v3;
                    nat_sub(a828, a829)
                }), match v2 {
                    Adt8::C0(_, h830) => {
                        h830
                    }
                }))))
            } else {
                let v6: u64 = f85(v0.clone(), v3)?;
                let v7: u64 = f144(v0.clone(), v3)?;
                Ok(Some(Adt8::C0({
                    let a831 = v3;
                    let a832 = v6;
                    nat_add(a831, a832)?
                }, List::cons(if f145(v7)? {
                    f146(v7)
                } else {
                    f31(v0, v3, v6)
                }, match v2 {
                    Adt8::C0(_, h833) => {
                        h833
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt8>)
    }
}

pub fn f137(v0: List<List<(Bytes, Adt0)>>) -> R<List<List<(Bytes, Adt0)>>> {
    Ok(f104({
        let (_, h834) = {
            let (h835, _) = f147(Fn17::F148, {
                let a837 = {
                    let a836 = v0.clone();
                    length_list(a836)
                };
                let a838 = 1u64;
                nat_add(a837, a838)?
            }, (v0, List::<List<(Bytes, Adt0)>>::nil()))?;
            h835
        };
        h834
    }))
}

pub fn f138(v0: u8) -> R<Option<u64>> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a883 = {
            let a859 = {
                let a847 = {
                    let a841 = {
                        let a839 = v1;
                        let a840 = 128u8;
                        fixed_u8::bit_and(a839, a840)
                    };
                    let a842 = 128u8;
                    if equal(a841, a842) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a848 = {
                    let a845 = {
                        let a843 = v1;
                        let a844 = 64u8;
                        fixed_u8::bit_and(a843, a844)
                    };
                    let a846 = 64u8;
                    if equal(a845, a846) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a847, a848)?
            };
            let a860 = {
                let a857 = {
                    let a851 = {
                        let a849 = v1;
                        let a850 = 32u8;
                        fixed_u8::bit_and(a849, a850)
                    };
                    let a852 = 32u8;
                    if equal(a851, a852) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a858 = {
                    let a855 = {
                        let a853 = v1;
                        let a854 = 16u8;
                        fixed_u8::bit_and(a853, a854)
                    };
                    let a856 = 16u8;
                    if equal(a855, a856) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a857, a858)?
            };
            nat_add(a859, a860)?
        };
        let a884 = {
            let a881 = {
                let a869 = {
                    let a863 = {
                        let a861 = v1;
                        let a862 = 8u8;
                        fixed_u8::bit_and(a861, a862)
                    };
                    let a864 = 8u8;
                    if equal(a863, a864) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a870 = {
                    let a867 = {
                        let a865 = v1;
                        let a866 = 4u8;
                        fixed_u8::bit_and(a865, a866)
                    };
                    let a868 = 4u8;
                    if equal(a867, a868) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a869, a870)?
            };
            let a882 = {
                let a879 = {
                    let a873 = {
                        let a871 = v1;
                        let a872 = 2u8;
                        fixed_u8::bit_and(a871, a872)
                    };
                    let a874 = 2u8;
                    if equal(a873, a874) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a880 = {
                    let a877 = {
                        let a875 = v1;
                        let a876 = 1u8;
                        fixed_u8::bit_and(a875, a876)
                    };
                    let a878 = 1u8;
                    if equal(a877, a878) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a879, a880)?
            };
            nat_add(a881, a882)?
        };
        nat_add(a883, a884)?
    };
    let a885 = v2;
    let a886 = 48u64;
    if nat_lt(a885, a886) {
        Ok(None::<u64>)
    } else {
        let a887 = v2;
        let a888 = 57u64;
        if nat_le(a887, a888) {
            Ok(Some({
                let a889 = v2;
                let a890 = 48u64;
                nat_sub(a889, a890)
            }))
        } else {
            let a891 = v2;
            let a892 = 65u64;
            if nat_lt(a891, a892) {
                Ok(None::<u64>)
            } else {
                let a893 = v2;
                let a894 = 70u64;
                if nat_le(a893, a894) {
                    Ok(Some({
                        let a895 = v2;
                        let a896 = 55u64;
                        nat_sub(a895, a896)
                    }))
                } else {
                    let a897 = v2;
                    let a898 = 97u64;
                    if nat_lt(a897, a898) {
                        Ok(None::<u64>)
                    } else {
                        let a899 = v2;
                        let a900 = 102u64;
                        if nat_le(a899, a900) {
                            Ok(Some({
                                let a901 = v2;
                                let a902 = 87u64;
                                nat_sub(a901, a902)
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

pub fn f139(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m905 = {
        let a903 = v0;
        let a904 = v1;
        index_bytes(a903, a904)
    };
    match m905 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            if f149(v2)? {
                Ok(Some({
                    let a906 = v1;
                    let a907 = 1u64;
                    nat_add(a906, a907)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f140(v0: u8) -> R<u64> {
    let a954 = {
        let v1: u8 = v0;
        let a952 = {
            let a928 = {
                let a916 = {
                    let a910 = {
                        let a908 = v1;
                        let a909 = 128u8;
                        fixed_u8::bit_and(a908, a909)
                    };
                    let a911 = 128u8;
                    if equal(a910, a911) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a917 = {
                    let a914 = {
                        let a912 = v1;
                        let a913 = 64u8;
                        fixed_u8::bit_and(a912, a913)
                    };
                    let a915 = 64u8;
                    if equal(a914, a915) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a916, a917)?
            };
            let a929 = {
                let a926 = {
                    let a920 = {
                        let a918 = v1;
                        let a919 = 32u8;
                        fixed_u8::bit_and(a918, a919)
                    };
                    let a921 = 32u8;
                    if equal(a920, a921) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a927 = {
                    let a924 = {
                        let a922 = v1;
                        let a923 = 16u8;
                        fixed_u8::bit_and(a922, a923)
                    };
                    let a925 = 16u8;
                    if equal(a924, a925) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a926, a927)?
            };
            nat_add(a928, a929)?
        };
        let a953 = {
            let a950 = {
                let a938 = {
                    let a932 = {
                        let a930 = v1;
                        let a931 = 8u8;
                        fixed_u8::bit_and(a930, a931)
                    };
                    let a933 = 8u8;
                    if equal(a932, a933) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a939 = {
                    let a936 = {
                        let a934 = v1;
                        let a935 = 4u8;
                        fixed_u8::bit_and(a934, a935)
                    };
                    let a937 = 4u8;
                    if equal(a936, a937) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a938, a939)?
            };
            let a951 = {
                let a948 = {
                    let a942 = {
                        let a940 = v1;
                        let a941 = 2u8;
                        fixed_u8::bit_and(a940, a941)
                    };
                    let a943 = 2u8;
                    if equal(a942, a943) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a949 = {
                    let a946 = {
                        let a944 = v1;
                        let a945 = 1u8;
                        fixed_u8::bit_and(a944, a945)
                    };
                    let a947 = 1u8;
                    if equal(a946, a947) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a948, a949)?
            };
            nat_add(a950, a951)?
        };
        nat_add(a952, a953)?
    };
    let a955 = 48u64;
    Ok(nat_sub(a954, a955))
}

pub fn f141(v0: u64) -> bool {
    if f95(v0) {
        true
    } else {
        let a956 = 47u64;
        let a957 = v0;
        if if nat_lt(a956, a957) {
            let a958 = v0;
            let a959 = 58u64;
            nat_lt(a958, a959)
        } else {
            false
        } {
            true
        } else {
            let a960 = v0;
            let a961 = 46u64;
            if nat_eq(a960, a961) {
                true
            } else {
                let a962 = v0;
                let a963 = 39u64;
                if nat_eq(a962, a963) {
                    true
                } else {
                    let a964 = v0;
                    let a965 = 47u64;
                    if nat_eq(a964, a965) {
                        true
                    } else {
                        let a966 = v0;
                        let a967 = 45u64;
                        nat_eq(a966, a967)
                    }
                }
            }
        }
    }
}

pub fn f142(v0: u64) -> Bytes {
    let a968 = v0;
    let a969 = 34u64;
    if nat_eq(a968, a969) {
        f29(Str::lit("\\\""))
    } else {
        let a970 = v0;
        let a971 = 92u64;
        if nat_eq(a970, a971) {
            f29(Str::lit("\\\\"))
        } else {
            let a972 = v0;
            let a973 = 8u64;
            if nat_eq(a972, a973) {
                f29(Str::lit("\\b"))
            } else {
                let a974 = v0;
                let a975 = 12u64;
                if nat_eq(a974, a975) {
                    f29(Str::lit("\\f"))
                } else {
                    let a976 = v0;
                    let a977 = 10u64;
                    if nat_eq(a976, a977) {
                        f29(Str::lit("\\n"))
                    } else {
                        let a978 = v0;
                        let a979 = 13u64;
                        if nat_eq(a978, a979) {
                            f29(Str::lit("\\r"))
                        } else {
                            let a980 = v0;
                            let a981 = 9u64;
                            if nat_eq(a980, a981) {
                                f29(Str::lit("\\t"))
                            } else {
                                f84(f29(Str::lit("\\u00")), f150(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f143(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h982, _) = f38(Fn4::F151(v1, v0), {
        let a983 = v1;
        let a984 = v2;
        nat_sub(a983, a984)
    }, v2)?;
    Ok(h982)
}

pub fn f144(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f64(v0.clone(), v1)?;
    let v3: u64 = {
        let a987 = f64(v0.clone(), {
            let a985 = v1;
            let a986 = 1u64;
            nat_add(a985, a986)?
        })?;
        let a988 = 128u64;
        nat_sub(a987, a988)
    };
    let v4: u64 = {
        let a991 = f64(v0.clone(), {
            let a989 = v1;
            let a990 = 2u64;
            nat_add(a989, a990)?
        })?;
        let a992 = 128u64;
        nat_sub(a991, a992)
    };
    let a993 = v2;
    let a994 = 128u64;
    if nat_lt(a993, a994) {
        Ok(v2)
    } else {
        let a995 = v2;
        let a996 = 224u64;
        if nat_lt(a995, a996) {
            let a1001 = {
                let a999 = {
                    let a997 = v2;
                    let a998 = 192u64;
                    nat_sub(a997, a998)
                };
                let a1000 = 64u64;
                nat_mul(a999, a1000)?
            };
            let a1002 = v3;
            nat_add(a1001, a1002)
        } else {
            let a1003 = v2;
            let a1004 = 240u64;
            if nat_lt(a1003, a1004) {
                let a1013 = {
                    let a1007 = {
                        let a1005 = v2;
                        let a1006 = 224u64;
                        nat_sub(a1005, a1006)
                    };
                    let a1008 = 4096u64;
                    nat_mul(a1007, a1008)?
                };
                let a1014 = {
                    let a1011 = {
                        let a1009 = v3;
                        let a1010 = 64u64;
                        nat_mul(a1009, a1010)?
                    };
                    let a1012 = v4;
                    nat_add(a1011, a1012)?
                };
                nat_add(a1013, a1014)
            } else {
                let a1031 = {
                    let a1017 = {
                        let a1015 = v2;
                        let a1016 = 240u64;
                        nat_sub(a1015, a1016)
                    };
                    let a1018 = 262144u64;
                    nat_mul(a1017, a1018)?
                };
                let a1032 = {
                    let a1029 = {
                        let a1019 = v3;
                        let a1020 = 4096u64;
                        nat_mul(a1019, a1020)?
                    };
                    let a1030 = {
                        let a1027 = {
                            let a1021 = v4;
                            let a1022 = 64u64;
                            nat_mul(a1021, a1022)?
                        };
                        let a1028 = {
                            let a1025 = f64(v0, {
                                let a1023 = v1;
                                let a1024 = 3u64;
                                nat_add(a1023, a1024)?
                            })?;
                            let a1026 = 128u64;
                            nat_sub(a1025, a1026)
                        };
                        nat_add(a1027, a1028)?
                    };
                    nat_add(a1029, a1030)?
                };
                nat_add(a1031, a1032)
            }
        }
    }
}

pub fn f145(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a1034 = {
            let a1033 = f152();
            length_bytes(a1033)
        };
        let a1035 = 6u64;
        let a1036 = 0u64;
        nat_quot(a1034, a1035, a1036)
    };
    let v2: u64 = {
        let m1039 = {
            let (h1038, _) = f153(Fn18::F154(v0), 32u64, Adt9::C0(0u64, v1))?;
            h1038
        };
        match m1039 {
            Adt9::C0(h1037, _) => {
                h1037
            }
        }
    };
    let a1040 = v2;
    let a1041 = v1;
    if nat_lt(a1040, a1041) {
        let a1042 = f155(v2, 0u64)?;
        let a1043 = v0;
        Ok(nat_le(a1042, a1043))
    } else {
        Ok(false)
    }
}

pub fn f146(v0: u64) -> Bytes {
    let a1044 = v0;
    let a1045 = 65536u64;
    if nat_lt(a1044, a1045) {
        f84(f29(Str::lit("\\u")), f110(v0))
    } else {
        f84(f29(Str::lit("\\U")), f84(f110({
            let a1046 = v0;
            let a1047 = 65536u64;
            let a1048 = 0u64;
            nat_quot(a1046, a1047, a1048)
        }), f110(v0)))
    }
}

pub fn f147(v0: Fn17, p1053: u64, p1054: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)> {
    let m1052 = (p1053, p1054);
    {
        let mut m1052 = m1052;
        loop {
            let step = {
                let (v1, v2) = m1052;
                let m1049 = v1;
                if m1049 == 0 {
                    Err::<(u64, (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)), R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1049 - 1;
                    let m1051 = {
                        let c1050: Fn17 = v0.clone();
                        c1050.apply(v2.clone())?
                    };
                    match m1051 {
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
                Ok(next) => { m1052 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f148(v0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
    f156(v0)
}

pub fn f149(v0: u8) -> R<bool> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a1099 = {
            let a1075 = {
                let a1063 = {
                    let a1057 = {
                        let a1055 = v1;
                        let a1056 = 128u8;
                        fixed_u8::bit_and(a1055, a1056)
                    };
                    let a1058 = 128u8;
                    if equal(a1057, a1058) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a1064 = {
                    let a1061 = {
                        let a1059 = v1;
                        let a1060 = 64u8;
                        fixed_u8::bit_and(a1059, a1060)
                    };
                    let a1062 = 64u8;
                    if equal(a1061, a1062) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1063, a1064)?
            };
            let a1076 = {
                let a1073 = {
                    let a1067 = {
                        let a1065 = v1;
                        let a1066 = 32u8;
                        fixed_u8::bit_and(a1065, a1066)
                    };
                    let a1068 = 32u8;
                    if equal(a1067, a1068) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a1074 = {
                    let a1071 = {
                        let a1069 = v1;
                        let a1070 = 16u8;
                        fixed_u8::bit_and(a1069, a1070)
                    };
                    let a1072 = 16u8;
                    if equal(a1071, a1072) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1073, a1074)?
            };
            nat_add(a1075, a1076)?
        };
        let a1100 = {
            let a1097 = {
                let a1085 = {
                    let a1079 = {
                        let a1077 = v1;
                        let a1078 = 8u8;
                        fixed_u8::bit_and(a1077, a1078)
                    };
                    let a1080 = 8u8;
                    if equal(a1079, a1080) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a1086 = {
                    let a1083 = {
                        let a1081 = v1;
                        let a1082 = 4u8;
                        fixed_u8::bit_and(a1081, a1082)
                    };
                    let a1084 = 4u8;
                    if equal(a1083, a1084) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1085, a1086)?
            };
            let a1098 = {
                let a1095 = {
                    let a1089 = {
                        let a1087 = v1;
                        let a1088 = 2u8;
                        fixed_u8::bit_and(a1087, a1088)
                    };
                    let a1090 = 2u8;
                    if equal(a1089, a1090) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a1096 = {
                    let a1093 = {
                        let a1091 = v1;
                        let a1092 = 1u8;
                        fixed_u8::bit_and(a1091, a1092)
                    };
                    let a1094 = 1u8;
                    if equal(a1093, a1094) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1095, a1096)?
            };
            nat_add(a1097, a1098)?
        };
        nat_add(a1099, a1100)?
    };
    let a1101 = 48u64;
    let a1102 = v2;
    if nat_le(a1101, a1102) {
        let a1103 = v2;
        let a1104 = 57u64;
        Ok(nat_le(a1103, a1104))
    } else {
        Ok(false)
    }
}

pub fn f150(v0: u64) -> Bytes {
    f84(f129(v0, 16u64), f130(v0))
}

pub fn f151(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f157(v1, v0, v2)
}

pub fn f152() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f153(v0: Fn18, p1109: u64, p1110: Adt9) -> R<(Adt9, bool)> {
    let m1108 = (p1109, p1110);
    {
        let mut m1108 = m1108;
        loop {
            let step = {
                let (v1, v2) = m1108;
                let m1105 = v1;
                if m1105 == 0 {
                    Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1105 - 1;
                    let m1107 = {
                        let c1106: Fn18 = v0.clone();
                        c1106.apply(v2.clone())?
                    };
                    match m1107 {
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
                Ok(next) => { m1108 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f154(v0: u64, v1: Adt9) -> R<Option<Adt9>> {
    f158(v0, v1)
}

pub fn f155(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a1113 = {
            let a1111 = v0;
            let a1112 = 6u64;
            nat_mul(a1111, a1112)?
        };
        let a1114 = v1;
        nat_add(a1113, a1114)?
    };
    let a1125 = {
        let a1115 = f64(f152(), v2)?;
        let a1116 = 65536u64;
        nat_mul(a1115, a1116)?
    };
    let a1126 = {
        let a1123 = {
            let a1119 = f64(f152(), {
                let a1117 = v2;
                let a1118 = 1u64;
                nat_add(a1117, a1118)?
            })?;
            let a1120 = 256u64;
            nat_mul(a1119, a1120)?
        };
        let a1124 = f64(f152(), {
            let a1121 = v2;
            let a1122 = 2u64;
            nat_add(a1121, a1122)?
        })?;
        nat_add(a1123, a1124)?
    };
    nat_add(a1125, a1126)
}

pub fn f156(v0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
    let v1: List<List<(Bytes, Adt0)>> = {
        let (h1127, _) = v0;
        h1127
    };
    let v2: List<List<(Bytes, Adt0)>> = {
        let (_, h1128) = v0;
        h1128
    };
    let m1129 = v1;
    match m1129.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>)
        }
        Some((v3, v4)) => {
            let m1130 = v4;
            match m1130.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Adt0)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f159(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f157(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1131 = v2;
    let a1132 = v1;
    if nat_lt(a1131, a1132) {
        if f160(f64(v0, v2)?) {
            Ok(Some({
                let a1133 = v2;
                let a1134 = 1u64;
                nat_add(a1133, a1134)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f158(v0: u64, v1: Adt9) -> R<Option<Adt9>> {
    let v2: u64 = match v1.clone() {
        Adt9::C0(h1135, _) => {
            h1135
        }
    };
    let v3: u64 = match v1 {
        Adt9::C0(_, h1136) => {
            h1136
        }
    };
    let a1137 = v2;
    let a1138 = v3;
    if nat_lt(a1137, a1138) {
        let v4: u64 = {
            let a1141 = {
                let a1139 = v2;
                let a1140 = v3;
                nat_add(a1139, a1140)?
            };
            let a1142 = 2u64;
            let a1143 = 0u64;
            nat_quot(a1141, a1142, a1143)
        };
        let a1144 = f155(v4, 3u64)?;
        let a1145 = v0;
        if nat_lt(a1144, a1145) {
            Ok(Some(Adt9::C0({
                let a1146 = v4;
                let a1147 = 1u64;
                nat_add(a1146, a1147)?
            }, v3)))
        } else {
            Ok(Some(Adt9::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt9>)
    }
}

pub fn f159(v0: List<(Bytes, Adt0)>, v1: List<(Bytes, Adt0)>) -> R<List<(Bytes, Adt0)>> {
    let v2: u64 = {
        let a1152 = {
            let a1150 = {
                let a1148 = v0.clone();
                length_list(a1148)
            };
            let a1151 = {
                let a1149 = v1.clone();
                length_list(a1149)
            };
            nat_add(a1150, a1151)?
        };
        let a1153 = 1u64;
        nat_add(a1152, a1153)?
    };
    Ok(f103({
        let (_, h1154) = {
            let (_, h1155) = {
                let (h1156, _) = f161(Fn19::F162, v2, (v0, (v1, List::<(Bytes, Adt0)>::nil())));
                h1156
            };
            h1155
        };
        h1154
    }))
}

pub fn f160(v0: u64) -> bool {
    let a1157 = v0;
    let a1158 = 32u64;
    if nat_lt(a1157, a1158) {
        false
    } else {
        let a1159 = v0;
        let a1160 = 127u64;
        if nat_lt(a1159, a1160) {
            let a1161 = v0;
            let a1162 = 34u64;
            if nat_eq(a1161, a1162) {
                false
            } else {
                let a1163 = v0;
                let a1164 = 92u64;
                if nat_eq(a1163, a1164) {
                    false
                } else {
                    let a1167 = {
                        let a1165 = v0;
                        let a1166 = 37u64;
                        nat_eq(a1165, a1166)
                    };
                    bool_not(a1167)
                }
            }
        } else {
            false
        }
    }
}

pub fn f161(v0: Fn19, p1172: u64, p1173: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool) {
    let m1171 = (p1172, p1173);
    {
        let mut m1171 = m1171;
        loop {
            let step = {
                let (v1, v2) = m1171;
                let m1168 = v1;
                if m1168 == 0 {
                    Err::<(u64, (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))), ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool)>((v2, false))
                } else {
                    let v3 = m1168 - 1;
                    let m1170 = {
                        let c1169: Fn19 = v0.clone();
                        c1169.apply(v2.clone())
                    };
                    match m1170 {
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
                Ok(next) => { m1171 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f162(v0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
    f163(v0)
}

pub fn f163(v0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
    let v1: List<(Bytes, Adt0)> = {
        let (h1174, _) = v0.clone();
        h1174
    };
    let v2: List<(Bytes, Adt0)> = {
        let (h1175, _) = {
            let (_, h1176) = v0.clone();
            h1176
        };
        h1175
    };
    let v3: List<(Bytes, Adt0)> = {
        let (_, h1177) = {
            let (_, h1178) = v0;
            h1178
        };
        h1177
    };
    let m1179 = v1.clone();
    match m1179.uncons() {
        None => {
            let m1180 = v2;
            match m1180.uncons() {
                None => {
                    None::<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Adt0)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m1181 = v2.clone();
            match m1181.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Adt0)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f164({
                        let (h1182, _) = v8.clone();
                        h1182
                    }, {
                        let (h1183, _) = v6.clone();
                        h1183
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

pub fn f164(v0: Bytes, v1: Bytes) -> bool {
    let a1188 = {
        let a1184 = v0;
        let a1185 = v1;
        compare_bytes(a1184, a1185)
    };
    let a1189 = {
        let a1186 = Bytes::lit(&[]);
        let a1187 = Bytes::lit(&[0x01]);
        compare_bytes(a1186, a1187)
    };
    equal(a1188, a1189)
}

pub fn run(p0: Bytes) -> R<Result<Adt0, Adt1>> {
    f0(p0)
}
