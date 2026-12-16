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
    C0(u64, List<Adt6>, std::rc::Rc<Adt0>, u64, u64, std::rc::Rc<Adt7>, u64, Option<Adt1>, List<(u64, u64)>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0(u64, u64, u64, u64, Bytes, std::rc::Rc<Adt7>, Option<Adt0>, List<Adt0>, List<(Bytes, Adt0)>, std::rc::Rc<Adt0>, std::rc::Rc<Adt0>, List<(u64, u64)>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0,
    C1,
    C2,
    C3,
    C4(std::rc::Rc<Adt0>),
    C5,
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
    pub fn apply(&self, p0: Adt4) -> R<Option<Adt4>> {
        match self {
            Fn0::F8(k0, k1) => f8(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F23,
}

impl Fn1 {
    pub fn apply(&self, p0: List<Adt2>, p1: Adt2) -> List<Adt2> {
        match self {
            Fn1::F23 => f23(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F29(std::rc::Rc<Adt0>, u64, List<Adt2>),
}

impl Fn2 {
    pub fn apply(&self, p0: Adt5) -> R<Option<Adt5>> {
        match self {
            Fn2::F29(k0, k1, k2) => f29((**k0).clone(), *k1, k2.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F32,
}

impl Fn3 {
    pub fn apply(&self, p0: Adt0, p1: (Bytes, Adt0)) -> Adt0 {
        match self {
            Fn3::F32 => f32(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F36,
}

impl Fn4 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>, p1: (Bytes, Adt0)) -> List<List<(Bytes, Adt0)>> {
        match self {
            Fn4::F36 => f36(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F38,
}

impl Fn5 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
        match self {
            Fn5::F38 => f38(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F47(Bytes),
}

impl Fn6 {
    pub fn apply(&self, p0: Adt8) -> Option<Adt8> {
        match self {
            Fn6::F47(k0) => f47(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F51,
}

impl Fn7 {
    pub fn apply(&self, p0: Adt0, p1: Adt0) -> Adt0 {
        match self {
            Fn7::F51 => f51(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F54,
}

impl Fn8 {
    pub fn apply(&self, p0: List<(Bytes, Adt0)>, p1: (Bytes, Adt0)) -> List<(Bytes, Adt0)> {
        match self {
            Fn8::F54 => f54(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F56,
}

impl Fn9 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt0)>>, p1: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
        match self {
            Fn9::F56 => f56(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F69(std::rc::Rc<Adt0>),
}

impl Fn10 {
    pub fn apply(&self, p0: Adt0) -> R<Option<Adt0>> {
        match self {
            Fn10::F69(k0) => f69((**k0).clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F78(u64, Bytes),
}

impl Fn11 {
    pub fn apply(&self, p0: Adt9) -> R<Option<Adt9>> {
        match self {
            Fn11::F78(k0, k1) => f78(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F82(u64, Bytes),
    F202(u64, Bytes),
    F208(Bytes),
    F209(Bytes),
    F222(Bytes),
    F277(u64, Bytes),
    F291(Bytes),
    F298(Bytes),
}

impl Fn12 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn12::F82(k0, k1) => f82(*k0, k1.clone(), p0),
            Fn12::F202(k0, k1) => f202(*k0, k1.clone(), p0),
            Fn12::F208(k0) => f208(k0.clone(), p0),
            Fn12::F209(k0) => f209(k0.clone(), p0),
            Fn12::F222(k0) => f222(k0.clone(), p0),
            Fn12::F277(k0, k1) => f277(*k0, k1.clone(), p0),
            Fn12::F291(k0) => f291(k0.clone(), p0),
            Fn12::F298(k0) => f298(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F87(Bytes),
}

impl Fn13 {
    pub fn apply(&self, p0: Adt10) -> R<Option<Adt10>> {
        match self {
            Fn13::F87(k0) => f87(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F101,
}

impl Fn14 {
    pub fn apply(&self, p0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
        match self {
            Fn14::F101 => f101(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F104,
}

impl Fn15 {
    pub fn apply(&self, p0: List<Bytes>) -> Option<List<Bytes>> {
        match self {
            Fn15::F104 => f104(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F106,
}

impl Fn16 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> List<Bytes> {
        match self {
            Fn16::F106 => f106(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F176(Bytes),
}

impl Fn17 {
    pub fn apply(&self, p0: bool, p1: Bytes) -> bool {
        match self {
            Fn17::F176(k0) => f176(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F188(u64, List<Adt2>),
}

impl Fn18 {
    pub fn apply(&self, p0: Adt13) -> R<Option<Adt13>> {
        match self {
            Fn18::F188(k0, k1) => f188(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F190(Bytes),
}

impl Fn19 {
    pub fn apply(&self, p0: bool, p1: (Bytes, Adt0)) -> bool {
        match self {
            Fn19::F190(k0) => f190(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn20 {
    F195(u64, List<Adt2>),
    F242(u64, List<Adt2>, Bytes),
}

impl Fn20 {
    pub fn apply(&self, p0: Adt15) -> R<Option<Adt15>> {
        match self {
            Fn20::F195(k0, k1) => f195(*k0, k1.clone(), p0),
            Fn20::F242(k0, k1, k2) => f242(*k0, k1.clone(), k2.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn21 {
    F204,
}

impl Fn21 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn21::F204 => f204(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn22 {
    F212(Bytes, std::rc::Rc<Adt0>),
}

impl Fn22 {
    pub fn apply(&self, p0: Option<Adt0>, p1: Adt0) -> R<Option<Adt0>> {
        match self {
            Fn22::F212(k0, k1) => f212(k0.clone(), (**k1).clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn23 {
    F215(std::rc::Rc<Adt0>),
    F250(Bytes),
}

impl Fn23 {
    pub fn apply(&self, p0: bool, p1: Adt0) -> R<bool> {
        match self {
            Fn23::F215(k0) => f215((**k0).clone(), p0, p1),
            Fn23::F250(k0) => Ok(f250(k0.clone(), p0, p1)),
        }
    }
}

#[derive(Clone)]
pub enum Fn24 {
    F226,
}

impl Fn24 {
    pub fn apply(&self, p0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
        match self {
            Fn24::F226 => f226(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn25 {
    F238,
}

impl Fn25 {
    pub fn apply(&self, p0: Adt16) -> Option<Adt16> {
        match self {
            Fn25::F238 => f238(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn26 {
    F241(u64, Bytes),
}

impl Fn26 {
    pub fn apply(&self, p0: Adt17) -> R<Option<Adt17>> {
        match self {
            Fn26::F241(k0, k1) => f241(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn27 {
    F252,
}

impl Fn27 {
    pub fn apply(&self, p0: List<Adt0>, p1: Adt0) -> List<Adt0> {
        match self {
            Fn27::F252 => f252(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn28 {
    F280(u64),
}

impl Fn28 {
    pub fn apply(&self, p0: Adt19) -> R<Option<Adt19>> {
        match self {
            Fn28::F280(k0) => f280(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn29 {
    F294(Bytes),
}

impl Fn29 {
    pub fn apply(&self, p0: (u64, u64)) -> R<Option<(u64, u64)>> {
        match self {
            Fn29::F294(k0) => f294(k0.clone(), p0),
        }
    }
}

pub fn f0(v0: Adt0, v1: Bytes, v2: Bytes) -> R<Result<Adt0, Adt1>> {
    let m1 = f1(v1.clone())?;
    match m1 {
        Ok(v3) => {
            let m3 = f2(f3(v0, v3, {
                let a2 = v1;
                length_bytes(a2)
            })?);
            match m3 {
                Ok(v4) => {
                    Ok(Ok::<Adt0, Adt1>(f4(f5(Str::lit("spec"), f6(v2), Str::lit("declarations"), v4))?))
                }
                Err(v5) => {
                    Ok(Err::<Adt0, Adt1>(v5))
                }
            }
        }
        Err(v6) => {
            Ok(Err::<Adt0, Adt1>(v6))
        }
    }
}

pub fn f1(v0: Bytes) -> R<Result<List<Adt2>, Adt1>> {
    let v1: u64 = {
        let a4 = v0.clone();
        length_bytes(a4)
    };
    let v2: Adt4 = {
        let (h5, _) = f7(Fn0::F8(v1, v0), {
            let a6 = v1;
            let a7 = 1u64;
            nat_add(a6, a7)?
        }, Adt4::C0(0u64, List::<Adt2>::nil(), None::<Adt1>))?;
        h5
    };
    let m9 = match v2.clone() {
        Adt4::C0(_, _, h8) => {
            h8
        }
    };
    match m9 {
        None => {
            Ok(Ok::<List<Adt2>, Adt1>(f9(match v2 {
                Adt4::C0(_, h10, _) => {
                    h10
                }
            })))
        }
        Some(v3) => {
            Ok(Err::<List<Adt2>, Adt1>(v3))
        }
    }
}

pub fn f2(v0: Adt5) -> Result<Adt0, Adt1> {
    let m12 = match v0.clone() {
        Adt5::C0(_, _, _, _, _, _, _, h11, _) => {
            h11
        }
    };
    match m12 {
        None => {
            let a14 = match v0.clone() {
                Adt5::C0(_, _, _, h13, _, _, _, _, _) => {
                    h13
                }
            };
            let a15 = 9u64;
            if nat_eq(a14, a15) {
                Ok::<Adt0, Adt1>(match v0 {
                    Adt5::C0(_, _, h16, _, _, _, _, _, _) => {
                        (*h16).clone()
                    }
                })
            } else {
                Err::<Adt0, Adt1>(Adt1::C0(0u64, f10(Str::lit("the reader ran out of steps"))))
            }
        }
        Some(v1) => {
            Err::<Adt0, Adt1>(v1)
        }
    }
}

pub fn f3(v0: Adt0, v1: List<Adt2>, v2: u64) -> R<Adt5> {
    let v3: Adt7 = f11(v0.clone(), 0u64)?;
    let a18 = {
        let a17 = v1.clone();
        length_list(a17)
    };
    let a19 = 0u64;
    if nat_eq(a18, a19) {
        Ok(Adt5::C0(0u64, List::<Adt6>::nil(), std::rc::Rc::new(f12(List::<Adt0>::nil())), 9u64, 0u64, std::rc::Rc::new(v3), 1u64, None::<Adt1>, List::<(u64, u64)>::nil()))
    } else {
        f13(v1.clone(), v2, v0, f14(f15(f16(f17(0u64, 1u64), v3.clone(), None::<Adt0>, List::<(Bytes, Adt0)>::nil()), 1u64), f10(Str::lit("")), f18(v1, v2, 0u64)), v3)
    }
}

pub fn f4(v0: List<(Bytes, Adt0)>) -> R<Adt0> {
    Ok(Adt0::C4(std::rc::Rc::new(f19(f20(v0)?))))
}

pub fn f5(v0: Str, v1: Adt0, v2: Str, v3: Adt0) -> List<(Bytes, Adt0)> {
    List::cons((f10(v0), v1), List::cons((f10(v2), v3), List::<(Bytes, Adt0)>::nil()))
}

pub fn f6(v0: Bytes) -> Adt0 {
    Adt0::C2(v0)
}

pub fn f7(v0: Fn0, p24: u64, p25: Adt4) -> R<(Adt4, bool)> {
    let m23 = (p24, p25);
    {
        let mut m23 = m23;
        loop {
            let step = {
                let (v1, v2) = m23;
                let m20 = v1;
                if m20 == 0 {
                    Err::<(u64, Adt4), R<(Adt4, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m20 - 1;
                    let m22 = {
                        let c21: Fn0 = v0.clone();
                        c21.apply(v2.clone())?
                    };
                    match m22 {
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
                Ok(next) => { m23 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f8(v0: u64, v1: Bytes, v2: Adt4) -> R<Option<Adt4>> {
    f21(v1, v0, v2)
}

pub fn f9(v0: List<Adt2>) -> List<Adt2> {
    f22(Fn1::F23, List::<Adt2>::nil(), v0)
}

pub fn f10(v0: Str) -> Bytes {
    let a26 = v0;
    utf8_encode(a26)
}

pub fn f11(v0: Adt0, v1: u64) -> R<Adt7> {
    let a27 = v1;
    let a28 = 0u64;
    if nat_eq(a27, a28) {
        let m29 = f24(v0.clone(), f10(Str::lit("properties")));
        match m29 {
            None => {
                Ok(Adt7::C5)
            }
            Some(v2) => {
                let m30 = f24(v2, f10(Str::lit("declarations")));
                match m30 {
                    None => {
                        Ok(Adt7::C5)
                    }
                    Some(v3) => {
                        f25(v0, v3)
                    }
                }
            }
        }
    } else {
        let a31 = v1;
        let a32 = 1u64;
        if nat_eq(a31, a32) {
            Ok(Adt7::C0)
        } else {
            let a33 = v1;
            let a34 = 2u64;
            if nat_eq(a33, a34) {
                Ok(Adt7::C1)
            } else {
                let m35 = f26(v0, f10(Str::lit("proof")));
                match m35 {
                    None => {
                        Ok(Adt7::C5)
                    }
                    Some(v4) => {
                        Ok(Adt7::C4(std::rc::Rc::new(v4)))
                    }
                }
            }
        }
    }
}

pub fn f12(v0: List<Adt0>) -> Adt0 {
    Adt0::C3(std::rc::Rc::new(f27(v0)))
}

pub fn f13(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt6, v4: Adt7) -> R<Adt5> {
    let v5: Adt5 = Adt5::C0(0u64, List::cons(v3, List::<Adt6>::nil()), std::rc::Rc::new(Adt0::C5), 0u64, 0u64, std::rc::Rc::new(v4), 1u64, None::<Adt1>, List::<(u64, u64)>::nil());
    let (h36, _) = f28(Fn2::F29(std::rc::Rc::new(v2), v1, v0.clone()), {
        let a40 = {
            let a38 = {
                let a37 = v0;
                length_list(a37)
            };
            let a39 = 16u64;
            nat_mul(a38, a39)?
        };
        let a41 = 64u64;
        nat_add(a40, a41)?
    }, v5)?;
    Ok(h36)
}

pub fn f14(v0: Adt6, v1: Bytes, v2: u64) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h42, _, _, _, _, _, _, _, _, _, _, _) => {
            h42
        }
    }, match v0.clone() {
        Adt6::C0(_, h43, _, _, _, _, _, _, _, _, _, _) => {
            h43
        }
    }, match v0.clone() {
        Adt6::C0(_, _, h44, _, _, _, _, _, _, _, _, _) => {
            h44
        }
    }, v2, v1, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h45, _, _, _, _, _, _) => {
            (*h45).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h46, _, _, _, _, _) => {
            h46
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h47, _, _, _, _) => {
            h47
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, h48, _, _, _) => {
            h48
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, h49, _, _) => {
            (*h49).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, h50, _) => {
            (*h50).clone()
        }
    }), match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h51) => {
            h51
        }
    })
}

pub fn f15(v0: Adt6, v1: u64) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h52, _, _, _, _, _, _, _, _, _, _, _) => {
            h52
        }
    }, v1, match v0.clone() {
        Adt6::C0(_, _, h53, _, _, _, _, _, _, _, _, _) => {
            h53
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, h54, _, _, _, _, _, _, _, _) => {
            h54
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, h55, _, _, _, _, _, _, _) => {
            h55
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h56, _, _, _, _, _, _) => {
            (*h56).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h57, _, _, _, _, _) => {
            h57
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h58, _, _, _, _) => {
            h58
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, h59, _, _, _) => {
            h59
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, h60, _, _) => {
            (*h60).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, h61, _) => {
            (*h61).clone()
        }
    }), match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h62) => {
            h62
        }
    })
}

pub fn f16(v0: Adt6, v1: Adt7, v2: Option<Adt0>, v3: List<(Bytes, Adt0)>) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h63, _, _, _, _, _, _, _, _, _, _, _) => {
            h63
        }
    }, match v0.clone() {
        Adt6::C0(_, h64, _, _, _, _, _, _, _, _, _, _) => {
            h64
        }
    }, match v0.clone() {
        Adt6::C0(_, _, h65, _, _, _, _, _, _, _, _, _) => {
            h65
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, h66, _, _, _, _, _, _, _, _) => {
            h66
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, h67, _, _, _, _, _, _, _) => {
            h67
        }
    }, std::rc::Rc::new(v1), v2, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h68, _, _, _, _) => {
            h68
        }
    }, v3, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, h69, _, _) => {
            (*h69).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, h70, _) => {
            (*h70).clone()
        }
    }), match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h71) => {
            h71
        }
    })
}

pub fn f17(v0: u64, v1: u64) -> Adt6 {
    Adt6::C0(v0, 0u64, v1, 0u64, f10(Str::lit("")), std::rc::Rc::new(Adt7::C5), None::<Adt0>, List::<Adt0>::nil(), List::<(Bytes, Adt0)>::nil(), std::rc::Rc::new(Adt0::C5), std::rc::Rc::new(Adt0::C5), List::<(u64, u64)>::nil())
}

pub fn f18(v0: List<Adt2>, v1: u64, v2: u64) -> u64 {
    let m72 = f30(v0, v2);
    match m72 {
        None => {
            v1
        }
        Some(v3) => {
            match v3 {
                Adt2::C0(_, h73, _) => {
                    h73
                }
            }
        }
    }
}

pub fn f19(v0: List<(Bytes, Adt0)>) -> Adt0 {
    f31(Fn3::F32, Adt0::C5, f33(v0))
}

pub fn f20(v0: List<(Bytes, Adt0)>) -> R<List<(Bytes, Adt0)>> {
    let v1: List<List<(Bytes, Adt0)>> = f34(f35(Fn4::F36, List::<List<(Bytes, Adt0)>>::nil(), v0.clone()));
    let m78 = {
        let (h74, _) = f37(Fn5::F38, {
            let a76 = {
                let a75 = v0;
                length_list(a75)
            };
            let a77 = 1u64;
            nat_add(a76, a77)?
        }, v1)?;
        h74
    };
    match m78.uncons() {
        None => {
            Ok(List::<(Bytes, Adt0)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f21(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let m80 = match v2.clone() {
        Adt4::C0(_, _, h79) => {
            h79
        }
    };
    match m80 {
        None => {
            let v4: u64 = match v2.clone() {
                Adt4::C0(h81, _, _) => {
                    h81
                }
            };
            let a82 = v4;
            let a83 = v1;
            if nat_lt(a82, a83) {
                let v5: u64 = f39(v0.clone(), v4)?;
                let a84 = 0u64;
                let a85 = v5;
                if nat_lt(a84, a85) {
                    Ok(Some(Adt4::C0({
                        let a86 = v4;
                        let a87 = v5;
                        nat_add(a86, a87)?
                    }, match v2 {
                        Adt4::C0(_, h88, _) => {
                            h88
                        }
                    }, None::<Adt1>)))
                } else {
                    if f40(v0.clone(), v4, 123u8) {
                        Ok(f41(v2, Adt3::C0, {
                            let a89 = v4;
                            let a90 = 1u64;
                            nat_add(a89, a90)?
                        }))
                    } else {
                        if f40(v0.clone(), v4, 125u8) {
                            Ok(f41(v2, Adt3::C1, {
                                let a91 = v4;
                                let a92 = 1u64;
                                nat_add(a91, a92)?
                            }))
                        } else {
                            if f40(v0.clone(), v4, 91u8) {
                                Ok(f41(v2, Adt3::C2, {
                                    let a93 = v4;
                                    let a94 = 1u64;
                                    nat_add(a93, a94)?
                                }))
                            } else {
                                if f40(v0.clone(), v4, 93u8) {
                                    Ok(f41(v2, Adt3::C3, {
                                        let a95 = v4;
                                        let a96 = 1u64;
                                        nat_add(a95, a96)?
                                    }))
                                } else {
                                    if f40(v0.clone(), v4, 40u8) {
                                        Ok(f41(v2, Adt3::C4, {
                                            let a97 = v4;
                                            let a98 = 1u64;
                                            nat_add(a97, a98)?
                                        }))
                                    } else {
                                        if f40(v0.clone(), v4, 41u8) {
                                            Ok(f41(v2, Adt3::C5, {
                                                let a99 = v4;
                                                let a100 = 1u64;
                                                nat_add(a99, a100)?
                                            }))
                                        } else {
                                            if f40(v0.clone(), v4, 44u8) {
                                                Ok(f41(v2, Adt3::C6, {
                                                    let a101 = v4;
                                                    let a102 = 1u64;
                                                    nat_add(a101, a102)?
                                                }))
                                            } else {
                                                if f40(v0.clone(), v4, 59u8) {
                                                    Ok(f41(v2, Adt3::C10, {
                                                        let a103 = v4;
                                                        let a104 = 1u64;
                                                        nat_add(a103, a104)?
                                                    }))
                                                } else {
                                                    if f40(v0.clone(), v4, 58u8) {
                                                        f42(v0, v2)
                                                    } else {
                                                        if f40(v0.clone(), v4, 34u8) {
                                                            f43(v0, v1, v2)
                                                        } else {
                                                            f44(v0, v1, v2)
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

pub fn f22(v0: Fn1, p108: List<Adt2>, p109: List<Adt2>) -> List<Adt2> {
    let m107 = (p108, p109);
    {
        let mut m107 = m107;
        loop {
            let step = {
                let (v1, v2) = m107;
                let m105 = v2;
                match m105.uncons() {
                    None => {
                        Err::<(List<Adt2>, List<Adt2>), List<Adt2>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt2>, List<Adt2>), List<Adt2>>(({
                            let c106: Fn1 = v0.clone();
                            c106.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m107 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f23(v0: List<Adt2>, v1: Adt2) -> List<Adt2> {
    List::cons(v1, v0)
}

pub fn f24(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m110 = f45(v0);
    match m110 {
        None => {
            None::<Adt0>
        }
        Some(v2) => {
            let m113 = {
                let (h112, _) = f46(Fn6::F47(v1), 1000000u64, Adt8::C0(std::rc::Rc::new(v2), None::<Adt0>));
                h112
            };
            match m113 {
                Adt8::C0(_, h111) => {
                    h111
                }
            }
        }
    }
}

pub fn f25(v0: Adt0, v1: Adt0) -> R<Adt7> {
    let m114 = f24(f48(v0.clone(), v1)?, f10(Str::lit("items")));
    match m114 {
        None => {
            Ok(Adt7::C5)
        }
        Some(v2) => {
            f49(v0, v2)
        }
    }
}

pub fn f26(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m115 = f24(v0, f10(Str::lit("$defs")));
    match m115 {
        None => {
            None::<Adt0>
        }
        Some(v2) => {
            f24(v2, v1)
        }
    }
}

pub fn f27(v0: List<Adt0>) -> Adt0 {
    f50(Fn7::F51, Adt0::C5, v0)
}

pub fn f28(v0: Fn2, p120: u64, p121: Adt5) -> R<(Adt5, bool)> {
    let m119 = (p120, p121);
    {
        let mut m119 = m119;
        loop {
            let step = {
                let (v1, v2) = m119;
                let m116 = v1;
                if m116 == 0 {
                    Err::<(u64, Adt5), R<(Adt5, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m116 - 1;
                    let m118 = {
                        let c117: Fn2 = v0.clone();
                        c117.apply(v2.clone())?
                    };
                    match m118 {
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
                Ok(next) => { m119 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f29(v0: Adt0, v1: u64, v2: List<Adt2>, v3: Adt5) -> R<Option<Adt5>> {
    f52(v2, v1, v0, v3)
}

pub fn f30(v0: List<Adt2>, v1: u64) -> Option<Adt2> {
    let a122 = v0;
    let a123 = v1;
    index_list(a122, a123)
}

pub fn f31(v0: Fn3, p127: Adt0, p128: List<(Bytes, Adt0)>) -> Adt0 {
    let m126 = (p127, p128);
    {
        let mut m126 = m126;
        loop {
            let step = {
                let (v1, v2) = m126;
                let m124 = v2;
                match m124.uncons() {
                    None => {
                        Err::<(Adt0, List<(Bytes, Adt0)>), Adt0>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt0, List<(Bytes, Adt0)>), Adt0>(({
                            let c125: Fn3 = v0.clone();
                            c125.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m126 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f32(v0: Adt0, v1: (Bytes, Adt0)) -> Adt0 {
    Adt0::C7({
        let (h129, _) = v1;
        h129
    }, std::rc::Rc::new({
        let (_, h130) = v1;
        h130
    }), std::rc::Rc::new(v0))
}

pub fn f33(v0: List<(Bytes, Adt0)>) -> List<(Bytes, Adt0)> {
    f53(Fn8::F54, List::<(Bytes, Adt0)>::nil(), v0)
}

pub fn f34(v0: List<List<(Bytes, Adt0)>>) -> List<List<(Bytes, Adt0)>> {
    f55(Fn9::F56, List::<List<(Bytes, Adt0)>>::nil(), v0)
}

pub fn f35(v0: Fn4, p134: List<List<(Bytes, Adt0)>>, p135: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
    let m133 = (p134, p135);
    {
        let mut m133 = m133;
        loop {
            let step = {
                let (v1, v2) = m133;
                let m131 = v2;
                match m131.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt0)>>, List<(Bytes, Adt0)>), List<List<(Bytes, Adt0)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt0)>>, List<(Bytes, Adt0)>), List<List<(Bytes, Adt0)>>>(({
                            let c132: Fn4 = v0.clone();
                            c132.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m133 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f36(v0: List<List<(Bytes, Adt0)>>, v1: (Bytes, Adt0)) -> List<List<(Bytes, Adt0)>> {
    List::cons(List::cons(v1, List::<(Bytes, Adt0)>::nil()), v0)
}

pub fn f37(v0: Fn5, p140: u64, p141: List<List<(Bytes, Adt0)>>) -> R<(List<List<(Bytes, Adt0)>>, bool)> {
    let m139 = (p140, p141);
    {
        let mut m139 = m139;
        loop {
            let step = {
                let (v1, v2) = m139;
                let m136 = v1;
                if m136 == 0 {
                    Err::<(u64, List<List<(Bytes, Adt0)>>), R<(List<List<(Bytes, Adt0)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m136 - 1;
                    let m138 = {
                        let c137: Fn5 = v0.clone();
                        c137.apply(v2.clone())?
                    };
                    match m138 {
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
                Ok(next) => { m139 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f38(v0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
    f57(v0)
}

pub fn f39(v0: Bytes, v1: u64) -> R<u64> {
    if if f58(v0.clone(), v1, 9u8, 13u8) {
        true
    } else {
        f59(v0.clone(), v1, 32u8)
    } {
        Ok(1u64)
    } else {
        if f59(v0.clone(), v1, 194u8) {
            if if f59(v0.clone(), {
                let a142 = v1;
                let a143 = 1u64;
                nat_add(a142, a143)?
            }, 133u8) {
                true
            } else {
                f59(v0, {
                    let a144 = v1;
                    let a145 = 1u64;
                    nat_add(a144, a145)?
                }, 160u8)
            } {
                Ok(2u64)
            } else {
                Ok(0u64)
            }
        } else {
            if f59(v0.clone(), v1, 225u8) {
                if if f59(v0.clone(), {
                    let a146 = v1;
                    let a147 = 1u64;
                    nat_add(a146, a147)?
                }, 154u8) {
                    f59(v0, {
                        let a148 = v1;
                        let a149 = 2u64;
                        nat_add(a148, a149)?
                    }, 128u8)
                } else {
                    false
                } {
                    Ok(3u64)
                } else {
                    Ok(0u64)
                }
            } else {
                if f59(v0.clone(), v1, 226u8) {
                    if f59(v0.clone(), {
                        let a150 = v1;
                        let a151 = 1u64;
                        nat_add(a150, a151)?
                    }, 128u8) {
                        if if f58(v0.clone(), {
                            let a152 = v1;
                            let a153 = 2u64;
                            nat_add(a152, a153)?
                        }, 128u8, 138u8) {
                            true
                        } else {
                            if f59(v0.clone(), {
                                let a154 = v1;
                                let a155 = 2u64;
                                nat_add(a154, a155)?
                            }, 168u8) {
                                true
                            } else {
                                if f59(v0.clone(), {
                                    let a156 = v1;
                                    let a157 = 2u64;
                                    nat_add(a156, a157)?
                                }, 169u8) {
                                    true
                                } else {
                                    f59(v0, {
                                        let a158 = v1;
                                        let a159 = 2u64;
                                        nat_add(a158, a159)?
                                    }, 175u8)
                                }
                            }
                        } {
                            Ok(3u64)
                        } else {
                            Ok(0u64)
                        }
                    } else {
                        if if f59(v0.clone(), {
                            let a160 = v1;
                            let a161 = 1u64;
                            nat_add(a160, a161)?
                        }, 129u8) {
                            f59(v0, {
                                let a162 = v1;
                                let a163 = 2u64;
                                nat_add(a162, a163)?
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
                    if f59(v0.clone(), v1, 227u8) {
                        if if f59(v0.clone(), {
                            let a164 = v1;
                            let a165 = 1u64;
                            nat_add(a164, a165)?
                        }, 128u8) {
                            f59(v0, {
                                let a166 = v1;
                                let a167 = 2u64;
                                nat_add(a166, a167)?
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

pub fn f40(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m168 = f60(v0, v1);
    match m168 {
        None => {
            false
        }
        Some(v3) => {
            let a169 = v3;
            let a170 = v2;
            equal(a169, a170)
        }
    }
}

pub fn f41(v0: Adt4, v1: Adt3, v2: u64) -> Option<Adt4> {
    Some(Adt4::C0(v2, List::cons(Adt2::C0(std::rc::Rc::new(v1), match v0.clone() {
        Adt4::C0(h171, _, _) => {
            h171
        }
    }, v2), match v0 {
        Adt4::C0(_, h172, _) => {
            h172
        }
    }), None::<Adt1>))
}

pub fn f42(v0: Bytes, v1: Adt4) -> R<Option<Adt4>> {
    let v2: u64 = match v1.clone() {
        Adt4::C0(h173, _, _) => {
            h173
        }
    };
    if f40(v0.clone(), {
        let a174 = v2;
        let a175 = 1u64;
        nat_add(a174, a175)?
    }, 61u8) {
        Ok(f41(v1, Adt3::C8, {
            let a176 = v2;
            let a177 = 2u64;
            nat_add(a176, a177)?
        }))
    } else {
        if f40(v0, {
            let a178 = v2;
            let a179 = 1u64;
            nat_add(a178, a179)?
        }, 58u8) {
            Ok(f41(v1, Adt3::C9, {
                let a180 = v2;
                let a181 = 2u64;
                nat_add(a180, a181)?
            }))
        } else {
            Ok(f41(v1, Adt3::C7, {
                let a182 = v2;
                let a183 = 1u64;
                nat_add(a182, a183)?
            }))
        }
    }
}

pub fn f43(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let v3: u64 = match v2.clone() {
        Adt4::C0(h184, _, _) => {
            h184
        }
    };
    let v4: Adt9 = f61(v0, v1, v3)?;
    let m186 = match v4.clone() {
        Adt9::C0(_, _, _, h185) => {
            h185
        }
    };
    match m186 {
        None => {
            if match v4.clone() {
                Adt9::C0(_, _, h188, _) => {
                    h188
                }
            } {
                Ok(f41(v2, Adt3::C11(f62(match v4.clone() {
                    Adt9::C0(_, h189, _, _) => {
                        h189
                    }
                })), match v4 {
                    Adt9::C0(h190, _, _, _) => {
                        h190
                    }
                }))
            } else {
                Ok(Some(Adt4::C0(v3, match v2 {
                    Adt4::C0(_, h191, _) => {
                        h191
                    }
                }, Some(f63(v3, f64(Str::lit("unterminated string")))))))
            }
        }
        Some(v5) => {
            Ok(Some(Adt4::C0(v3, match v2 {
                Adt4::C0(_, h187, _) => {
                    h187
                }
            }, Some(v5))))
        }
    }
}

pub fn f44(v0: Bytes, v1: u64, v2: Adt4) -> R<Option<Adt4>> {
    let v3: u64 = match v2.clone() {
        Adt4::C0(h192, _, _) => {
            h192
        }
    };
    let v4: u64 = f65(v0.clone(), v1, v3)?;
    Ok(f41(v2, Adt3::C12(f66(v0, v3, {
        let a193 = v4;
        let a194 = v3;
        nat_sub(a193, a194)
    })), v4))
}

pub fn f45(v0: Adt0) -> Option<Adt0> {
    let m195 = v0;
    match m195 {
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
        Adt0::C4(r196) => {
            let v1 = (*r196).clone();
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

pub fn f46(v0: Fn6, p201: u64, p202: Adt8) -> (Adt8, bool) {
    let m200 = (p201, p202);
    {
        let mut m200 = m200;
        loop {
            let step = {
                let (v1, v2) = m200;
                let m197 = v1;
                if m197 == 0 {
                    Err::<(u64, Adt8), (Adt8, bool)>((v2, false))
                } else {
                    let v3 = m197 - 1;
                    let m199 = {
                        let c198: Fn6 = v0.clone();
                        c198.apply(v2.clone())
                    };
                    match m199 {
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
                Ok(next) => { m200 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f47(v0: Bytes, v1: Adt8) -> Option<Adt8> {
    f67(v0, v1)
}

pub fn f48(v0: Adt0, v1: Adt0) -> R<Adt0> {
    let (h203, _) = f68(Fn10::F69(std::rc::Rc::new(v0)), 4096u64, v1)?;
    Ok(h203)
}

pub fn f49(v0: Adt0, v1: Adt0) -> R<Adt7> {
    let m204 = f70(f24(v1.clone(), f10(Str::lit("$ref"))));
    match m204 {
        None => {
            Ok(Adt7::C4(std::rc::Rc::new(v1)))
        }
        Some(v2) => {
            let v3: Bytes = f71(v2)?;
            if f72(v3.clone(), f10(Str::lit("term"))) {
                Ok(Adt7::C0)
            } else {
                if f72(v3.clone(), f10(Str::lit("type"))) {
                    Ok(Adt7::C1)
                } else {
                    if f72(v3.clone(), f10(Str::lit("member"))) {
                        Ok(Adt7::C2)
                    } else {
                        if f72(v3, f10(Str::lit("parameter"))) {
                            Ok(Adt7::C3)
                        } else {
                            Ok(Adt7::C4(std::rc::Rc::new(f48(v0, v1)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f50(v0: Fn7, p208: Adt0, p209: List<Adt0>) -> Adt0 {
    let m207 = (p208, p209);
    {
        let mut m207 = m207;
        loop {
            let step = {
                let (v1, v2) = m207;
                let m205 = v2;
                match m205.uncons() {
                    None => {
                        Err::<(Adt0, List<Adt0>), Adt0>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt0, List<Adt0>), Adt0>(({
                            let c206: Fn7 = v0.clone();
                            c206.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m207 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f51(v0: Adt0, v1: Adt0) -> Adt0 {
    Adt0::C6(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f52(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt5) -> R<Option<Adt5>> {
    let m211 = match v3.clone() {
        Adt5::C0(_, _, _, _, _, _, _, h210, _) => {
            h210
        }
    };
    match m211 {
        None => {
            let v5: u64 = match v3.clone() {
                Adt5::C0(_, _, _, h212, _, _, _, _, _) => {
                    h212
                }
            };
            let a213 = v5;
            let a214 = 9u64;
            if nat_eq(a213, a214) {
                Ok(None::<Adt5>)
            } else {
                Ok(Some({
                    let a215 = v5;
                    let a216 = 0u64;
                    if nat_eq(a215, a216) {
                        f73(v0, v1, v2, v3)?
                    } else {
                        f74(v0, v1, v2, v3)?
                    }
                }))
            }
        }
        Some(_) => {
            Ok(None::<Adt5>)
        }
    }
}

pub fn f53(v0: Fn8, p220: List<(Bytes, Adt0)>, p221: List<(Bytes, Adt0)>) -> List<(Bytes, Adt0)> {
    let m219 = (p220, p221);
    {
        let mut m219 = m219;
        loop {
            let step = {
                let (v1, v2) = m219;
                let m217 = v2;
                match m217.uncons() {
                    None => {
                        Err::<(List<(Bytes, Adt0)>, List<(Bytes, Adt0)>), List<(Bytes, Adt0)>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Adt0)>, List<(Bytes, Adt0)>), List<(Bytes, Adt0)>>(({
                            let c218: Fn8 = v0.clone();
                            c218.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m219 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f54(v0: List<(Bytes, Adt0)>, v1: (Bytes, Adt0)) -> List<(Bytes, Adt0)> {
    List::cons(v1, v0)
}

pub fn f55(v0: Fn9, p225: List<List<(Bytes, Adt0)>>, p226: List<List<(Bytes, Adt0)>>) -> List<List<(Bytes, Adt0)>> {
    let m224 = (p225, p226);
    {
        let mut m224 = m224;
        loop {
            let step = {
                let (v1, v2) = m224;
                let m222 = v2;
                match m222.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), List<List<(Bytes, Adt0)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), List<List<(Bytes, Adt0)>>>(({
                            let c223: Fn9 = v0.clone();
                            c223.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m224 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f56(v0: List<List<(Bytes, Adt0)>>, v1: List<(Bytes, Adt0)>) -> List<List<(Bytes, Adt0)>> {
    List::cons(v1, v0)
}

pub fn f57(v0: List<List<(Bytes, Adt0)>>) -> R<Option<List<List<(Bytes, Adt0)>>>> {
    let a228 = {
        let a227 = v0.clone();
        length_list(a227)
    };
    let a229 = 1u64;
    if nat_le(a228, a229) {
        Ok(None::<List<List<(Bytes, Adt0)>>>)
    } else {
        Ok(Some(f75(v0)?))
    }
}

pub fn f58(v0: Bytes, v1: u64, v2: u8, v3: u8) -> bool {
    let m230 = f60(v0, v1);
    match m230 {
        None => {
            false
        }
        Some(v4) => {
            f76(v4, v2, v3)
        }
    }
}

pub fn f59(v0: Bytes, v1: u64, v2: u8) -> bool {
    let m231 = f60(v0, v1);
    match m231 {
        None => {
            false
        }
        Some(v3) => {
            let a232 = v3;
            let a233 = v2;
            equal(a232, a233)
        }
    }
}

pub fn f60(v0: Bytes, v1: u64) -> Option<u8> {
    let a234 = v0;
    let a235 = v1;
    index_bytes(a234, a235)
}

pub fn f61(v0: Bytes, v1: u64, v2: u64) -> R<Adt9> {
    let (h236, _) = f77(Fn11::F78(v1, v0), {
        let a239 = {
            let a237 = v1;
            let a238 = v2;
            nat_sub(a237, a238)
        };
        let a240 = 1u64;
        nat_add(a239, a240)?
    }, Adt9::C0({
        let a241 = v2;
        let a242 = 1u64;
        nat_add(a241, a242)?
    }, List::<Bytes>::nil(), false, None::<Adt1>))?;
    Ok(h236)
}

pub fn f62(v0: List<Bytes>) -> Bytes {
    f79(f80(v0))
}

pub fn f63(v0: u64, v1: Bytes) -> Adt1 {
    Adt1::C0(v0, v1)
}

pub fn f64(v0: Str) -> Bytes {
    let a243 = v0;
    utf8_encode(a243)
}

pub fn f65(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h244, _) = f81(Fn12::F82(v1, v0), {
        let a245 = v1;
        let a246 = v2;
        nat_sub(a245, a246)
    }, v2)?;
    Ok(h244)
}

pub fn f66(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m250 = {
        let a247 = v0;
        let a248 = v1;
        let a249 = v2;
        slice_bytes(a247, a248, a249)
    };
    match m250 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f67(v0: Bytes, v1: Adt8) -> Option<Adt8> {
    let m252 = match v1.clone() {
        Adt8::C0(_, h251) => {
            h251
        }
    };
    match m252 {
        None => {
            let m254 = f83(match v1 {
                Adt8::C0(h253, _) => {
                    (*h253).clone()
                }
            });
            match m254 {
                None => {
                    None::<Adt8>
                }
                Some(v3) => {
                    if f72(match v3.clone() {
                        Adt11::C0(h255, _, _) => {
                            h255
                        }
                    }, v0) {
                        Some(Adt8::C0(std::rc::Rc::new(Adt0::C5), Some(match v3 {
                            Adt11::C0(_, h256, _) => {
                                (*h256).clone()
                            }
                        })))
                    } else {
                        Some(Adt8::C0(std::rc::Rc::new(match v3 {
                            Adt11::C0(_, _, h257) => {
                                (*h257).clone()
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

pub fn f68(v0: Fn10, p262: u64, p263: Adt0) -> R<(Adt0, bool)> {
    let m261 = (p262, p263);
    {
        let mut m261 = m261;
        loop {
            let step = {
                let (v1, v2) = m261;
                let m258 = v1;
                if m258 == 0 {
                    Err::<(u64, Adt0), R<(Adt0, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m258 - 1;
                    let m260 = {
                        let c259: Fn10 = v0.clone();
                        c259.apply(v2.clone())?
                    };
                    match m260 {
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
                Ok(next) => { m261 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f69(v0: Adt0, v1: Adt0) -> R<Option<Adt0>> {
    f84(v0, v1)
}

pub fn f70(v0: Option<Adt0>) -> Option<Bytes> {
    let m264 = v0;
    match m264 {
        None => {
            None::<Bytes>
        }
        Some(v1) => {
            f85(v1)
        }
    }
}

pub fn f71(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let m270 = {
            let (h266, _) = f86(Fn13::F87(v0.clone()), {
                let a268 = {
                    let a267 = v0.clone();
                    length_bytes(a267)
                };
                let a269 = 1u64;
                nat_add(a268, a269)?
            }, Adt10::C0(0u64, 0u64))?;
            h266
        };
        match m270 {
            Adt10::C0(_, h265) => {
                h265
            }
        }
    };
    Ok(f66(v0.clone(), v1, {
        let a272 = {
            let a271 = v0;
            length_bytes(a271)
        };
        let a273 = v1;
        nat_sub(a272, a273)
    }))
}

pub fn f72(v0: Bytes, v1: Bytes) -> bool {
    let a274 = v0;
    let a275 = v1;
    equal(a274, a275)
}

pub fn f73(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt5) -> R<Adt5> {
    let v4: u64 = match v3.clone() {
        Adt5::C0(_, _, _, _, h276, _, _, _, _) => {
            h276
        }
    };
    let a277 = v4;
    let a278 = 0u64;
    if nat_eq(a277, a278) {
        f88(v0, v1, v2, v3)
    } else {
        let a279 = v4;
        let a280 = 1u64;
        if nat_eq(a279, a280) {
            f89(v0, v1, v2, v3)
        } else {
            let a281 = v4;
            let a282 = 2u64;
            if nat_eq(a281, a282) {
                f90(v0, v1, v3)
            } else {
                let a283 = v4;
                let a284 = 3u64;
                if nat_eq(a283, a284) {
                    f91(v0, v1, v3)
                } else {
                    let a285 = v4;
                    let a286 = 4u64;
                    if nat_eq(a285, a286) {
                        f92(v0, v1, v3)
                    } else {
                        let a287 = v4;
                        let a288 = 5u64;
                        if nat_eq(a287, a288) {
                            f93(v0, v1, v3.clone(), match v3 {
                                Adt5::C0(_, _, _, _, _, _, h289, _, _) => {
                                    h289
                                }
                            })
                        } else {
                            f94(v0, v1, v3)
                        }
                    }
                }
            }
        }
    }
}

pub fn f74(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt5) -> R<Adt5> {
    let m291 = match v3.clone() {
        Adt5::C0(_, h290, _, _, _, _, _, _, _) => {
            h290
        }
    };
    match m291.uncons() {
        None => {
            Ok(f95(v3.clone(), match v3 {
                Adt5::C0(_, _, h292, _, _, _, _, _, _) => {
                    (*h292).clone()
                }
            }, List::<(u64, u64)>::nil()))
        }
        Some((v4, v5)) => {
            let v6: Adt5 = Adt5::C0(match v3.clone() {
                Adt5::C0(h293, _, _, _, _, _, _, _, _) => {
                    h293
                }
            }, v5, std::rc::Rc::new(match v3.clone() {
                Adt5::C0(_, _, h294, _, _, _, _, _, _) => {
                    (*h294).clone()
                }
            }), 1u64, match v3.clone() {
                Adt5::C0(_, _, _, _, h295, _, _, _, _) => {
                    h295
                }
            }, std::rc::Rc::new(match v3.clone() {
                Adt5::C0(_, _, _, _, _, h296, _, _, _) => {
                    (*h296).clone()
                }
            }), match v3.clone() {
                Adt5::C0(_, _, _, _, _, _, h297, _, _) => {
                    h297
                }
            }, None::<Adt1>, match v3 {
                Adt5::C0(_, _, _, _, _, _, _, _, h298) => {
                    h298
                }
            });
            let v7: u64 = match v4.clone() {
                Adt6::C0(h299, _, _, _, _, _, _, _, _, _, _, _) => {
                    h299
                }
            };
            let a300 = v7;
            let a301 = 0u64;
            if nat_eq(a300, a301) {
                Ok(f96(v0, v1, v2, v6, v4))
            } else {
                let a302 = v7;
                let a303 = 10u64;
                if nat_lt(a302, a303) {
                    f97(v0, v1, v2, v6, v4)
                } else {
                    let a304 = v7;
                    let a305 = 30u64;
                    if nat_lt(a304, a305) {
                        f98(v0, v1, v6, v4)
                    } else {
                        f99(v0, v1, v6, v4)
                    }
                }
            }
        }
    }
}

pub fn f75(v0: List<List<(Bytes, Adt0)>>) -> R<List<List<(Bytes, Adt0)>>> {
    Ok(f34({
        let (_, h306) = {
            let (h307, _) = f100(Fn14::F101, {
                let a309 = {
                    let a308 = v0.clone();
                    length_list(a308)
                };
                let a310 = 1u64;
                nat_add(a309, a310)?
            }, (v0, List::<List<(Bytes, Adt0)>>::nil()))?;
            h307
        };
        h306
    }))
}

pub fn f76(v0: u8, v1: u8, v2: u8) -> bool {
    let m313 = {
        let a311 = v0;
        let a312 = v1;
        fixed_u8::checked_sub(a311, a312)
    };
    match m313 {
        None => {
            false
        }
        Some(_) => {
            let m316 = {
                let a314 = v2;
                let a315 = v0;
                fixed_u8::checked_sub(a314, a315)
            };
            match m316 {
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

pub fn f77(v0: Fn11, p321: u64, p322: Adt9) -> R<(Adt9, bool)> {
    let m320 = (p321, p322);
    {
        let mut m320 = m320;
        loop {
            let step = {
                let (v1, v2) = m320;
                let m317 = v1;
                if m317 == 0 {
                    Err::<(u64, Adt9), R<(Adt9, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m317 - 1;
                    let m319 = {
                        let c318: Fn11 = v0.clone();
                        c318.apply(v2.clone())?
                    };
                    match m319 {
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
                Ok(next) => { m320 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f78(v0: u64, v1: Bytes, v2: Adt9) -> R<Option<Adt9>> {
    f102(v1, v0, v2)
}

pub fn f79(v0: List<Bytes>) -> Bytes {
    let m325 = {
        let (h323, _) = f103(Fn15::F104, {
            let a324 = v0.clone();
            length_list(a324)
        }, v0);
        h323
    };
    match m325.uncons() {
        None => {
            Bytes::lit(&[])
        }
        Some((v1, _)) => {
            v1
        }
    }
}

pub fn f80(v0: List<Bytes>) -> List<Bytes> {
    f105(Fn16::F106, List::<Bytes>::nil(), v0)
}

pub fn f81(v0: Fn12, p330: u64, p331: u64) -> R<(u64, bool)> {
    let m329 = (p330, p331);
    {
        let mut m329 = m329;
        loop {
            let step = {
                let (v1, v2) = m329;
                let m326 = v1;
                if m326 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m326 - 1;
                    let m328 = {
                        let c327: Fn12 = v0.clone();
                        c327.apply(v2)?
                    };
                    match m328 {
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
                Ok(next) => { m329 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f82(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f107(v1, v0, v2)
}

pub fn f83(v0: Adt0) -> Option<Adt11> {
    let m332 = v0;
    match m332 {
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
        Adt0::C7(v1, r333, r334) => {
            let v2 = (*r333).clone();
            let v3 = (*r334).clone();
            Some(Adt11::C0(v1, std::rc::Rc::new(v2), std::rc::Rc::new(v3)))
        }
    }
}

pub fn f84(v0: Adt0, v1: Adt0) -> R<Option<Adt0>> {
    let m335 = f70(f24(v1, f10(Str::lit("$ref"))));
    match m335 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v2) => {
            Ok(f26(v0, f71(v2)?))
        }
    }
}

pub fn f85(v0: Adt0) -> Option<Bytes> {
    let m336 = v0;
    match m336 {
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

pub fn f86(v0: Fn13, p341: u64, p342: Adt10) -> R<(Adt10, bool)> {
    let m340 = (p341, p342);
    {
        let mut m340 = m340;
        loop {
            let step = {
                let (v1, v2) = m340;
                let m337 = v1;
                if m337 == 0 {
                    Err::<(u64, Adt10), R<(Adt10, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m337 - 1;
                    let m339 = {
                        let c338: Fn13 = v0.clone();
                        c338.apply(v2.clone())?
                    };
                    match m339 {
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
                Ok(next) => { m340 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f87(v0: Bytes, v1: Adt10) -> R<Option<Adt10>> {
    f108(v0, v1)
}

pub fn f88(v0: List<Adt2>, v1: u64, _: Adt0, v3: Adt5) -> R<Adt5> {
    let v4: u64 = match v3.clone() {
        Adt5::C0(h343, _, _, _, _, _, _, _, _) => {
            h343
        }
    };
    let v5: u64 = match v3.clone() {
        Adt5::C0(_, _, _, _, _, _, h344, _, _) => {
            h344
        }
    };
    let a345 = 256u64;
    let a346 = v5;
    if nat_lt(a345, a346) {
        Ok(f109(v0, v1, v3, v4, f10(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let m348 = match v3.clone() {
            Adt5::C0(_, _, _, _, _, h347, _, _, _) => {
                (*h347).clone()
            }
        };
        match m348 {
            Adt7::C0 => {
                Ok(f110(v3, v4, 3u64, Adt7::C0, v5))
            }
            Adt7::C1 => {
                Ok(f110(v3, v4, 2u64, Adt7::C1, v5))
            }
            Adt7::C2 => {
                let a349 = f111(v0.clone(), v4);
                let a350 = 0u64;
                if nat_eq(a349, a350) {
                    f93(v0, v1, v3, 0u64)
                } else {
                    let v6: Adt12 = f112(v0, v1, v4)?;
                    let m352 = match v6.clone() {
                        Adt12::C0(_, _, h351) => {
                            h351
                        }
                    };
                    match m352 {
                        None => {
                            Ok(f114(v3, match v6.clone() {
                                Adt12::C0(_, h354, _) => {
                                    h354
                                }
                            }, match v6 {
                                Adt12::C0(h355, _, _) => {
                                    (*h355).clone()
                                }
                            }))
                        }
                        Some(_) => {
                            Ok(f113(v3, match v6 {
                                Adt12::C0(_, _, h353) => {
                                    h353
                                }
                            }))
                        }
                    }
                }
            }
            Adt7::C3 => {
                Ok(f110(v3, v4, 4u64, Adt7::C3, v5))
            }
            Adt7::C4(_) => {
                Ok(f110(v3.clone(), v4, 1u64, match v3 {
                    Adt5::C0(_, _, _, _, _, h356, _, _, _) => {
                        (*h356).clone()
                    }
                }, v5))
            }
            Adt7::C5 => {
                Ok(f110(v3, v4, 5u64, Adt7::C5, v5))
            }
        }
    }
}

pub fn f89(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt5) -> R<Adt5> {
    let v4: u64 = match v3.clone() {
        Adt5::C0(h357, _, _, _, _, _, _, _, _) => {
            h357
        }
    };
    let v5: u64 = match v3.clone() {
        Adt5::C0(_, _, _, _, _, _, h358, _, _) => {
            h358
        }
    };
    let v6: Adt7 = match v3.clone() {
        Adt5::C0(_, _, _, _, _, h359, _, _, _) => {
            (*h359).clone()
        }
    };
    let v7: u64 = f111(v0.clone(), v4);
    let a360 = v7;
    let a361 = 2u64;
    if nat_eq(a360, a361) {
        let a364 = f111(v0, {
            let a362 = v4;
            let a363 = 1u64;
            nat_add(a362, a363)?
        });
        let a365 = 3u64;
        if nat_eq(a364, a365) {
            Ok(f114(v3, {
                let a366 = v4;
                let a367 = 2u64;
                nat_add(a366, a367)?
            }, f12(List::<Adt0>::nil())))
        } else {
            let v8: Adt7 = f115(v2, v6)?;
            Ok(f116(v3, f16(f17(1u64, v5), v8.clone(), None::<Adt0>, List::<(Bytes, Adt0)>::nil()), {
                let a368 = v4;
                let a369 = 1u64;
                nat_add(a368, a369)?
            }, 0u64, v8, {
                let a370 = v5;
                let a371 = 1u64;
                nat_add(a370, a371)?
            }))
        }
    } else {
        let a372 = v7;
        let a373 = 0u64;
        if nat_eq(a372, a373) {
            f117(v0, v1, v2.clone(), v3, f16(f17(2u64, v5), v6.clone(), f118(v2, v6), List::<(Bytes, Adt0)>::nil()), {
                let a374 = v4;
                let a375 = 1u64;
                nat_add(a374, a375)?
            })
        } else {
            let v9: Bytes = f119(v0.clone(), v4);
            if f120({
                let a376 = v7;
                let a377 = 12u64;
                nat_eq(a376, a377)
            }, f120({
                let a380 = f111(v0.clone(), {
                    let a378 = v4;
                    let a379 = 1u64;
                    nat_add(a378, a379)?
                });
                let a381 = 0u64;
                nat_eq(a380, a381)
            }, f120(f121(v9.clone())?, !f122(v9.clone())?))) {
                f117(v0, v1, v2.clone(), v3, f16(f17(2u64, v5), v6.clone(), f123(v2, v6, v9.clone())?, List::cons((f10(Str::lit("kind")), f6(v9)), List::<(Bytes, Adt0)>::nil())), {
                    let a382 = v4;
                    let a383 = 2u64;
                    nat_add(a382, a383)?
                })
            } else {
                Ok(f110(v3, v4, 5u64, v6, v5))
            }
        }
    }
}

pub fn f90(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h384, _, _, _, _, _, _, _, _) => {
            h384
        }
    };
    let v4: u64 = match v2.clone() {
        Adt5::C0(_, _, _, _, _, _, h385, _, _) => {
            h385
        }
    };
    let a386 = 256u64;
    let a387 = v4;
    if nat_lt(a386, a387) {
        Ok(f109(v0, v1, v2, v3, f10(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v5: u64 = f111(v0.clone(), v3);
        let v6: Bytes = f119(v0.clone(), v3);
        let a388 = v5;
        let a389 = 12u64;
        if nat_eq(a388, a389) {
            if f120({
                let a392 = f111(v0.clone(), {
                    let a390 = v3;
                    let a391 = 1u64;
                    nat_add(a390, a391)?
                });
                let a393 = 0u64;
                nat_eq(a392, a393)
            }, f121(v6.clone())?) {
                Ok(f110(v2, v3, 1u64, Adt7::C1, v4))
            } else {
                let m394 = f124(v6.clone());
                match m394 {
                    None => {
                        if f120(f126(v6.clone(), f10(Str::lit("'"))), f121(f127(v6.clone(), 1u64))?) {
                            Ok(f114(v2, {
                                let a397 = v3;
                                let a398 = 1u64;
                                nat_add(a397, a398)?
                            }, f125(f10(Str::lit("parameter")), f128(Str::lit("name"), f6(f127(v6, 1u64))))?))
                        } else {
                            if f129(v6.clone(), f130()) {
                                Ok(f109(v0, v1, v2, v3, f131(f131(f131(f131(f10(Str::lit("`")), v6.clone()), f10(Str::lit("` takes arguments: write `("))), v6), f10(Str::lit(" \u{2026})`")))))
                            } else {
                                let v8: Adt12 = f112(v0, v1, v3)?;
                                let m400 = match v8.clone() {
                                    Adt12::C0(_, _, h399) => {
                                        h399
                                    }
                                };
                                match m400 {
                                    None => {
                                        Ok(f114(v2, match v8.clone() {
                                            Adt12::C0(_, h402, _) => {
                                                h402
                                            }
                                        }, f125(f10(Str::lit("named")), f5(Str::lit("member"), match v8 {
                                            Adt12::C0(h403, _, _) => {
                                                (*h403).clone()
                                            }
                                        }, Str::lit("arguments"), f12(List::<Adt0>::nil())))?))
                                    }
                                    Some(_) => {
                                        Ok(f113(v2, match v8 {
                                            Adt12::C0(_, _, h401) => {
                                                h401
                                            }
                                        }))
                                    }
                                }
                            }
                        }
                    }
                    Some(v7) => {
                        Ok(f114(v2, {
                            let a395 = v3;
                            let a396 = 1u64;
                            nat_add(a395, a396)?
                        }, f125(v7, List::<(Bytes, Adt0)>::nil())?))
                    }
                }
            }
        } else {
            let a404 = v5;
            let a405 = 4u64;
            if nat_eq(a404, a405) {
                f132(v0, v1, f116(v2, f17(11u64, v4), {
                    let a406 = v3;
                    let a407 = 1u64;
                    nat_add(a406, a407)?
                }, 2u64, Adt7::C1, v4), {
                    let a408 = v3;
                    let a409 = 1u64;
                    nat_add(a408, a409)?
                }, v4)
            } else {
                Ok(f109(v0.clone(), v1, v2, v3, f131(f10(Str::lit("expected a type, found ")), f133(v0, v3)?)))
            }
        }
    }
}

pub fn f91(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h410, _, _, _, _, _, _, _, _) => {
            h410
        }
    };
    let v4: u64 = match v2.clone() {
        Adt5::C0(_, _, _, _, _, _, h411, _, _) => {
            h411
        }
    };
    let a412 = 256u64;
    let a413 = v4;
    if nat_lt(a412, a413) {
        Ok(f109(v0, v1, v2, v3, f10(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v5: u64 = f111(v0.clone(), v3);
        let v6: Bytes = f119(v0.clone(), v3);
        let a414 = v5;
        let a415 = 11u64;
        if nat_eq(a414, a415) {
            Ok(f114(v2, {
                let a416 = v3;
                let a417 = 1u64;
                nat_add(a416, a417)?
            }, f125(f10(Str::lit("string")), f128(Str::lit("value"), f6(v6)))?))
        } else {
            let a418 = v5;
            let a419 = 4u64;
            if nat_eq(a418, a419) {
                f134(v0, v1, f116(v2, f17(30u64, v4), {
                    let a420 = v3;
                    let a421 = 1u64;
                    nat_add(a420, a421)?
                }, 3u64, Adt7::C0, v4), {
                    let a422 = v3;
                    let a423 = 1u64;
                    nat_add(a422, a423)?
                }, v4)
            } else {
                let a424 = v5;
                let a425 = 12u64;
                if nat_eq(a424, a425) {
                    if f120({
                        let a428 = f111(v0.clone(), {
                            let a426 = v3;
                            let a427 = 1u64;
                            nat_add(a426, a427)?
                        });
                        let a429 = 0u64;
                        nat_eq(a428, a429)
                    }, f121(v6.clone())?) {
                        Ok(f110(v2, v3, 1u64, Adt7::C0, v4))
                    } else {
                        f135(v0, v1, v2, v3, v6)
                    }
                } else {
                    Ok(f109(v0.clone(), v1, v2, v3, f131(f10(Str::lit("expected a term, found ")), f133(v0, v3)?)))
                }
            }
        }
    }
}

pub fn f92(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h430, _, _, _, _, _, _, _, _) => {
            h430
        }
    };
    let v4: u64 = match v2.clone() {
        Adt5::C0(_, _, _, _, _, _, h431, _, _) => {
            h431
        }
    };
    let a432 = f111(v0.clone(), v3);
    let a433 = 0u64;
    if nat_eq(a432, a433) {
        Ok(f110(v2, v3, 1u64, Adt7::C3, v4))
    } else {
        let v5: Adt12 = f136(v0.clone(), v1, v3, f10(Str::lit("a parameter name")))?;
        let m435 = match v5.clone() {
            Adt12::C0(_, _, h434) => {
                h434
            }
        };
        match m435 {
            None => {
                let a438 = f111(v0.clone(), match v5.clone() {
                    Adt12::C0(_, h437, _) => {
                        h437
                    }
                });
                let a439 = 7u64;
                if nat_eq(a438, a439) {
                    Ok(f116(v2, f137(f17(20u64, v4), match v5.clone() {
                        Adt12::C0(h440, _, _) => {
                            (*h440).clone()
                        }
                    }, Adt0::C5), {
                        let a442 = match v5 {
                            Adt12::C0(_, h441, _) => {
                                h441
                            }
                        };
                        let a443 = 1u64;
                        nat_add(a442, a443)?
                    }, 2u64, Adt7::C1, {
                        let a444 = v4;
                        let a445 = 1u64;
                        nat_add(a444, a445)?
                    }))
                } else {
                    Ok(f109(v0, v1, v2, match v5 {
                        Adt12::C0(_, h446, _) => {
                            h446
                        }
                    }, f10(Str::lit("expected `:` after a parameter name"))))
                }
            }
            Some(_) => {
                Ok(f113(v2, match v5 {
                    Adt12::C0(_, _, h436) => {
                        h436
                    }
                }))
            }
        }
    }
}

pub fn f93(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64) -> R<Adt5> {
    let v4: Adt13 = f138(v0, v1, match v2.clone() {
        Adt5::C0(h447, _, _, _, _, _, _, _, _) => {
            h447
        }
    }, v3)?;
    let m449 = match v4.clone() {
        Adt13::C0(_, _, _, _, _, h448) => {
            h448
        }
    };
    match m449 {
        None => {
            Ok(f114(v2, match v4.clone() {
                Adt13::C0(h451, _, _, _, _, _) => {
                    h451
                }
            }, match v4 {
                Adt13::C0(_, _, _, _, h452, _) => {
                    (*h452).clone()
                }
            }))
        }
        Some(_) => {
            Ok(f113(v2, match v4 {
                Adt13::C0(_, _, _, _, _, h450) => {
                    h450
                }
            }))
        }
    }
}

pub fn f94(v0: List<Adt2>, v1: u64, v2: Adt5) -> R<Adt5> {
    let v3: u64 = match v2.clone() {
        Adt5::C0(h453, _, _, _, _, _, _, _, _) => {
            h453
        }
    };
    let a454 = f111(v0.clone(), v3);
    let a455 = 2u64;
    if nat_eq(a454, a455) {
        f139(v0, v1, v2.clone(), f17(18u64, match v2 {
            Adt5::C0(_, _, _, _, _, _, h456, _, _) => {
                h456
            }
        }), {
            let a457 = v3;
            let a458 = 1u64;
            nat_add(a457, a458)?
        })
    } else {
        Ok(f109(v0, v1, v2, v3, f10(Str::lit("expected `[`"))))
    }
}

pub fn f95(v0: Adt5, v1: Adt0, v2: List<(u64, u64)>) -> Adt5 {
    Adt5::C0(match v0.clone() {
        Adt5::C0(h459, _, _, _, _, _, _, _, _) => {
            h459
        }
    }, match v0.clone() {
        Adt5::C0(_, h460, _, _, _, _, _, _, _) => {
            h460
        }
    }, std::rc::Rc::new(v1), 9u64, match v0.clone() {
        Adt5::C0(_, _, _, _, h461, _, _, _, _) => {
            h461
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt5::C0(_, _, _, _, _, h462, _, _, _) => {
            (*h462).clone()
        }
    }), match v0 {
        Adt5::C0(_, _, _, _, _, _, h463, _, _) => {
            h463
        }
    }, None::<Adt1>, v2)
}

pub fn f96(v0: List<Adt2>, v1: u64, _: Adt0, v3: Adt5, v4: Adt6) -> Adt5 {
    let v5: u64 = match v3.clone() {
        Adt5::C0(h464, _, _, _, _, _, _, _, _) => {
            h464
        }
    };
    let v6: Adt0 = match v3.clone() {
        Adt5::C0(_, _, h465, _, _, _, _, _, _) => {
            (*h465).clone()
        }
    };
    let a467 = match v4.clone() {
        Adt6::C0(_, h466, _, _, _, _, _, _, _, _, _, _) => {
            h466
        }
    };
    let a468 = 0u64;
    if nat_eq(a467, a468) {
        let a469 = f111(v0.clone(), v5);
        let a470 = 99u64;
        if nat_eq(a469, a470) {
            f95(v3, v6, List::<(u64, u64)>::nil())
        } else {
            f109(v0, v1, v3, v5, f10(Str::lit("unexpected text after the value")))
        }
    } else {
        let v7: Adt6 = f140(f141(v4.clone(), v6), (match v4.clone() {
            Adt6::C0(_, _, _, h471, _, _, _, _, _, _, _, _) => {
                h471
            }
        }, f142(v0.clone(), v5)), 0u64);
        let a472 = f111(v0.clone(), v5);
        let a473 = 99u64;
        if nat_eq(a472, a473) {
            f95(v3, f12(match v7.clone() {
                Adt6::C0(_, _, _, _, _, _, _, h474, _, _, _, _) => {
                    h474
                }
            }), match v7 {
                Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h475) => {
                    h475
                }
            })
        } else {
            f116(v3, f14(v7, f10(Str::lit("")), f18(v0, v1, v5)), v5, 0u64, match v4 {
                Adt6::C0(_, _, _, _, _, h476, _, _, _, _, _, _) => {
                    (*h476).clone()
                }
            }, 1u64)
        }
    }
}

pub fn f97(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt5, v4: Adt6) -> R<Adt5> {
    let v5: u64 = match v3.clone() {
        Adt5::C0(h477, _, _, _, _, _, _, _, _) => {
            h477
        }
    };
    let v6: Adt0 = match v3.clone() {
        Adt5::C0(_, _, h478, _, _, _, _, _, _) => {
            (*h478).clone()
        }
    };
    let a480 = match v4.clone() {
        Adt6::C0(h479, _, _, _, _, _, _, _, _, _, _, _) => {
            h479
        }
    };
    let a481 = 1u64;
    if nat_eq(a480, a481) {
        let v7: Adt6 = f141(v4.clone(), v6);
        let a482 = f111(v0.clone(), v5);
        let a483 = 6u64;
        if nat_eq(a482, a483) {
            let a486 = f111(v0, {
                let a484 = v5;
                let a485 = 1u64;
                nat_add(a484, a485)?
            });
            let a487 = 3u64;
            if nat_eq(a486, a487) {
                Ok(f114(v3, {
                    let a488 = v5;
                    let a489 = 2u64;
                    nat_add(a488, a489)?
                }, f12(match v7 {
                    Adt6::C0(_, _, _, _, _, _, _, h490, _, _, _, _) => {
                        h490
                    }
                })))
            } else {
                Ok(f116(v3, v7, {
                    let a491 = v5;
                    let a492 = 1u64;
                    nat_add(a491, a492)?
                }, 0u64, match v4.clone() {
                    Adt6::C0(_, _, _, _, _, h493, _, _, _, _, _, _) => {
                        (*h493).clone()
                    }
                }, {
                    let a495 = match v4 {
                        Adt6::C0(_, _, h494, _, _, _, _, _, _, _, _, _) => {
                            h494
                        }
                    };
                    let a496 = 1u64;
                    nat_add(a495, a496)?
                }))
            }
        } else {
            let a497 = f111(v0.clone(), v5);
            let a498 = 3u64;
            if nat_eq(a497, a498) {
                Ok(f114(v3, {
                    let a499 = v5;
                    let a500 = 1u64;
                    nat_add(a499, a500)?
                }, f12(match v7 {
                    Adt6::C0(_, _, _, _, _, _, _, h501, _, _, _, _) => {
                        h501
                    }
                })))
            } else {
                Ok(f109(v0, v1, v3, v5, f10(Str::lit("expected `,` or `]`"))))
            }
        }
    } else {
        let v8: Bytes = match v4.clone() {
            Adt6::C0(_, _, _, _, h502, _, _, _, _, _, _, _) => {
                h502
            }
        };
        if f143(match v4.clone() {
            Adt6::C0(_, _, _, _, _, _, _, _, h503, _, _, _) => {
                h503
            }
        }, v8.clone()) {
            Ok(f144(v3, match v4 {
                Adt6::C0(_, _, _, h504, _, _, _, _, _, _, _, _) => {
                    h504
                }
            }, f131(f131(f10(Str::lit("the member `")), v8), f10(Str::lit("` is written twice")))))
        } else {
            let v9: Adt6 = f16(v4.clone(), match v4.clone() {
                Adt6::C0(_, _, _, _, _, h505, _, _, _, _, _, _) => {
                    (*h505).clone()
                }
            }, match v4.clone() {
                Adt6::C0(_, _, _, _, _, _, h506, _, _, _, _, _) => {
                    h506
                }
            }, List::cons((v8, v6), match v4 {
                Adt6::C0(_, _, _, _, _, _, _, _, h507, _, _, _) => {
                    h507
                }
            }));
            let a508 = f111(v0.clone(), v5);
            let a509 = 6u64;
            if nat_eq(a508, a509) {
                f117(v0, v1, v2, v3, v9, {
                    let a510 = v5;
                    let a511 = 1u64;
                    nat_add(a510, a511)?
                })
            } else {
                let a512 = f111(v0.clone(), v5);
                let a513 = 1u64;
                if nat_eq(a512, a513) {
                    Ok(f114(v3, {
                        let a514 = v5;
                        let a515 = 1u64;
                        nat_add(a514, a515)?
                    }, f4(match v9 {
                        Adt6::C0(_, _, _, _, _, _, _, _, h516, _, _, _) => {
                            h516
                        }
                    })?))
                } else {
                    Ok(f109(v0, v1, v3, v5, f10(Str::lit("expected `,` or `}`"))))
                }
            }
        }
    }
}

pub fn f98(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6) -> R<Adt5> {
    let v4: u64 = match v2.clone() {
        Adt5::C0(h517, _, _, _, _, _, _, _, _) => {
            h517
        }
    };
    let v5: Adt0 = match v2.clone() {
        Adt5::C0(_, _, h518, _, _, _, _, _, _) => {
            (*h518).clone()
        }
    };
    let v6: u64 = match v3.clone() {
        Adt6::C0(h519, _, _, _, _, _, _, _, _, _, _, _) => {
            h519
        }
    };
    let v7: u64 = match v3.clone() {
        Adt6::C0(_, h520, _, _, _, _, _, _, _, _, _, _) => {
            h520
        }
    };
    let a521 = v6;
    let a522 = 11u64;
    if nat_eq(a521, a522) {
        let a523 = f111(v0.clone(), v4);
        let a524 = 5u64;
        if nat_eq(a523, a524) {
            Ok(f114(v2, {
                let a525 = v4;
                let a526 = 1u64;
                nat_add(a525, a526)?
            }, v5))
        } else {
            Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `)`"))))
        }
    } else {
        let a527 = v6;
        let a528 = 12u64;
        if nat_eq(a527, a528) {
            let v8: Bytes = match v3 {
                Adt6::C0(_, _, _, _, h529, _, _, _, _, _, _, _) => {
                    h529
                }
            };
            Ok(f114(v2, v4, if f72(v8.clone(), f10(Str::lit("List"))) {
                f125(f10(Str::lit("list")), f128(Str::lit("element"), v5))?
            } else {
                if f72(v8, f10(Str::lit("Set"))) {
                    f125(f10(Str::lit("set")), f128(Str::lit("element"), v5))?
                } else {
                    f125(f10(Str::lit("option")), f128(Str::lit("value"), v5))?
                }
            }))
        } else {
            let a530 = v6;
            let a531 = 13u64;
            if nat_eq(a530, a531) {
                let a532 = v7;
                let a533 = 0u64;
                if nat_eq(a532, a533) {
                    f145(v2, f15(f137(v3, v5, Adt0::C5), 1u64), v4)
                } else {
                    Ok(f114(v2, v4, if f72(match v3.clone() {
                        Adt6::C0(_, _, _, _, h534, _, _, _, _, _, _, _) => {
                            h534
                        }
                    }, f10(Str::lit("Result"))) {
                        f125(f10(Str::lit("result")), f5(Str::lit("ok"), match v3 {
                            Adt6::C0(_, _, _, _, _, _, _, _, _, h535, _, _) => {
                                (*h535).clone()
                            }
                        }, Str::lit("error"), v5))?
                    } else {
                        f125(f10(Str::lit("map")), f5(Str::lit("key"), match v3 {
                            Adt6::C0(_, _, _, _, _, _, _, _, _, h536, _, _) => {
                                (*h536).clone()
                            }
                        }, Str::lit("value"), v5))?
                    }))
                }
            } else {
                let a537 = v6;
                let a538 = 14u64;
                if nat_eq(a537, a538) {
                    let a539 = v7;
                    let a540 = 0u64;
                    if nat_eq(a539, a540) {
                        f146(v0, v1, v2, f141(v3, v5), v4)
                    } else {
                        Ok(f114(v2, v4, f125(f10(Str::lit("function")), f5(Str::lit("parameters"), f12(match v3 {
                            Adt6::C0(_, _, _, _, _, _, _, h541, _, _, _, _) => {
                                h541
                            }
                        }), Str::lit("result"), v5))?))
                    }
                } else {
                    let a542 = v6;
                    let a543 = 16u64;
                    if nat_eq(a542, a543) {
                        f147(v0, v1, v2, f141(v3, v5), v4)
                    } else {
                        let a544 = v6;
                        let a545 = 17u64;
                        if nat_eq(a544, a545) {
                            let a546 = v7;
                            let a547 = 0u64;
                            if nat_eq(a546, a547) {
                                if f148(v0.clone(), v4, f10(Str::lit("*"))) {
                                    f145(v2, f15(f137(v3, v5, Adt0::C5), 1u64), {
                                        let a548 = v4;
                                        let a549 = 1u64;
                                        nat_add(a548, a549)?
                                    })
                                } else {
                                    Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `*` between the two types of a product"))))
                                }
                            } else {
                                Ok(f114(v2, v4, f125(f10(Str::lit("product")), f5(Str::lit("left"), match v3 {
                                    Adt6::C0(_, _, _, _, _, _, _, _, _, h550, _, _) => {
                                        (*h550).clone()
                                    }
                                }, Str::lit("right"), v5))?))
                            }
                        } else {
                            let a551 = v6;
                            let a552 = 18u64;
                            if nat_eq(a551, a552) {
                                let v9: Adt6 = f141(v3, v5);
                                let a553 = f111(v0.clone(), v4);
                                let a554 = 6u64;
                                if nat_eq(a553, a554) {
                                    f139(v0, v1, v2, v9, {
                                        let a555 = v4;
                                        let a556 = 1u64;
                                        nat_add(a555, a556)?
                                    })
                                } else {
                                    let a557 = f111(v0.clone(), v4);
                                    let a558 = 3u64;
                                    if nat_eq(a557, a558) {
                                        Ok(f114(v2, {
                                            let a559 = v4;
                                            let a560 = 1u64;
                                            nat_add(a559, a560)?
                                        }, f12(match v9 {
                                            Adt6::C0(_, _, _, _, _, _, _, h561, _, _, _, _) => {
                                                h561
                                            }
                                        })))
                                    } else {
                                        Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `,` or `]`"))))
                                    }
                                }
                            } else {
                                Ok(f114(v2, v4, f4(f5(Str::lit("name"), match v3 {
                                    Adt6::C0(_, _, _, _, _, _, _, _, _, h562, _, _) => {
                                        (*h562).clone()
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

pub fn f99(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6) -> R<Adt5> {
    let v4: u64 = match v2.clone() {
        Adt5::C0(h563, _, _, _, _, _, _, _, _) => {
            h563
        }
    };
    let v5: Adt0 = match v2.clone() {
        Adt5::C0(_, _, h564, _, _, _, _, _, _) => {
            (*h564).clone()
        }
    };
    let v6: u64 = match v3.clone() {
        Adt6::C0(h565, _, _, _, _, _, _, _, _, _, _, _) => {
            h565
        }
    };
    let v7: u64 = match v3.clone() {
        Adt6::C0(_, h566, _, _, _, _, _, _, _, _, _, _) => {
            h566
        }
    };
    let a567 = v6;
    let a568 = 30u64;
    if nat_eq(a567, a568) {
        let a569 = f111(v0.clone(), v4);
        let a570 = 5u64;
        if nat_eq(a569, a570) {
            Ok(f114(v2, {
                let a571 = v4;
                let a572 = 1u64;
                nat_add(a571, a572)?
            }, v5))
        } else {
            Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `)`"))))
        }
    } else {
        let a573 = v6;
        let a574 = 31u64;
        if nat_eq(a573, a574) {
            Ok(f114(v2, v4, f125(match v3 {
                Adt6::C0(_, _, _, _, h575, _, _, _, _, _, _, _) => {
                    h575
                }
            }, f128(Str::lit("value"), v5))?))
        } else {
            let a576 = v6;
            let a577 = 32u64;
            if nat_eq(a576, a577) {
                let a578 = v7;
                let a579 = 0u64;
                if nat_eq(a578, a579) {
                    f149(v2, f15(f137(v3, v5, Adt0::C5), 1u64), v4)
                } else {
                    Ok(f114(v2, v4, f125(f10(Str::lit("cons")), f5(Str::lit("head"), match v3 {
                        Adt6::C0(_, _, _, _, _, _, _, _, _, h580, _, _) => {
                            (*h580).clone()
                        }
                    }, Str::lit("tail"), v5))?))
                }
            } else {
                let a581 = v6;
                let a582 = 33u64;
                if nat_eq(a581, a582) {
                    Ok(f114(v2, v4, f125(f10(Str::lit("nil")), f128(Str::lit("element"), v5))?))
                } else {
                    let a583 = v6;
                    let a584 = 34u64;
                    if nat_eq(a583, a584) {
                        let a585 = v7;
                        let a586 = 0u64;
                        if nat_eq(a585, a586) {
                            if f148(v0.clone(), v4, f10(Str::lit("then"))) {
                                f149(v2, f15(f137(v3, v5, Adt0::C5), 1u64), {
                                    let a587 = v4;
                                    let a588 = 1u64;
                                    nat_add(a587, a588)?
                                })
                            } else {
                                Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `then`"))))
                            }
                        } else {
                            let a589 = v7;
                            let a590 = 1u64;
                            if nat_eq(a589, a590) {
                                if f148(v0.clone(), v4, f10(Str::lit("else"))) {
                                    f149(v2, f15(f137(v3.clone(), match v3 {
                                        Adt6::C0(_, _, _, _, _, _, _, _, _, h591, _, _) => {
                                            (*h591).clone()
                                        }
                                    }, v5), 2u64), {
                                        let a592 = v4;
                                        let a593 = 1u64;
                                        nat_add(a592, a593)?
                                    })
                                } else {
                                    Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `else`"))))
                                }
                            } else {
                                Ok(f114(v2, v4, f125(f10(Str::lit("if")), List::cons((f10(Str::lit("else_value")), v5), f5(Str::lit("condition"), match v3.clone() {
                                    Adt6::C0(_, _, _, _, _, _, _, _, _, h594, _, _) => {
                                        (*h594).clone()
                                    }
                                }, Str::lit("then_value"), match v3 {
                                    Adt6::C0(_, _, _, _, _, _, _, _, _, _, h595, _) => {
                                        (*h595).clone()
                                    }
                                })))?))
                            }
                        }
                    } else {
                        let a596 = v6;
                        let a597 = 35u64;
                        if nat_eq(a596, a597) {
                            let a598 = v7;
                            let a599 = 0u64;
                            if nat_eq(a598, a599) {
                                let a600 = f111(v0.clone(), v4);
                                let a601 = 8u64;
                                if nat_eq(a600, a601) {
                                    f149(v2, f15(f137(v3, v5, Adt0::C5), 1u64), {
                                        let a602 = v4;
                                        let a603 = 1u64;
                                        nat_add(a602, a603)?
                                    })
                                } else {
                                    Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `:=`"))))
                                }
                            } else {
                                let a604 = v7;
                                let a605 = 1u64;
                                if nat_eq(a604, a605) {
                                    let a606 = f111(v0.clone(), v4);
                                    let a607 = 10u64;
                                    if nat_eq(a606, a607) {
                                        f149(v2, f15(f137(v3.clone(), match v3 {
                                            Adt6::C0(_, _, _, _, _, _, _, _, _, h608, _, _) => {
                                                (*h608).clone()
                                            }
                                        }, v5), 2u64), {
                                            let a609 = v4;
                                            let a610 = 1u64;
                                            nat_add(a609, a610)?
                                        })
                                    } else {
                                        Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `;`"))))
                                    }
                                } else {
                                    Ok(f114(v2, v4, f125(f10(Str::lit("let")), List::cons((f10(Str::lit("body")), v5), f5(Str::lit("binder"), match v3.clone() {
                                        Adt6::C0(_, _, _, _, _, _, _, _, _, h611, _, _) => {
                                            (*h611).clone()
                                        }
                                    }, Str::lit("value"), match v3 {
                                        Adt6::C0(_, _, _, _, _, _, _, _, _, _, h612, _) => {
                                            (*h612).clone()
                                        }
                                    })))?))
                                }
                            }
                        } else {
                            let a613 = v6;
                            let a614 = 36u64;
                            if nat_eq(a613, a614) {
                                let a615 = v7;
                                let a616 = 0u64;
                                if nat_eq(a615, a616) {
                                    let a617 = f111(v0.clone(), v4);
                                    let a618 = 5u64;
                                    if nat_eq(a617, a618) {
                                        let a621 = f111(v0.clone(), {
                                            let a619 = v4;
                                            let a620 = 1u64;
                                            nat_add(a619, a620)?
                                        });
                                        let a622 = 6u64;
                                        if nat_eq(a621, a622) {
                                            f149(v2, f15(f137(v3, v5, Adt0::C5), 1u64), {
                                                let a623 = v4;
                                                let a624 = 2u64;
                                                nat_add(a623, a624)?
                                            })
                                        } else {
                                            Ok(f109(v0, v1, v2, {
                                                let a625 = v4;
                                                let a626 = 1u64;
                                                nat_add(a625, a626)?
                                            }, f10(Str::lit("expected `,` before the body"))))
                                        }
                                    } else {
                                        Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `)`"))))
                                    }
                                } else {
                                    Ok(f114(v2, v4, f125(f10(Str::lit("forall")), f5(Str::lit("binder"), match v3 {
                                        Adt6::C0(_, _, _, _, _, _, _, _, _, h627, _, _) => {
                                            (*h627).clone()
                                        }
                                    }, Str::lit("body"), v5))?))
                                }
                            } else {
                                let a628 = v6;
                                let a629 = 37u64;
                                if nat_eq(a628, a629) {
                                    let a630 = v7;
                                    let a631 = 0u64;
                                    if nat_eq(a630, a631) {
                                        let a632 = f111(v0.clone(), v4);
                                        let a633 = 5u64;
                                        if nat_eq(a632, a633) {
                                            f150(v0, v1, v2, f141(v3, v5), {
                                                let a634 = v4;
                                                let a635 = 1u64;
                                                nat_add(a634, a635)?
                                            })
                                        } else {
                                            Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `)`"))))
                                        }
                                    } else {
                                        Ok(f114(v2, v4, f125(f10(Str::lit("lambda")), List::cons((f10(Str::lit("body")), v5), f5(Str::lit("parameters"), f12(match v3.clone() {
                                            Adt6::C0(_, _, _, _, _, _, _, h636, _, _, _, _) => {
                                                h636
                                            }
                                        }), Str::lit("captures"), match v3 {
                                            Adt6::C0(_, _, _, _, _, _, _, _, _, h637, _, _) => {
                                                (*h637).clone()
                                            }
                                        })))?))
                                    }
                                } else {
                                    let a638 = v6;
                                    let a639 = 38u64;
                                    if nat_eq(a638, a639) {
                                        let a640 = v7;
                                        let a641 = 0u64;
                                        if nat_eq(a640, a641) {
                                            f151(v0, v1, v2, f15(f137(v3, v5, Adt0::C5), 1u64), v4)
                                        } else {
                                            f151(v0, v1, v2, f141(v3, v5), v4)
                                        }
                                    } else {
                                        let a642 = v6;
                                        let a643 = 39u64;
                                        if nat_eq(a642, a643) {
                                            let v8: Adt12 = f136(v0, v1, v4, f10(Str::lit("a field name")))?;
                                            let m645 = match v8.clone() {
                                                Adt12::C0(_, _, h644) => {
                                                    h644
                                                }
                                            };
                                            match m645 {
                                                None => {
                                                    Ok(f114(v2, match v8.clone() {
                                                        Adt12::C0(_, h647, _) => {
                                                            h647
                                                        }
                                                    }, f125(f10(Str::lit("project")), f5(Str::lit("value"), v5, Str::lit("field"), match v8 {
                                                        Adt12::C0(h648, _, _) => {
                                                            (*h648).clone()
                                                        }
                                                    }))?))
                                                }
                                                Some(_) => {
                                                    Ok(f113(v2, match v8 {
                                                        Adt12::C0(_, _, h646) => {
                                                            h646
                                                        }
                                                    }))
                                                }
                                            }
                                        } else {
                                            let a649 = v6;
                                            let a650 = 40u64;
                                            if if nat_eq(a649, a650) {
                                                true
                                            } else {
                                                let a651 = v6;
                                                let a652 = 44u64;
                                                if nat_eq(a651, a652) {
                                                    true
                                                } else {
                                                    let a653 = v6;
                                                    let a654 = 46u64;
                                                    nat_eq(a653, a654)
                                                }
                                            } {
                                                let a655 = v7;
                                                let a656 = 0u64;
                                                if nat_eq(a655, a656) {
                                                    f152(v0, v1, v2, v3)
                                                } else {
                                                    f151(v0, v1, v2, f141(v3, v5), v4)
                                                }
                                            } else {
                                                let a657 = v6;
                                                let a658 = 41u64;
                                                if nat_eq(a657, a658) {
                                                    f152(v0, v1, v2, v3)
                                                } else {
                                                    let a659 = v6;
                                                    let a660 = 42u64;
                                                    if nat_eq(a659, a660) {
                                                        let a661 = v7;
                                                        let a662 = 0u64;
                                                        if nat_eq(a661, a662) {
                                                            f152(v0, v1, v2, v3)
                                                        } else {
                                                            let v10: Adt6 = f141(v3.clone(), f4(f5(Str::lit("field"), f6(match v3 {
                                                                Adt6::C0(_, _, _, _, h663, _, _, _, _, _, _, _) => {
                                                                    h663
                                                                }
                                                            }), Str::lit("value"), v5))?);
                                                            let a664 = f111(v0.clone(), v4);
                                                            let a665 = 6u64;
                                                            if nat_eq(a664, a665) {
                                                                f153(v0, v1, v2, v10, {
                                                                    let a666 = v4;
                                                                    let a667 = 1u64;
                                                                    nat_add(a666, a667)?
                                                                })
                                                            } else {
                                                                let a668 = f111(v0.clone(), v4);
                                                                let a669 = 1u64;
                                                                if nat_eq(a668, a669) {
                                                                    f153(v0, v1, v2, v10, v4)
                                                                } else {
                                                                    Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `,` or `}`"))))
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        let a670 = v6;
                                                        let a671 = 43u64;
                                                        if nat_eq(a670, a671) {
                                                            let a672 = v7;
                                                            let a673 = 0u64;
                                                            if nat_eq(a672, a673) {
                                                                f154(v0, v1, v2, f141(v3, v5), v4)
                                                            } else {
                                                                Ok(f114(v2, v4, f125(f10(Str::lit("primitive")), List::cons((f10(Str::lit("result")), v5), f5(Str::lit("operation"), match v3.clone() {
                                                                    Adt6::C0(_, _, _, _, _, _, _, _, _, h674, _, _) => {
                                                                        (*h674).clone()
                                                                    }
                                                                }, Str::lit("arguments"), f12(match v3 {
                                                                    Adt6::C0(_, _, _, _, _, _, _, h675, _, _, _, _) => {
                                                                        h675
                                                                    }
                                                                }))))?))
                                                            }
                                                        } else {
                                                            let a676 = v6;
                                                            let a677 = 45u64;
                                                            if nat_eq(a676, a677) {
                                                                let a678 = v7;
                                                                let a679 = 0u64;
                                                                if nat_eq(a678, a679) {
                                                                    f155(v0, v1, v2, f15(f137(v3, v5, Adt0::C5), 2u64), v4)
                                                                } else {
                                                                    let a680 = v7;
                                                                    let a681 = 1u64;
                                                                    if nat_eq(a680, a681) {
                                                                        f155(v0, v1, v2, f15(f141(v3.clone(), f4(List::cons((f10(Str::lit("body")), v5), match v3 {
                                                                            Adt6::C0(_, _, _, _, _, _, _, _, h682, _, _, _) => {
                                                                                h682
                                                                            }
                                                                        }))?), 2u64), v4)
                                                                    } else {
                                                                        f155(v0, v1, v2, v3, v4)
                                                                    }
                                                                }
                                                            } else {
                                                                let a683 = v7;
                                                                let a684 = 0u64;
                                                                if nat_eq(a683, a684) {
                                                                    let a685 = f111(v0.clone(), v4);
                                                                    let a686 = 6u64;
                                                                    if nat_eq(a685, a686) {
                                                                        f149(v2, f15(f137(v3, v5, Adt0::C5), 1u64), {
                                                                            let a687 = v4;
                                                                            let a688 = 1u64;
                                                                            nat_add(a687, a688)?
                                                                        })
                                                                    } else {
                                                                        let m689 = f156(f119(v0.clone(), v4));
                                                                        match m689 {
                                                                            None => {
                                                                                Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected an operator or `,` after the first operand"))))
                                                                            }
                                                                            Some(v11) => {
                                                                                let a690 = f111(v0.clone(), v4);
                                                                                let a691 = 12u64;
                                                                                if nat_eq(a690, a691) {
                                                                                    f149(v2, f14(f15(f137(v3, v5, Adt0::C5), 2u64), v11, 0u64), {
                                                                                        let a692 = v4;
                                                                                        let a693 = 1u64;
                                                                                        nat_add(a692, a693)?
                                                                                    })
                                                                                } else {
                                                                                    Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected an operator or `,` after the first operand"))))
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    let a694 = v7;
                                                                    let a695 = 1u64;
                                                                    if nat_eq(a694, a695) {
                                                                        Ok(f114(v2, v4, f125(f10(Str::lit("pair")), f5(Str::lit("left"), match v3 {
                                                                            Adt6::C0(_, _, _, _, _, _, _, _, _, h696, _, _) => {
                                                                                (*h696).clone()
                                                                            }
                                                                        }, Str::lit("right"), v5))?))
                                                                    } else {
                                                                        let v12: Bytes = match v3.clone() {
                                                                            Adt6::C0(_, _, _, _, h697, _, _, _, _, _, _, _) => {
                                                                                h697
                                                                            }
                                                                        };
                                                                        let v13: bool = f72(v12.clone(), f10(Str::lit("implies")));
                                                                        Ok(f114(v2, v4, f125(v12, List::cons((if v13 {
                                                                            f10(Str::lit("premise"))
                                                                        } else {
                                                                            f10(Str::lit("left"))
                                                                        }, match v3 {
                                                                            Adt6::C0(_, _, _, _, _, _, _, _, _, h698, _, _) => {
                                                                                (*h698).clone()
                                                                            }
                                                                        }), List::cons((if v13 {
                                                                            f10(Str::lit("conclusion"))
                                                                        } else {
                                                                            f10(Str::lit("right"))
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

pub fn f100(v0: Fn14, p703: u64, p704: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)> {
    let m702 = (p703, p704);
    {
        let mut m702 = m702;
        loop {
            let step = {
                let (v1, v2) = m702;
                let m699 = v1;
                if m699 == 0 {
                    Err::<(u64, (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)), R<((List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m699 - 1;
                    let m701 = {
                        let c700: Fn14 = v0.clone();
                        c700.apply(v2.clone())?
                    };
                    match m701 {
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
                Ok(next) => { m702 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f101(v0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
    f157(v0)
}

pub fn f102(v0: Bytes, v1: u64, v2: Adt9) -> R<Option<Adt9>> {
    let m706 = match v2.clone() {
        Adt9::C0(_, _, _, h705) => {
            h705
        }
    };
    match m706 {
        None => {
            if match v2.clone() {
                Adt9::C0(_, _, h707, _) => {
                    h707
                }
            } {
                Ok(None::<Adt9>)
            } else {
                let v4: u64 = match v2.clone() {
                    Adt9::C0(h708, _, _, _) => {
                        h708
                    }
                };
                let a709 = v4;
                let a710 = v1;
                if nat_lt(a709, a710) {
                    if f40(v0.clone(), v4, 34u8) {
                        Ok(Some(Adt9::C0({
                            let a711 = v4;
                            let a712 = 1u64;
                            nat_add(a711, a712)?
                        }, match v2 {
                            Adt9::C0(_, h713, _, _) => {
                                h713
                            }
                        }, true, None::<Adt1>)))
                    } else {
                        if f40(v0.clone(), v4, 92u8) {
                            Ok(Some(f158(v0, v1, v2)?))
                        } else {
                            let a714 = f159(v0.clone(), v4)?;
                            let a715 = 32u64;
                            if nat_lt(a714, a715) {
                                Ok(Some(f160(v2, v4, f64(Str::lit("a control character must be escaped in a string")))))
                            } else {
                                let v5: u64 = f161(v0.clone(), v1, v4)?;
                                Ok(Some(f162(v2, v5, f66(v0, v4, {
                                    let a716 = v5;
                                    let a717 = v4;
                                    nat_sub(a716, a717)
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

pub fn f103(v0: Fn15, p722: u64, p723: List<Bytes>) -> (List<Bytes>, bool) {
    let m721 = (p722, p723);
    {
        let mut m721 = m721;
        loop {
            let step = {
                let (v1, v2) = m721;
                let m718 = v1;
                if m718 == 0 {
                    Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, false))
                } else {
                    let v3 = m718 - 1;
                    let m720 = {
                        let c719: Fn15 = v0.clone();
                        c719.apply(v2.clone())
                    };
                    match m720 {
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
                Ok(next) => { m721 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f104(v0: List<Bytes>) -> Option<List<Bytes>> {
    f163(v0)
}

pub fn f105(v0: Fn16, p727: List<Bytes>, p728: List<Bytes>) -> List<Bytes> {
    let m726 = (p727, p728);
    {
        let mut m726 = m726;
        loop {
            let step = {
                let (v1, v2) = m726;
                let m724 = v2;
                match m724.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), List<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), List<Bytes>>(({
                            let c725: Fn16 = v0.clone();
                            c725.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m726 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f106(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f107(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a729 = v2;
    let a730 = v1;
    if nat_lt(a729, a730) {
        if f164(v0, v2)? {
            Ok(None::<u64>)
        } else {
            Ok(Some({
                let a731 = v2;
                let a732 = 1u64;
                nat_add(a731, a732)?
            }))
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f108(v0: Bytes, v1: Adt10) -> R<Option<Adt10>> {
    let v2: u64 = match v1.clone() {
        Adt10::C0(h733, _) => {
            h733
        }
    };
    let m734 = f60(v0, v2);
    match m734 {
        None => {
            Ok(None::<Adt10>)
        }
        Some(v3) => {
            Ok(Some(Adt10::C0({
                let a735 = v2;
                let a736 = 1u64;
                nat_add(a735, a736)?
            }, {
                let a783 = {
                    let v4: u8 = v3;
                    let a781 = {
                        let a757 = {
                            let a745 = {
                                let a739 = {
                                    let a737 = v4;
                                    let a738 = 128u8;
                                    fixed_u8::bit_and(a737, a738)
                                };
                                let a740 = 128u8;
                                if equal(a739, a740) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a746 = {
                                let a743 = {
                                    let a741 = v4;
                                    let a742 = 64u8;
                                    fixed_u8::bit_and(a741, a742)
                                };
                                let a744 = 64u8;
                                if equal(a743, a744) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a745, a746)?
                        };
                        let a758 = {
                            let a755 = {
                                let a749 = {
                                    let a747 = v4;
                                    let a748 = 32u8;
                                    fixed_u8::bit_and(a747, a748)
                                };
                                let a750 = 32u8;
                                if equal(a749, a750) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a756 = {
                                let a753 = {
                                    let a751 = v4;
                                    let a752 = 16u8;
                                    fixed_u8::bit_and(a751, a752)
                                };
                                let a754 = 16u8;
                                if equal(a753, a754) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a755, a756)?
                        };
                        nat_add(a757, a758)?
                    };
                    let a782 = {
                        let a779 = {
                            let a767 = {
                                let a761 = {
                                    let a759 = v4;
                                    let a760 = 8u8;
                                    fixed_u8::bit_and(a759, a760)
                                };
                                let a762 = 8u8;
                                if equal(a761, a762) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a768 = {
                                let a765 = {
                                    let a763 = v4;
                                    let a764 = 4u8;
                                    fixed_u8::bit_and(a763, a764)
                                };
                                let a766 = 4u8;
                                if equal(a765, a766) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a767, a768)?
                        };
                        let a780 = {
                            let a777 = {
                                let a771 = {
                                    let a769 = v4;
                                    let a770 = 2u8;
                                    fixed_u8::bit_and(a769, a770)
                                };
                                let a772 = 2u8;
                                if equal(a771, a772) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a778 = {
                                let a775 = {
                                    let a773 = v4;
                                    let a774 = 1u8;
                                    fixed_u8::bit_and(a773, a774)
                                };
                                let a776 = 1u8;
                                if equal(a775, a776) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a777, a778)?
                        };
                        nat_add(a779, a780)?
                    };
                    nat_add(a781, a782)?
                };
                let a784 = 47u64;
                if nat_eq(a783, a784) {
                    let a785 = v2;
                    let a786 = 1u64;
                    nat_add(a785, a786)?
                } else {
                    match v1 {
                        Adt10::C0(_, h787) => {
                            h787
                        }
                    }
                }
            })))
        }
    }
}

pub fn f109(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: Bytes) -> Adt5 {
    f144(v2, f18(v0, v1, v3), v4)
}

pub fn f110(v0: Adt5, v1: u64, v2: u64, v3: Adt7, v4: u64) -> Adt5 {
    Adt5::C0(v1, match v0.clone() {
        Adt5::C0(_, h788, _, _, _, _, _, _, _) => {
            h788
        }
    }, std::rc::Rc::new(Adt0::C5), 0u64, v2, std::rc::Rc::new(v3), v4, None::<Adt1>, match v0 {
        Adt5::C0(_, _, _, _, _, _, _, _, h789) => {
            h789
        }
    })
}

pub fn f111(v0: List<Adt2>, v1: u64) -> u64 {
    f165(v0, v1)
}

pub fn f112(v0: List<Adt2>, v1: u64, v2: u64) -> R<Adt12> {
    let v3: Adt12 = f136(v0.clone(), v1, v2, f10(Str::lit("a name")))?;
    let m791 = match v3.clone() {
        Adt12::C0(_, _, h790) => {
            h790
        }
    };
    match m791 {
        None => {
            let v5: u64 = match v3.clone() {
                Adt12::C0(_, h792, _) => {
                    h792
                }
            };
            let a793 = f111(v0.clone(), v5);
            let a794 = 9u64;
            if nat_eq(a793, a794) {
                let v6: Adt12 = f136(v0, v1, {
                    let a795 = v5;
                    let a796 = 1u64;
                    nat_add(a795, a796)?
                }, f10(Str::lit("a name after `::`")))?;
                let m798 = match v6.clone() {
                    Adt12::C0(_, _, h797) => {
                        h797
                    }
                };
                match m798 {
                    None => {
                        Ok(Adt12::C0(std::rc::Rc::new(f4(f5(Str::lit("module"), match v3 {
                            Adt12::C0(h799, _, _) => {
                                (*h799).clone()
                            }
                        }, Str::lit("name"), match v6.clone() {
                            Adt12::C0(h800, _, _) => {
                                (*h800).clone()
                            }
                        }))?), match v6 {
                            Adt12::C0(_, h801, _) => {
                                h801
                            }
                        }, None::<Adt1>))
                    }
                    Some(_) => {
                        Ok(v6)
                    }
                }
            } else {
                Ok(Adt12::C0(std::rc::Rc::new(f4(f128(Str::lit("name"), match v3 {
                    Adt12::C0(h802, _, _) => {
                        (*h802).clone()
                    }
                }))?), v5, None::<Adt1>))
            }
        }
        Some(_) => {
            Ok(v3)
        }
    }
}

pub fn f113(v0: Adt5, v1: Option<Adt1>) -> Adt5 {
    Adt5::C0(match v0.clone() {
        Adt5::C0(h803, _, _, _, _, _, _, _, _) => {
            h803
        }
    }, match v0.clone() {
        Adt5::C0(_, h804, _, _, _, _, _, _, _) => {
            h804
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt5::C0(_, _, h805, _, _, _, _, _, _) => {
            (*h805).clone()
        }
    }), 9u64, match v0.clone() {
        Adt5::C0(_, _, _, _, h806, _, _, _, _) => {
            h806
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt5::C0(_, _, _, _, _, h807, _, _, _) => {
            (*h807).clone()
        }
    }), match v0.clone() {
        Adt5::C0(_, _, _, _, _, _, h808, _, _) => {
            h808
        }
    }, v1, match v0 {
        Adt5::C0(_, _, _, _, _, _, _, _, h809) => {
            h809
        }
    })
}

pub fn f114(v0: Adt5, v1: u64, v2: Adt0) -> Adt5 {
    Adt5::C0(v1, match v0.clone() {
        Adt5::C0(_, h810, _, _, _, _, _, _, _) => {
            h810
        }
    }, std::rc::Rc::new(v2), 1u64, match v0.clone() {
        Adt5::C0(_, _, _, _, h811, _, _, _, _) => {
            h811
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt5::C0(_, _, _, _, _, h812, _, _, _) => {
            (*h812).clone()
        }
    }), match v0.clone() {
        Adt5::C0(_, _, _, _, _, _, h813, _, _) => {
            h813
        }
    }, None::<Adt1>, match v0 {
        Adt5::C0(_, _, _, _, _, _, _, _, h814) => {
            h814
        }
    })
}

pub fn f115(v0: Adt0, v1: Adt7) -> R<Adt7> {
    let m815 = v1;
    match m815 {
        Adt7::C0 => {
            Ok(Adt7::C5)
        }
        Adt7::C1 => {
            Ok(Adt7::C5)
        }
        Adt7::C2 => {
            Ok(Adt7::C5)
        }
        Adt7::C3 => {
            Ok(Adt7::C5)
        }
        Adt7::C4(r816) => {
            let v2 = (*r816).clone();
            f25(v0, v2)
        }
        Adt7::C5 => {
            Ok(Adt7::C5)
        }
    }
}

pub fn f116(v0: Adt5, v1: Adt6, v2: u64, v3: u64, v4: Adt7, v5: u64) -> Adt5 {
    Adt5::C0(v2, List::cons(v1, match v0.clone() {
        Adt5::C0(_, h817, _, _, _, _, _, _, _) => {
            h817
        }
    }), std::rc::Rc::new(Adt0::C5), 0u64, v3, std::rc::Rc::new(v4), v5, None::<Adt1>, match v0 {
        Adt5::C0(_, _, _, _, _, _, _, _, h818) => {
            h818
        }
    })
}

pub fn f117(v0: List<Adt2>, v1: u64, v2: Adt0, v3: Adt5, v4: Adt6, v5: u64) -> R<Adt5> {
    let v6: u64 = f111(v0.clone(), v5);
    let a819 = v6;
    let a820 = 1u64;
    if nat_eq(a819, a820) {
        Ok(f114(v3, {
            let a821 = v5;
            let a822 = 1u64;
            nat_add(a821, a822)?
        }, f4(match v4 {
            Adt6::C0(_, _, _, _, _, _, _, _, h823, _, _, _) => {
                h823
            }
        })?))
    } else {
        let v7: u64 = f18(v0.clone(), v1, v5);
        let v8: Bytes = f119(v0.clone(), v5);
        let a824 = v6;
        let a825 = 11u64;
        if if nat_eq(a824, a825) {
            true
        } else {
            f120({
                let a826 = v6;
                let a827 = 12u64;
                nat_eq(a826, a827)
            }, f121(v8.clone())?)
        } {
            let a830 = f111(v0.clone(), {
                let a828 = v5;
                let a829 = 1u64;
                nat_add(a828, a829)?
            });
            let a831 = 7u64;
            if nat_eq(a830, a831) {
                Ok(f116(v3, f14(v4.clone(), v8.clone(), v7), {
                    let a832 = v5;
                    let a833 = 2u64;
                    nat_add(a832, a833)?
                }, 0u64, f166(v2, match v4.clone() {
                    Adt6::C0(_, _, _, _, _, _, h834, _, _, _, _, _) => {
                        h834
                    }
                }, v8)?, {
                    let a836 = match v4 {
                        Adt6::C0(_, _, h835, _, _, _, _, _, _, _, _, _) => {
                            h835
                        }
                    };
                    let a837 = 1u64;
                    nat_add(a836, a837)?
                }))
            } else {
                Ok(f109(v0, v1, v3, {
                    let a838 = v5;
                    let a839 = 1u64;
                    nat_add(a838, a839)?
                }, f10(Str::lit("expected `:` after a member name"))))
            }
        } else {
            Ok(f144(v3, v7, f10(Str::lit("expected a member name"))))
        }
    }
}

pub fn f118(v0: Adt0, v1: Adt7) -> Option<Adt0> {
    let m840 = v1;
    match m840 {
        Adt7::C0 => {
            None::<Adt0>
        }
        Adt7::C1 => {
            None::<Adt0>
        }
        Adt7::C2 => {
            None::<Adt0>
        }
        Adt7::C3 => {
            f26(v0, f10(Str::lit("parameter")))
        }
        Adt7::C4(r841) => {
            let v2 = (*r841).clone();
            Some(v2)
        }
        Adt7::C5 => {
            None::<Adt0>
        }
    }
}

pub fn f119(v0: List<Adt2>, v1: u64) -> Bytes {
    f167(v0, v1)
}

pub fn f120(v0: bool, v1: bool) -> bool {
    if v0 {
        v1
    } else {
        false
    }
}

pub fn f121(v0: Bytes) -> R<bool> {
    let a843 = {
        let a842 = v0.clone();
        length_bytes(a842)
    };
    let a844 = 0u64;
    if nat_eq(a843, a844) {
        Ok(false)
    } else {
        if f168(f169(v0.clone(), 0u64)?) {
            let a846 = f170(v0.clone(), 1u64)?;
            let a847 = {
                let a845 = v0.clone();
                length_bytes(a845)
            };
            if nat_eq(a846, a847) {
                let a848 = f171(v0);
                Ok(bool_not(a848))
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

pub fn f122(v0: Bytes) -> R<bool> {
    Ok(f120({
        let a850 = 0u64;
        let a851 = {
            let a849 = v0.clone();
            length_bytes(a849)
        };
        nat_lt(a850, a851)
    }, {
        let a853 = f172(v0.clone(), 0u64)?;
        let a854 = {
            let a852 = v0;
            length_bytes(a852)
        };
        nat_eq(a853, a854)
    }))
}

pub fn f123(v0: Adt0, v1: Adt7, v2: Bytes) -> R<Option<Adt0>> {
    let m855 = v1;
    match m855 {
        Adt7::C0 => {
            let m856 = f26(v0.clone(), f10(Str::lit("term")));
            match m856 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v3) => {
                    f173(v0, v3, v2)
                }
            }
        }
        Adt7::C1 => {
            let m857 = f26(v0.clone(), f10(Str::lit("type")));
            match m857 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v4) => {
                    f173(v0, v4, v2)
                }
            }
        }
        Adt7::C2 => {
            Ok(None::<Adt0>)
        }
        Adt7::C3 => {
            Ok(None::<Adt0>)
        }
        Adt7::C4(r858) => {
            let v5 = (*r858).clone();
            if f174(v0.clone(), v5.clone())? {
                f173(v0, v5, v2)
            } else {
                Ok(Some(v5))
            }
        }
        Adt7::C5 => {
            Ok(None::<Adt0>)
        }
    }
}

pub fn f124(v0: Bytes) -> Option<Bytes> {
    if f72(v0.clone(), f10(Str::lit("Bool"))) {
        Some(f10(Str::lit("bool")))
    } else {
        if f72(v0.clone(), f10(Str::lit("Bytes"))) {
            Some(f10(Str::lit("bytes")))
        } else {
            if f72(v0.clone(), f10(Str::lit("Int"))) {
                Some(f10(Str::lit("int")))
            } else {
                if f72(v0.clone(), f10(Str::lit("Int8"))) {
                    Some(f10(Str::lit("int8")))
                } else {
                    if f72(v0.clone(), f10(Str::lit("Int16"))) {
                        Some(f10(Str::lit("int16")))
                    } else {
                        if f72(v0.clone(), f10(Str::lit("Int32"))) {
                            Some(f10(Str::lit("int32")))
                        } else {
                            if f72(v0.clone(), f10(Str::lit("Int64"))) {
                                Some(f10(Str::lit("int64")))
                            } else {
                                if f72(v0.clone(), f10(Str::lit("Nat"))) {
                                    Some(f10(Str::lit("nat")))
                                } else {
                                    if f72(v0.clone(), f10(Str::lit("Ordering"))) {
                                        Some(f10(Str::lit("ordering")))
                                    } else {
                                        if f72(v0.clone(), f10(Str::lit("Prop"))) {
                                            Some(f10(Str::lit("prop")))
                                        } else {
                                            if f72(v0.clone(), f10(Str::lit("String"))) {
                                                Some(f10(Str::lit("string")))
                                            } else {
                                                if f72(v0.clone(), f10(Str::lit("Type"))) {
                                                    Some(f10(Str::lit("type")))
                                                } else {
                                                    if f72(v0.clone(), f10(Str::lit("UInt8"))) {
                                                        Some(f10(Str::lit("uint8")))
                                                    } else {
                                                        if f72(v0.clone(), f10(Str::lit("UInt16"))) {
                                                            Some(f10(Str::lit("uint16")))
                                                        } else {
                                                            if f72(v0.clone(), f10(Str::lit("UInt32"))) {
                                                                Some(f10(Str::lit("uint32")))
                                                            } else {
                                                                if f72(v0.clone(), f10(Str::lit("UInt64"))) {
                                                                    Some(f10(Str::lit("uint64")))
                                                                } else {
                                                                    if f72(v0.clone(), f10(Str::lit("Unit"))) {
                                                                        Some(f10(Str::lit("unit")))
                                                                    } else {
                                                                        if f72(v0.clone(), f10(Str::lit("ContractViolation"))) {
                                                                            Some(f10(Str::lit("contract_violation")))
                                                                        } else {
                                                                            if f72(v0, f10(Str::lit("ReasoningFailure"))) {
                                                                                Some(f10(Str::lit("reasoning_failure")))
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

pub fn f125(v0: Bytes, v1: List<(Bytes, Adt0)>) -> R<Adt0> {
    f4(List::cons((f10(Str::lit("kind")), Adt0::C2(v0)), v1))
}

pub fn f126(v0: Bytes, v1: Bytes) -> bool {
    let m863 = {
        let a860 = v0;
        let a861 = 0u64;
        let a862 = {
            let a859 = v1.clone();
            length_bytes(a859)
        };
        slice_bytes(a860, a861, a862)
    };
    match m863 {
        None => {
            false
        }
        Some(v2) => {
            let a864 = v2;
            let a865 = v1;
            equal(a864, a865)
        }
    }
}

pub fn f127(v0: Bytes, v1: u64) -> Bytes {
    f66(v0.clone(), v1, {
        let a867 = {
            let a866 = v0;
            length_bytes(a866)
        };
        let a868 = v1;
        nat_sub(a867, a868)
    })
}

pub fn f128(v0: Str, v1: Adt0) -> List<(Bytes, Adt0)> {
    List::cons((f10(v0), v1), List::<(Bytes, Adt0)>::nil())
}

pub fn f129(v0: Bytes, v1: List<Bytes>) -> bool {
    f175(Fn17::F176(v0), false, v1)
}

pub fn f130() -> List<Bytes> {
    List::cons(f10(Str::lit("List")), List::cons(f10(Str::lit("Option")), List::cons(f10(Str::lit("Result")), List::cons(f10(Str::lit("Set")), List::cons(f10(Str::lit("Map")), List::cons(f10(Str::lit("Fn")), List::<Bytes>::nil()))))))
}

pub fn f131(v0: Bytes, v1: Bytes) -> Bytes {
    let a869 = v0;
    let a870 = v1;
    append_bytes(a869, a870)
}

pub fn f132(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: u64) -> R<Adt5> {
    let v5: Bytes = f119(v0.clone(), v3);
    let v6: bool = {
        let a871 = f111(v0.clone(), v3);
        let a872 = 12u64;
        nat_eq(a871, a872)
    };
    if f120(v6, if f72(v5.clone(), f10(Str::lit("List"))) {
        true
    } else {
        if f72(v5.clone(), f10(Str::lit("Set"))) {
            true
        } else {
            f72(v5.clone(), f10(Str::lit("Option")))
        }
    }) {
        Ok(f116(v2, f14(f17(12u64, v4), v5, 0u64), {
            let a873 = v3;
            let a874 = 1u64;
            nat_add(a873, a874)?
        }, 2u64, Adt7::C1, {
            let a875 = v4;
            let a876 = 1u64;
            nat_add(a875, a876)?
        }))
    } else {
        if f120(v6, if f72(v5.clone(), f10(Str::lit("Result"))) {
            true
        } else {
            f72(v5.clone(), f10(Str::lit("Map")))
        }) {
            Ok(f116(v2, f14(f17(13u64, v4), v5, 0u64), {
                let a877 = v3;
                let a878 = 1u64;
                nat_add(a877, a878)?
            }, 2u64, Adt7::C1, {
                let a879 = v4;
                let a880 = 1u64;
                nat_add(a879, a880)?
            }))
        } else {
            if f120(v6, f72(v5.clone(), f10(Str::lit("Fn")))) {
                let a883 = f111(v0.clone(), {
                    let a881 = v3;
                    let a882 = 1u64;
                    nat_add(a881, a882)?
                });
                let a884 = 4u64;
                if nat_eq(a883, a884) {
                    f146(v0, v1, v2, f17(14u64, v4), {
                        let a885 = v3;
                        let a886 = 2u64;
                        nat_add(a885, a886)?
                    })
                } else {
                    Ok(f109(v0, v1, v2, {
                        let a887 = v3;
                        let a888 = 1u64;
                        nat_add(a887, a888)?
                    }, f10(Str::lit("expected `(` before the parameter types"))))
                }
            } else {
                let v7: u64 = {
                    let a891 = f111(v0.clone(), {
                        let a889 = v3;
                        let a890 = 1u64;
                        nat_add(a889, a890)?
                    });
                    let a892 = 9u64;
                    if nat_eq(a891, a892) {
                        3u64
                    } else {
                        1u64
                    }
                };
                let v8: bool = f148(v0.clone(), {
                    let a893 = v3;
                    let a894 = v7;
                    nat_add(a893, a894)?
                }, f10(Str::lit("*")));
                if f120(v6, f120(!v8, f120(!f126(v5.clone(), f10(Str::lit("'"))), !f177(v5)))) {
                    let v9: Adt12 = f112(v0.clone(), v1, v3)?;
                    let m896 = match v9.clone() {
                        Adt12::C0(_, _, h895) => {
                            h895
                        }
                    };
                    match m896 {
                        None => {
                            f147(v0, v1, v2, f137(f17(16u64, v4), match v9.clone() {
                                Adt12::C0(h898, _, _) => {
                                    (*h898).clone()
                                }
                            }, Adt0::C5), match v9 {
                                Adt12::C0(_, h899, _) => {
                                    h899
                                }
                            })
                        }
                        Some(_) => {
                            Ok(f113(v2, match v9 {
                                Adt12::C0(_, _, h897) => {
                                    h897
                                }
                            }))
                        }
                    }
                } else {
                    Ok(f116(v2, f17(17u64, v4), v3, 2u64, Adt7::C1, {
                        let a900 = v4;
                        let a901 = 1u64;
                        nat_add(a900, a901)?
                    }))
                }
            }
        }
    }
}

pub fn f133(v0: List<Adt2>, v1: u64) -> R<Bytes> {
    let m902 = f30(v0, v1);
    match m902 {
        None => {
            Ok(f179(Str::lit("the end of the text")))
        }
        Some(v2) => {
            f178(match v2 {
                Adt2::C0(h903, _, _) => {
                    (*h903).clone()
                }
            })
        }
    }
}

pub fn f134(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: u64) -> R<Adt5> {
    let v5: u64 = f111(v0.clone(), v3);
    let v6: Bytes = f119(v0.clone(), v3);
    let a904 = v5;
    let a905 = 5u64;
    if nat_eq(a904, a905) {
        Ok(f114(v2, v3, f125(f10(Str::lit("unit")), List::<(Bytes, Adt0)>::nil())?))
    } else {
        let a906 = v5;
        let a907 = 12u64;
        if nat_eq(a906, a907) {
            let v7: Bytes = if f126(v6.clone(), f10(Str::lit("-"))) {
                f127(v6.clone(), 1u64)
            } else {
                v6.clone()
            };
            if f120(f122(v7)?, {
                let a910 = f111(v0.clone(), {
                    let a908 = v3;
                    let a909 = 1u64;
                    nat_add(a908, a909)?
                });
                let a911 = 7u64;
                nat_eq(a910, a911)
            }) {
                f180(v0, v1, v2, v3, v6)
            } else {
                let v8: bool = f120(f72(v6.clone(), f10(Str::lit("let"))), f148(v0.clone(), {
                    let a912 = v3;
                    let a913 = 2u64;
                    nat_add(a912, a913)?
                }, f10(Str::lit("name"))));
                let v9: Bytes = if f120({
                    let a916 = f111(v0.clone(), {
                        let a914 = v3;
                        let a915 = 1u64;
                        nat_add(a914, a915)?
                    });
                    let a917 = 0u64;
                    nat_eq(a916, a917)
                }, !v8) {
                    f10(Str::lit(""))
                } else {
                    v6
                };
                f181(v0, v1, v2, v3, v4, v9)
            }
        } else {
            f149(v2, f17(47u64, v4), v3)
        }
    }
}

pub fn f135(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: Bytes) -> R<Adt5> {
    let v5: u64 = f18(v0, v1, v3);
    if f72(v4.clone(), f10(Str::lit("true"))) {
        Ok(f114(v2, {
            let a918 = v3;
            let a919 = 1u64;
            nat_add(a918, a919)?
        }, f125(f10(Str::lit("bool")), f128(Str::lit("value"), Adt0::C0(true)))?))
    } else {
        if f72(v4.clone(), f10(Str::lit("false"))) {
            Ok(f114(v2, {
                let a920 = v3;
                let a921 = 1u64;
                nat_add(a920, a921)?
            }, f125(f10(Str::lit("bool")), f128(Str::lit("value"), Adt0::C0(false)))?))
        } else {
            if f122(v4.clone())? {
                if f120({
                    let a923 = 1u64;
                    let a924 = {
                        let a922 = v4.clone();
                        length_bytes(a922)
                    };
                    nat_lt(a923, a924)
                }, f126(v4.clone(), f10(Str::lit("0")))) {
                    Ok(f144(v2, v5, f131(f182(v4), f10(Str::lit(" has a leading zero")))))
                } else {
                    Ok(f114(v2, {
                        let a925 = v3;
                        let a926 = 1u64;
                        nat_add(a925, a926)?
                    }, f125(f10(Str::lit("nat")), f128(Str::lit("value"), f6(v4)))?))
                }
            } else {
                if f126(v4.clone(), f10(Str::lit("0x"))) {
                    if f183(f127(v4.clone(), 2u64))? {
                        Ok(f114(v2, {
                            let a927 = v3;
                            let a928 = 1u64;
                            nat_add(a927, a928)?
                        }, f125(f10(Str::lit("bytes")), f128(Str::lit("hex"), f6(f127(v4, 2u64))))?))
                    } else {
                        Ok(f144(v2, v5, f10(Str::lit("a byte string is `0x` and an even number of lower-case hexadecimal digits"))))
                    }
                } else {
                    if f184(v4.clone())? {
                        Ok(f114(v2, {
                            let a929 = v3;
                            let a930 = 1u64;
                            nat_add(a929, a930)?
                        }, f125(f10(Str::lit("var")), f128(Str::lit("name"), f6(v4)))?))
                    } else {
                        Ok(f144(v2, v5, if f129(v4.clone(), f185()) {
                            f131(f131(f131(f182(v4.clone()), f10(Str::lit(" is a keyword; write `var{name: "))), v4), f10(Str::lit("}` for a variable of that name")))
                        } else {
                            f131(f182(v4), f10(Str::lit(" is not a term")))
                        }))
                    }
                }
            }
        }
    }
}

pub fn f136(v0: List<Adt2>, v1: u64, v2: u64, v3: Bytes) -> R<Adt12> {
    let v4: Bytes = f119(v0.clone(), v2);
    if f120({
        let a931 = f111(v0.clone(), v2);
        let a932 = 12u64;
        nat_eq(a931, a932)
    }, f121(v4.clone())?) {
        Ok(Adt12::C0(std::rc::Rc::new(f6(v4)), {
            let a933 = v2;
            let a934 = 1u64;
            nat_add(a933, a934)?
        }, None::<Adt1>))
    } else {
        Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), v2, f186(f18(v0.clone(), v1, v2), f131(f131(f131(f10(Str::lit("expected ")), v3), f10(Str::lit(", found "))), f133(v0, v2)?))))
    }
}

pub fn f137(v0: Adt6, v1: Adt0, v2: Adt0) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h935, _, _, _, _, _, _, _, _, _, _, _) => {
            h935
        }
    }, match v0.clone() {
        Adt6::C0(_, h936, _, _, _, _, _, _, _, _, _, _) => {
            h936
        }
    }, match v0.clone() {
        Adt6::C0(_, _, h937, _, _, _, _, _, _, _, _, _) => {
            h937
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, h938, _, _, _, _, _, _, _, _) => {
            h938
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, h939, _, _, _, _, _, _, _) => {
            h939
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h940, _, _, _, _, _, _) => {
            (*h940).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h941, _, _, _, _, _) => {
            h941
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h942, _, _, _, _) => {
            h942
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, h943, _, _, _) => {
            h943
        }
    }, std::rc::Rc::new(v1), std::rc::Rc::new(v2), match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h944) => {
            h944
        }
    })
}

pub fn f138(v0: List<Adt2>, v1: u64, v2: u64, v3: u64) -> R<Adt13> {
    let (h945, _) = f187(Fn18::F188(v1, v0.clone()), {
        let a949 = {
            let a947 = {
                let a946 = v0;
                length_list(a946)
            };
            let a948 = 4u64;
            nat_mul(a947, a948)?
        };
        let a950 = 8u64;
        nat_add(a949, a950)?
    }, Adt13::C0(v2, v3, 0u64, List::<Adt14>::nil(), std::rc::Rc::new(Adt0::C5), None::<Adt1>))?;
    Ok(h945)
}

pub fn f139(v0: List<Adt2>, _: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let a951 = f111(v0, v4);
    let a952 = 3u64;
    if nat_eq(a951, a952) {
        Ok(f114(v2, {
            let a953 = v4;
            let a954 = 1u64;
            nat_add(a953, a954)?
        }, f12(match v3 {
            Adt6::C0(_, _, _, _, _, _, _, h955, _, _, _, _) => {
                h955
            }
        })))
    } else {
        f145(v2, v3, v4)
    }
}

pub fn f140(v0: Adt6, v1: (u64, u64), v2: u64) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h956, _, _, _, _, _, _, _, _, _, _, _) => {
            h956
        }
    }, match v0.clone() {
        Adt6::C0(_, h957, _, _, _, _, _, _, _, _, _, _) => {
            h957
        }
    }, match v0.clone() {
        Adt6::C0(_, _, h958, _, _, _, _, _, _, _, _, _) => {
            h958
        }
    }, v2, match v0.clone() {
        Adt6::C0(_, _, _, _, h959, _, _, _, _, _, _, _) => {
            h959
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h960, _, _, _, _, _, _) => {
            (*h960).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h961, _, _, _, _, _) => {
            h961
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h962, _, _, _, _) => {
            h962
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, h963, _, _, _) => {
            h963
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, h964, _, _) => {
            (*h964).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, h965, _) => {
            (*h965).clone()
        }
    }), List::cons(v1, match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h966) => {
            h966
        }
    }))
}

pub fn f141(v0: Adt6, v1: Adt0) -> Adt6 {
    Adt6::C0(match v0.clone() {
        Adt6::C0(h967, _, _, _, _, _, _, _, _, _, _, _) => {
            h967
        }
    }, match v0.clone() {
        Adt6::C0(_, h968, _, _, _, _, _, _, _, _, _, _) => {
            h968
        }
    }, match v0.clone() {
        Adt6::C0(_, _, h969, _, _, _, _, _, _, _, _, _) => {
            h969
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, h970, _, _, _, _, _, _, _, _) => {
            h970
        }
    }, match v0.clone() {
        Adt6::C0(_, _, _, _, h971, _, _, _, _, _, _, _) => {
            h971
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, h972, _, _, _, _, _, _) => {
            (*h972).clone()
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, h973, _, _, _, _, _) => {
            h973
        }
    }, List::cons(v1, match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h974, _, _, _, _) => {
            h974
        }
    }), match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, h975, _, _, _) => {
            h975
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, h976, _, _) => {
            (*h976).clone()
        }
    }), std::rc::Rc::new(match v0.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, h977, _) => {
            (*h977).clone()
        }
    }), match v0 {
        Adt6::C0(_, _, _, _, _, _, _, _, _, _, _, h978) => {
            h978
        }
    })
}

pub fn f142(v0: List<Adt2>, v1: u64) -> u64 {
    let a979 = v1;
    let a980 = 0u64;
    if nat_eq(a979, a980) {
        0u64
    } else {
        let m983 = f30(v0, {
            let a981 = v1;
            let a982 = 1u64;
            nat_sub(a981, a982)
        });
        match m983 {
            None => {
                0u64
            }
            Some(v2) => {
                match v2 {
                    Adt2::C0(_, _, h984) => {
                        h984
                    }
                }
            }
        }
    }
}

pub fn f143(v0: List<(Bytes, Adt0)>, v1: Bytes) -> bool {
    f189(Fn19::F190(v1), false, v0)
}

pub fn f144(v0: Adt5, v1: u64, v2: Bytes) -> Adt5 {
    Adt5::C0(match v0.clone() {
        Adt5::C0(h985, _, _, _, _, _, _, _, _) => {
            h985
        }
    }, match v0.clone() {
        Adt5::C0(_, h986, _, _, _, _, _, _, _) => {
            h986
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt5::C0(_, _, h987, _, _, _, _, _, _) => {
            (*h987).clone()
        }
    }), 9u64, match v0.clone() {
        Adt5::C0(_, _, _, _, h988, _, _, _, _) => {
            h988
        }
    }, std::rc::Rc::new(match v0.clone() {
        Adt5::C0(_, _, _, _, _, h989, _, _, _) => {
            (*h989).clone()
        }
    }), match v0.clone() {
        Adt5::C0(_, _, _, _, _, _, h990, _, _) => {
            h990
        }
    }, f186(v1, v2), match v0 {
        Adt5::C0(_, _, _, _, _, _, _, _, h991) => {
            h991
        }
    })
}

pub fn f145(v0: Adt5, v1: Adt6, v2: u64) -> R<Adt5> {
    Ok(f116(v0, v1.clone(), v2, 2u64, Adt7::C1, {
        let a993 = match v1 {
            Adt6::C0(_, _, h992, _, _, _, _, _, _, _, _, _) => {
                h992
            }
        };
        let a994 = 1u64;
        nat_add(a993, a994)?
    }))
}

pub fn f146(v0: List<Adt2>, _: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let a995 = f111(v0, v4);
    let a996 = 5u64;
    if nat_eq(a995, a996) {
        f145(v2, f15(v3, 1u64), {
            let a997 = v4;
            let a998 = 1u64;
            nat_add(a997, a998)?
        })
    } else {
        f145(v2, v3, v4)
    }
}

pub fn f147(v0: List<Adt2>, _: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let a999 = f111(v0, v4);
    let a1000 = 5u64;
    if nat_eq(a999, a1000) {
        Ok(f114(v2, v4, f125(f10(Str::lit("named")), f5(Str::lit("member"), match v3.clone() {
            Adt6::C0(_, _, _, _, _, _, _, _, _, h1001, _, _) => {
                (*h1001).clone()
            }
        }, Str::lit("arguments"), f12(match v3 {
            Adt6::C0(_, _, _, _, _, _, _, h1002, _, _, _, _) => {
                h1002
            }
        })))?))
    } else {
        f145(v2, v3, v4)
    }
}

pub fn f148(v0: List<Adt2>, v1: u64, v2: Bytes) -> bool {
    f120({
        let a1003 = f111(v0.clone(), v1);
        let a1004 = 12u64;
        nat_eq(a1003, a1004)
    }, f72(f119(v0, v1), v2))
}

pub fn f149(v0: Adt5, v1: Adt6, v2: u64) -> R<Adt5> {
    Ok(f116(v0, v1.clone(), v2, 3u64, Adt7::C0, {
        let a1006 = match v1 {
            Adt6::C0(_, _, h1005, _, _, _, _, _, _, _, _, _) => {
                h1005
            }
        };
        let a1007 = 1u64;
        nat_add(a1006, a1007)?
    }))
}

pub fn f150(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let a1008 = f111(v0.clone(), v4);
    let a1009 = 4u64;
    if nat_eq(a1008, a1009) {
        f191(v2, v3, {
            let a1010 = v4;
            let a1011 = 1u64;
            nat_add(a1010, a1011)?
        })
    } else {
        let m1013 = match v3.clone() {
            Adt6::C0(_, _, _, _, _, _, _, h1012, _, _, _, _) => {
                h1012
            }
        };
        match m1013.uncons() {
            None => {
                Ok(f109(v0, v1, v2, v4, f10(Str::lit("a function takes at least one parameter"))))
            }
            Some((_, _)) => {
                if f148(v0.clone(), v4, f10(Str::lit("=>"))) {
                    f149(v2, f15(v3, 1u64), {
                        let a1014 = v4;
                        let a1015 = 1u64;
                        nat_add(a1014, a1015)?
                    })
                } else {
                    Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `=>`"))))
                }
            }
        }
    }
}

pub fn f151(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let v5: Bytes = match v3.clone() {
        Adt6::C0(_, _, _, _, h1016, _, _, _, _, _, _, _) => {
            h1016
        }
    };
    let a1018 = {
        let a1017 = v5.clone();
        length_bytes(a1017)
    };
    let a1019 = 0u64;
    if if nat_eq(a1018, a1019) {
        let a1020 = f111(v0.clone(), v4);
        let a1021 = 5u64;
        nat_eq(a1020, a1021)
    } else {
        f148(v0.clone(), v4, v5)
    } {
        f192(v0, v1, v2, v3, v4)
    } else {
        let a1022 = f111(v0, v4);
        let a1023 = 99u64;
        if nat_eq(a1022, a1023) {
            Ok(f144(v2, v1, f10(Str::lit("expected `)`"))))
        } else {
            f149(v2, v3, v4)
        }
    }
}

pub fn f152(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6) -> R<Adt5> {
    let v4: u64 = match v2.clone() {
        Adt5::C0(h1024, _, _, _, _, _, _, _, _) => {
            h1024
        }
    };
    let v5: u64 = match v3.clone() {
        Adt6::C0(h1025, _, _, _, _, _, _, _, _, _, _, _) => {
            h1025
        }
    };
    let v6: Adt6 = f137(v3.clone(), match v3.clone() {
        Adt6::C0(_, _, _, _, _, _, _, _, _, h1026, _, _) => {
            (*h1026).clone()
        }
    }, match v2.clone() {
        Adt5::C0(_, _, h1027, _, _, _, _, _, _) => {
            (*h1027).clone()
        }
    });
    let a1028 = v5;
    let a1029 = 41u64;
    if nat_eq(a1028, a1029) {
        Ok(f114(v2.clone(), v4, f125(f10(Str::lit("function_ref")), f193(f128(Str::lit("function"), match v3 {
            Adt6::C0(_, _, _, _, _, _, _, _, _, h1030, _, _) => {
                (*h1030).clone()
            }
        }), match v2 {
            Adt5::C0(_, _, h1031, _, _, _, _, _, _) => {
                (*h1031).clone()
            }
        }))?))
    } else {
        let a1032 = v5;
        let a1033 = 42u64;
        if nat_eq(a1032, a1033) {
            let a1034 = f111(v0.clone(), v4);
            let a1035 = 0u64;
            if nat_eq(a1034, a1035) {
                f153(v0, v1, v2, f15(v6, 1u64), {
                    let a1036 = v4;
                    let a1037 = 1u64;
                    nat_add(a1036, a1037)?
                })
            } else {
                Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `{` before the fields"))))
            }
        } else {
            f151(v0, v1, v2, f15(v6, 1u64), v4)
        }
    }
}

pub fn f153(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let a1038 = f111(v0.clone(), v4);
    let a1039 = 1u64;
    if nat_eq(a1038, a1039) {
        Ok(f114(v2, {
            let a1040 = v4;
            let a1041 = 1u64;
            nat_add(a1040, a1041)?
        }, f125(f10(Str::lit("record")), f193(f5(Str::lit("type"), match v3.clone() {
            Adt6::C0(_, _, _, _, _, _, _, _, _, h1042, _, _) => {
                (*h1042).clone()
            }
        }, Str::lit("fields"), f12(match v3.clone() {
            Adt6::C0(_, _, _, _, _, _, _, h1043, _, _, _, _) => {
                h1043
            }
        })), match v3 {
            Adt6::C0(_, _, _, _, _, _, _, _, _, _, h1044, _) => {
                (*h1044).clone()
            }
        }))?))
    } else {
        let v5: Adt12 = f136(v0.clone(), v1, v4, f10(Str::lit("a field name")))?;
        let m1046 = match v5.clone() {
            Adt12::C0(_, _, h1045) => {
                h1045
            }
        };
        match m1046 {
            None => {
                let a1049 = f111(v0.clone(), match v5.clone() {
                    Adt12::C0(_, h1048, _) => {
                        h1048
                    }
                });
                let a1050 = 8u64;
                if nat_eq(a1049, a1050) {
                    f149(v2, f14(v3, {
                        let m1052 = f85(match v5.clone() {
                            Adt12::C0(h1051, _, _) => {
                                (*h1051).clone()
                            }
                        });
                        match m1052 {
                            None => {
                                f10(Str::lit(""))
                            }
                            Some(v7) => {
                                v7
                            }
                        }
                    }, 0u64), {
                        let a1054 = match v5 {
                            Adt12::C0(_, h1053, _) => {
                                h1053
                            }
                        };
                        let a1055 = 1u64;
                        nat_add(a1054, a1055)?
                    })
                } else {
                    Ok(f109(v0, v1, v2, match v5 {
                        Adt12::C0(_, h1056, _) => {
                            h1056
                        }
                    }, f10(Str::lit("expected `:=` after a field name"))))
                }
            }
            Some(_) => {
                Ok(f113(v2, match v5 {
                    Adt12::C0(_, _, h1047) => {
                        h1047
                    }
                }))
            }
        }
    }
}

pub fn f154(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let v5: u64 = f111(v0.clone(), v4);
    let a1057 = v5;
    let a1058 = 7u64;
    if nat_eq(a1057, a1058) {
        f145(v2, f15(v3, 1u64), {
            let a1059 = v4;
            let a1060 = 1u64;
            nat_add(a1059, a1060)?
        })
    } else {
        let a1061 = v5;
        let a1062 = 99u64;
        if if nat_eq(a1061, a1062) {
            true
        } else {
            let a1063 = v5;
            let a1064 = 5u64;
            nat_eq(a1063, a1064)
        } {
            Ok(f109(v0, v1, v2, v4, f10(Str::lit("expected `:` and the result type"))))
        } else {
            f149(v2, v3, v4)
        }
    }
}

pub fn f155(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    if f148(v0.clone(), v4, f10(Str::lit("|"))) {
        let v5: Adt12 = f112(v0.clone(), v1, {
            let a1065 = v4;
            let a1066 = 1u64;
            nat_add(a1065, a1066)?
        })?;
        let m1068 = match v5.clone() {
            Adt12::C0(_, _, h1067) => {
                h1067
            }
        };
        match m1068 {
            None => {
                let v7: Adt15 = {
                    let (h1070, _) = f194(Fn20::F195(v1, v0.clone()), {
                        let a1072 = {
                            let a1071 = v0;
                            length_list(a1071)
                        };
                        let a1073 = 2u64;
                        nat_add(a1072, a1073)?
                    }, Adt15::C0(List::<Adt0>::nil(), match v5.clone() {
                        Adt12::C0(_, h1074, _) => {
                            h1074
                        }
                    }, true, None::<Adt1>))?;
                    h1070
                };
                let m1076 = match v7.clone() {
                    Adt15::C0(_, _, _, h1075) => {
                        h1075
                    }
                };
                match m1076 {
                    None => {
                        f149(v2, f16(f15(v3.clone(), 1u64), match v3.clone() {
                            Adt6::C0(_, _, _, _, _, h1078, _, _, _, _, _, _) => {
                                (*h1078).clone()
                            }
                        }, match v3 {
                            Adt6::C0(_, _, _, _, _, _, h1079, _, _, _, _, _) => {
                                h1079
                            }
                        }, f5(Str::lit("constructor"), match v5 {
                            Adt12::C0(h1080, _, _) => {
                                (*h1080).clone()
                            }
                        }, Str::lit("binders"), f12(match v7.clone() {
                            Adt15::C0(h1081, _, _, _) => {
                                h1081
                            }
                        }))), {
                            let a1083 = match v7 {
                                Adt15::C0(_, h1082, _, _) => {
                                    h1082
                                }
                            };
                            let a1084 = 1u64;
                            nat_add(a1083, a1084)?
                        })
                    }
                    Some(_) => {
                        Ok(f113(v2, match v7 {
                            Adt15::C0(_, _, _, h1077) => {
                                h1077
                            }
                        }))
                    }
                }
            }
            Some(_) => {
                Ok(f113(v2, match v5 {
                    Adt12::C0(_, _, h1069) => {
                        h1069
                    }
                }))
            }
        }
    } else {
        let m1086 = match v3.clone() {
            Adt6::C0(_, _, _, _, _, _, _, h1085, _, _, _, _) => {
                h1085
            }
        };
        match m1086.uncons() {
            None => {
                Ok(f109(v0, v1, v2, v4, f10(Str::lit("a match has at least one `| \u{2026}` branch"))))
            }
            Some((_, _)) => {
                Ok(f114(v2, v4, f125(f10(Str::lit("match")), f5(Str::lit("scrutinee"), match v3.clone() {
                    Adt6::C0(_, _, _, _, _, _, _, _, _, h1087, _, _) => {
                        (*h1087).clone()
                    }
                }, Str::lit("branches"), f12(match v3 {
                    Adt6::C0(_, _, _, _, _, _, _, h1088, _, _, _, _) => {
                        h1088
                    }
                })))?))
            }
        }
    }
}

pub fn f156(v0: Bytes) -> Option<Bytes> {
    if f72(v0.clone(), f10(Str::lit("+"))) {
        Some(f10(Str::lit("add")))
    } else {
        if f72(v0.clone(), f10(Str::lit("="))) {
            Some(f10(Str::lit("eq")))
        } else {
            if f72(v0.clone(), f10(Str::lit("<="))) {
                Some(f10(Str::lit("le")))
            } else {
                if f72(v0.clone(), f10(Str::lit("<"))) {
                    Some(f10(Str::lit("lt")))
                } else {
                    if f72(v0.clone(), f10(Str::lit("=?"))) {
                        Some(f10(Str::lit("beq")))
                    } else {
                        if f72(v0.clone(), f10(Str::lit("<=?"))) {
                            Some(f10(Str::lit("ble")))
                        } else {
                            if f72(v0.clone(), f10(Str::lit("<?"))) {
                                Some(f10(Str::lit("blt")))
                            } else {
                                if f72(v0.clone(), f10(Str::lit("&&"))) {
                                    Some(f10(Str::lit("and")))
                                } else {
                                    if f72(v0.clone(), f10(Str::lit("||"))) {
                                        Some(f10(Str::lit("or")))
                                    } else {
                                        if f72(v0.clone(), f10(Str::lit("/\\"))) {
                                            Some(f10(Str::lit("prop_and")))
                                        } else {
                                            if f72(v0.clone(), f10(Str::lit("<->"))) {
                                                Some(f10(Str::lit("iff")))
                                            } else {
                                                if f72(v0, f10(Str::lit("->"))) {
                                                    Some(f10(Str::lit("implies")))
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

pub fn f157(v0: (List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)) -> R<Option<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>> {
    let v1: List<List<(Bytes, Adt0)>> = {
        let (h1089, _) = v0;
        h1089
    };
    let v2: List<List<(Bytes, Adt0)>> = {
        let (_, h1090) = v0;
        h1090
    };
    let m1091 = v1;
    match m1091.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Adt0)>>, List<List<(Bytes, Adt0)>>)>)
        }
        Some((v3, v4)) => {
            let m1092 = v4;
            match m1092.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Adt0)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f196(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f158(v0: Bytes, v1: u64, v2: Adt9) -> R<Adt9> {
    let v3: u64 = match v2.clone() {
        Adt9::C0(h1093, _, _, _) => {
            h1093
        }
    };
    let m1096 = f60(v0.clone(), {
        let a1094 = v3;
        let a1095 = 1u64;
        nat_add(a1094, a1095)?
    });
    match m1096 {
        None => {
            Ok(Adt9::C0(v1, match v2 {
                Adt9::C0(_, h1097, _, _) => {
                    h1097
                }
            }, false, None::<Adt1>))
        }
        Some(v4) => {
            let a1098 = v4;
            let a1099 = 34u8;
            if equal(a1098, a1099) {
                Ok(f162(v2, {
                    let a1100 = v3;
                    let a1101 = 2u64;
                    nat_add(a1100, a1101)?
                }, f64(Str::lit("\""))))
            } else {
                let a1102 = v4;
                let a1103 = 92u8;
                if equal(a1102, a1103) {
                    Ok(f162(v2, {
                        let a1104 = v3;
                        let a1105 = 2u64;
                        nat_add(a1104, a1105)?
                    }, f64(Str::lit("\\"))))
                } else {
                    let a1106 = v4;
                    let a1107 = 47u8;
                    if equal(a1106, a1107) {
                        Ok(f162(v2, {
                            let a1108 = v3;
                            let a1109 = 2u64;
                            nat_add(a1108, a1109)?
                        }, f64(Str::lit("/"))))
                    } else {
                        let a1110 = v4;
                        let a1111 = 98u8;
                        if equal(a1110, a1111) {
                            Ok(f162(v2, {
                                let a1112 = v3;
                                let a1113 = 2u64;
                                nat_add(a1112, a1113)?
                            }, f197(8u64)))
                        } else {
                            let a1114 = v4;
                            let a1115 = 102u8;
                            if equal(a1114, a1115) {
                                Ok(f162(v2, {
                                    let a1116 = v3;
                                    let a1117 = 2u64;
                                    nat_add(a1116, a1117)?
                                }, f197(12u64)))
                            } else {
                                let a1118 = v4;
                                let a1119 = 110u8;
                                if equal(a1118, a1119) {
                                    Ok(f162(v2, {
                                        let a1120 = v3;
                                        let a1121 = 2u64;
                                        nat_add(a1120, a1121)?
                                    }, f197(10u64)))
                                } else {
                                    let a1122 = v4;
                                    let a1123 = 114u8;
                                    if equal(a1122, a1123) {
                                        Ok(f162(v2, {
                                            let a1124 = v3;
                                            let a1125 = 2u64;
                                            nat_add(a1124, a1125)?
                                        }, f197(13u64)))
                                    } else {
                                        let a1126 = v4;
                                        let a1127 = 116u8;
                                        if equal(a1126, a1127) {
                                            Ok(f162(v2, {
                                                let a1128 = v3;
                                                let a1129 = 2u64;
                                                nat_add(a1128, a1129)?
                                            }, f197(9u64)))
                                        } else {
                                            let a1130 = v4;
                                            let a1131 = 117u8;
                                            if equal(a1130, a1131) {
                                                f198(v0, v2)
                                            } else {
                                                let a1132 = v4;
                                                let a1133 = 85u8;
                                                if equal(a1132, a1133) {
                                                    f199(v0, v2)
                                                } else {
                                                    Ok(f160(v2, v3, f200(f200(f64(Str::lit("`\\")), f66(v0.clone(), {
                                                        let a1134 = v3;
                                                        let a1135 = 1u64;
                                                        nat_add(a1134, a1135)?
                                                    }, f201(v0, {
                                                        let a1136 = v3;
                                                        let a1137 = 1u64;
                                                        nat_add(a1136, a1137)?
                                                    })?)), f64(Str::lit("` is not an escape")))))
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

pub fn f159(v0: Bytes, v1: u64) -> R<u64> {
    let m1138 = f60(v0, v1);
    match m1138 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a1183 = {
                let a1159 = {
                    let a1147 = {
                        let a1141 = {
                            let a1139 = v3;
                            let a1140 = 128u8;
                            fixed_u8::bit_and(a1139, a1140)
                        };
                        let a1142 = 128u8;
                        if equal(a1141, a1142) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a1148 = {
                        let a1145 = {
                            let a1143 = v3;
                            let a1144 = 64u8;
                            fixed_u8::bit_and(a1143, a1144)
                        };
                        let a1146 = 64u8;
                        if equal(a1145, a1146) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1147, a1148)?
                };
                let a1160 = {
                    let a1157 = {
                        let a1151 = {
                            let a1149 = v3;
                            let a1150 = 32u8;
                            fixed_u8::bit_and(a1149, a1150)
                        };
                        let a1152 = 32u8;
                        if equal(a1151, a1152) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a1158 = {
                        let a1155 = {
                            let a1153 = v3;
                            let a1154 = 16u8;
                            fixed_u8::bit_and(a1153, a1154)
                        };
                        let a1156 = 16u8;
                        if equal(a1155, a1156) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1157, a1158)?
                };
                nat_add(a1159, a1160)?
            };
            let a1184 = {
                let a1181 = {
                    let a1169 = {
                        let a1163 = {
                            let a1161 = v3;
                            let a1162 = 8u8;
                            fixed_u8::bit_and(a1161, a1162)
                        };
                        let a1164 = 8u8;
                        if equal(a1163, a1164) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a1170 = {
                        let a1167 = {
                            let a1165 = v3;
                            let a1166 = 4u8;
                            fixed_u8::bit_and(a1165, a1166)
                        };
                        let a1168 = 4u8;
                        if equal(a1167, a1168) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1169, a1170)?
                };
                let a1182 = {
                    let a1179 = {
                        let a1173 = {
                            let a1171 = v3;
                            let a1172 = 2u8;
                            fixed_u8::bit_and(a1171, a1172)
                        };
                        let a1174 = 2u8;
                        if equal(a1173, a1174) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a1180 = {
                        let a1177 = {
                            let a1175 = v3;
                            let a1176 = 1u8;
                            fixed_u8::bit_and(a1175, a1176)
                        };
                        let a1178 = 1u8;
                        if equal(a1177, a1178) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1179, a1180)?
                };
                nat_add(a1181, a1182)?
            };
            nat_add(a1183, a1184)
        }
    }
}

pub fn f160(v0: Adt9, v1: u64, v2: Bytes) -> Adt9 {
    Adt9::C0(match v0.clone() {
        Adt9::C0(h1185, _, _, _) => {
            h1185
        }
    }, match v0 {
        Adt9::C0(_, h1186, _, _) => {
            h1186
        }
    }, false, Some(f63(v1, v2)))
}

pub fn f161(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1187, _) = f81(Fn12::F202(v1, v0), {
        let a1188 = v1;
        let a1189 = v2;
        nat_sub(a1188, a1189)
    }, v2)?;
    Ok(h1187)
}

pub fn f162(v0: Adt9, v1: u64, v2: Bytes) -> Adt9 {
    Adt9::C0(v1, List::cons(v2, match v0 {
        Adt9::C0(_, h1190, _, _) => {
            h1190
        }
    }), false, None::<Adt1>)
}

pub fn f163(v0: List<Bytes>) -> Option<List<Bytes>> {
    let m1191 = v0.clone();
    match m1191.uncons() {
        None => {
            None::<List<Bytes>>
        }
        Some((_, v2)) => {
            let m1192 = v2;
            match m1192.uncons() {
                None => {
                    None::<List<Bytes>>
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f203(Fn21::F204, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m1194 = {
                        let (h1193, _) = v5;
                        h1193
                    };
                    match m1194 {
                        None => {
                            Some(f80({
                                let (_, h1196) = v5;
                                h1196
                            }))
                        }
                        Some(v6) => {
                            Some(f80(List::cons(v6, {
                                let (_, h1195) = v5;
                                h1195
                            })))
                        }
                    }
                }
            }
        }
    }
}

pub fn f164(v0: Bytes, v1: u64) -> R<bool> {
    let a1197 = 0u64;
    let a1198 = f39(v0.clone(), v1)?;
    if nat_lt(a1197, a1198) {
        Ok(true)
    } else {
        Ok(f205(v0, v1))
    }
}

pub fn f165(v0: List<Adt2>, v1: u64) -> u64 {
    let m1199 = f30(v0, v1);
    match m1199 {
        None => {
            99u64
        }
        Some(v2) => {
            f206(match v2 {
                Adt2::C0(h1200, _, _) => {
                    (*h1200).clone()
                }
            })
        }
    }
}

pub fn f166(v0: Adt0, v1: Option<Adt0>, v2: Bytes) -> R<Adt7> {
    let m1201 = v1;
    match m1201 {
        None => {
            Ok(Adt7::C5)
        }
        Some(v3) => {
            let m1202 = f24(f48(v0.clone(), v3)?, f10(Str::lit("properties")));
            match m1202 {
                None => {
                    Ok(Adt7::C5)
                }
                Some(v4) => {
                    let m1203 = f24(v4, v2);
                    match m1203 {
                        None => {
                            Ok(Adt7::C5)
                        }
                        Some(v5) => {
                            f49(v0, v5)
                        }
                    }
                }
            }
        }
    }
}

pub fn f167(v0: List<Adt2>, v1: u64) -> Bytes {
    let m1204 = f30(v0, v1);
    match m1204 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            f207(match v2 {
                Adt2::C0(h1205, _, _) => {
                    (*h1205).clone()
                }
            })
        }
    }
}

pub fn f168(v0: u64) -> bool {
    let a1206 = 64u64;
    let a1207 = v0;
    if if nat_lt(a1206, a1207) {
        let a1208 = v0;
        let a1209 = 91u64;
        nat_lt(a1208, a1209)
    } else {
        false
    } {
        true
    } else {
        let a1210 = 96u64;
        let a1211 = v0;
        if if nat_lt(a1210, a1211) {
            let a1212 = v0;
            let a1213 = 123u64;
            nat_lt(a1212, a1213)
        } else {
            false
        } {
            true
        } else {
            let a1214 = v0;
            let a1215 = 95u64;
            nat_eq(a1214, a1215)
        }
    }
}

pub fn f169(v0: Bytes, v1: u64) -> R<u64> {
    let m1216 = f60(v0, v1);
    match m1216 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a1261 = {
                let a1237 = {
                    let a1225 = {
                        let a1219 = {
                            let a1217 = v3;
                            let a1218 = 128u8;
                            fixed_u8::bit_and(a1217, a1218)
                        };
                        let a1220 = 128u8;
                        if equal(a1219, a1220) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a1226 = {
                        let a1223 = {
                            let a1221 = v3;
                            let a1222 = 64u8;
                            fixed_u8::bit_and(a1221, a1222)
                        };
                        let a1224 = 64u8;
                        if equal(a1223, a1224) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1225, a1226)?
                };
                let a1238 = {
                    let a1235 = {
                        let a1229 = {
                            let a1227 = v3;
                            let a1228 = 32u8;
                            fixed_u8::bit_and(a1227, a1228)
                        };
                        let a1230 = 32u8;
                        if equal(a1229, a1230) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a1236 = {
                        let a1233 = {
                            let a1231 = v3;
                            let a1232 = 16u8;
                            fixed_u8::bit_and(a1231, a1232)
                        };
                        let a1234 = 16u8;
                        if equal(a1233, a1234) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1235, a1236)?
                };
                nat_add(a1237, a1238)?
            };
            let a1262 = {
                let a1259 = {
                    let a1247 = {
                        let a1241 = {
                            let a1239 = v3;
                            let a1240 = 8u8;
                            fixed_u8::bit_and(a1239, a1240)
                        };
                        let a1242 = 8u8;
                        if equal(a1241, a1242) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a1248 = {
                        let a1245 = {
                            let a1243 = v3;
                            let a1244 = 4u8;
                            fixed_u8::bit_and(a1243, a1244)
                        };
                        let a1246 = 4u8;
                        if equal(a1245, a1246) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1247, a1248)?
                };
                let a1260 = {
                    let a1257 = {
                        let a1251 = {
                            let a1249 = v3;
                            let a1250 = 2u8;
                            fixed_u8::bit_and(a1249, a1250)
                        };
                        let a1252 = 2u8;
                        if equal(a1251, a1252) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a1258 = {
                        let a1255 = {
                            let a1253 = v3;
                            let a1254 = 1u8;
                            fixed_u8::bit_and(a1253, a1254)
                        };
                        let a1256 = 1u8;
                        if equal(a1255, a1256) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a1257, a1258)?
                };
                nat_add(a1259, a1260)?
            };
            nat_add(a1261, a1262)
        }
    }
}

pub fn f170(v0: Bytes, v1: u64) -> R<u64> {
    let (h1263, _) = f81(Fn12::F208(v0.clone()), {
        let a1265 = {
            let a1264 = v0;
            length_bytes(a1264)
        };
        let a1266 = 1u64;
        nat_add(a1265, a1266)?
    }, v1)?;
    Ok(h1263)
}

pub fn f171(v0: Bytes) -> bool {
    let a1267 = v0.clone();
    let a1268 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a1267, a1268) {
        true
    } else {
        let a1269 = v0;
        let a1270 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        equal(a1269, a1270)
    }
}

pub fn f172(v0: Bytes, v1: u64) -> R<u64> {
    let (h1271, _) = f81(Fn12::F209(v0.clone()), {
        let a1273 = {
            let a1272 = v0;
            length_bytes(a1272)
        };
        let a1274 = 1u64;
        nat_add(a1273, a1274)?
    }, v1)?;
    Ok(h1271)
}

pub fn f173(v0: Adt0, v1: Adt0, v2: Bytes) -> R<Option<Adt0>> {
    let m1275 = f210(f24(f48(v0.clone(), v1)?, f10(Str::lit("oneOf"))));
    match m1275 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v3) => {
            f211(Fn22::F212(v2, std::rc::Rc::new(v0)), None::<Adt0>, f213(v3))
        }
    }
}

pub fn f174(v0: Adt0, v1: Adt0) -> R<bool> {
    let m1276 = f210(f24(f48(v0.clone(), v1)?, f10(Str::lit("oneOf"))));
    match m1276 {
        None => {
            Ok(false)
        }
        Some(v2) => {
            f214(Fn23::F215(std::rc::Rc::new(v0)), true, f213(v2))
        }
    }
}

pub fn f175(v0: Fn17, p1280: bool, p1281: List<Bytes>) -> bool {
    let m1279 = (p1280, p1281);
    {
        let mut m1279 = m1279;
        loop {
            let step = {
                let (v1, v2) = m1279;
                let m1277 = v2;
                match m1277.uncons() {
                    None => {
                        Err::<(bool, List<Bytes>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Bytes>), bool>(({
                            let c1278: Fn17 = v0.clone();
                            c1278.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1279 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f176(v0: Bytes, v1: bool, v2: Bytes) -> bool {
    if v1 {
        true
    } else {
        let a1282 = v2;
        let a1283 = v0;
        equal(a1282, a1283)
    }
}

pub fn f177(v0: Bytes) -> bool {
    let m1284 = f124(v0.clone());
    match m1284 {
        None => {
            f129(v0, f130())
        }
        Some(_) => {
            true
        }
    }
}

pub fn f178(v0: Adt3) -> R<Bytes> {
    let m1285 = v0;
    match m1285 {
        Adt3::C0 => {
            Ok(f179(Str::lit("`{`")))
        }
        Adt3::C1 => {
            Ok(f179(Str::lit("`}`")))
        }
        Adt3::C2 => {
            Ok(f179(Str::lit("`[`")))
        }
        Adt3::C3 => {
            Ok(f179(Str::lit("`]`")))
        }
        Adt3::C4 => {
            Ok(f179(Str::lit("`(`")))
        }
        Adt3::C5 => {
            Ok(f179(Str::lit("`)`")))
        }
        Adt3::C6 => {
            Ok(f179(Str::lit("`,`")))
        }
        Adt3::C7 => {
            Ok(f179(Str::lit("`:`")))
        }
        Adt3::C8 => {
            Ok(f179(Str::lit("`:=`")))
        }
        Adt3::C9 => {
            Ok(f179(Str::lit("`::`")))
        }
        Adt3::C10 => {
            Ok(f179(Str::lit("`;`")))
        }
        Adt3::C11(v1) => {
            Ok(f216(f179(Str::lit("the string ")), f217(v1)?))
        }
        Adt3::C12(v2) => {
            Ok(f216(f216(f179(Str::lit("`")), v2), f179(Str::lit("`"))))
        }
    }
}

pub fn f179(v0: Str) -> Bytes {
    let a1286 = v0;
    utf8_encode(a1286)
}

pub fn f180(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: Bytes) -> R<Adt5> {
    let v5: u64 = f18(v0.clone(), v1, v3);
    let v6: Bytes = if f126(v4.clone(), f10(Str::lit("-"))) {
        f127(v4.clone(), 1u64)
    } else {
        v4.clone()
    };
    let v7: Adt12 = f136(v0, v1, {
        let a1287 = v3;
        let a1288 = 2u64;
        nat_add(a1287, a1288)?
    }, f10(Str::lit("an integer type")))?;
    let m1290 = match v7.clone() {
        Adt12::C0(_, _, h1289) => {
            h1289
        }
    };
    match m1290 {
        None => {
            let v10: Bytes = {
                let m1293 = f85(match v7.clone() {
                    Adt12::C0(h1292, _, _) => {
                        (*h1292).clone()
                    }
                });
                match m1293 {
                    None => {
                        f10(Str::lit(""))
                    }
                    Some(v9) => {
                        v9
                    }
                }
            };
            let m1294 = f218(v10.clone());
            match m1294 {
                None => {
                    Ok(f144(v2, v5, f131(f182(v10), f10(Str::lit(" is not an integer type")))))
                }
                Some(v11) => {
                    if if f72(v4.clone(), f10(Str::lit("-0"))) {
                        true
                    } else {
                        f120({
                            let a1296 = 1u64;
                            let a1297 = {
                                let a1295 = v6.clone();
                                length_bytes(a1295)
                            };
                            nat_lt(a1296, a1297)
                        }, f126(v6, f10(Str::lit("0"))))
                    } {
                        Ok(f144(v2, v5, f131(f182(v4), f10(Str::lit(" is not a canonical integer")))))
                    } else {
                        Ok(f114(v2, match v7 {
                            Adt12::C0(_, h1298, _) => {
                                h1298
                            }
                        }, f125(f10(Str::lit("integer")), f5(Str::lit("representation"), f6(v11), Str::lit("value"), f6(v4)))?))
                    }
                }
            }
        }
        Some(_) => {
            Ok(f113(v2, match v7 {
                Adt12::C0(_, _, h1291) => {
                    h1291
                }
            }))
        }
    }
}

pub fn f181(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: u64, v5: Bytes) -> R<Adt5> {
    let v6: u64 = {
        let a1299 = v3;
        let a1300 = 1u64;
        nat_add(a1299, a1300)?
    };
    if if f72(v5.clone(), f10(Str::lit("not"))) {
        true
    } else {
        if f72(v5.clone(), f10(Str::lit("first"))) {
            true
        } else {
            f72(v5.clone(), f10(Str::lit("second")))
        }
    } {
        f149(v2, f14(f17(31u64, v4), v5, 0u64), v6)
    } else {
        if f72(v5.clone(), f10(Str::lit("cons"))) {
            f149(v2, f17(32u64, v4), v6)
        } else {
            if f72(v5.clone(), f10(Str::lit("nil"))) {
                f145(v2, f17(33u64, v4), v6)
            } else {
                if f72(v5.clone(), f10(Str::lit("if"))) {
                    f149(v2, f17(34u64, v4), v6)
                } else {
                    if f72(v5.clone(), f10(Str::lit("let"))) {
                        f191(v2, f17(35u64, v4), v6)
                    } else {
                        if f72(v5.clone(), f10(Str::lit("forall"))) {
                            let a1301 = f111(v0.clone(), v6);
                            let a1302 = 4u64;
                            if nat_eq(a1301, a1302) {
                                f191(v2, f17(36u64, v4), {
                                    let a1303 = v6;
                                    let a1304 = 1u64;
                                    nat_add(a1303, a1304)?
                                })
                            } else {
                                Ok(f109(v0, v1, v2, v6, f10(Str::lit("expected `(` before the bound variable"))))
                            }
                        } else {
                            if f72(v5.clone(), f10(Str::lit("fun"))) {
                                let a1305 = f111(v0.clone(), v6);
                                let a1306 = 2u64;
                                if nat_eq(a1305, a1306) {
                                    let v7: Adt12 = f219(v0.clone(), v1, v6, f10(Str::lit("a name")))?;
                                    let m1308 = match v7.clone() {
                                        Adt12::C0(_, _, h1307) => {
                                            h1307
                                        }
                                    };
                                    match m1308 {
                                        None => {
                                            f150(v0, v1, v2, f137(f17(37u64, v4), match v7.clone() {
                                                Adt12::C0(h1310, _, _) => {
                                                    (*h1310).clone()
                                                }
                                            }, Adt0::C5), match v7 {
                                                Adt12::C0(_, h1311, _) => {
                                                    h1311
                                                }
                                            })
                                        }
                                        Some(_) => {
                                            Ok(f113(v2, match v7 {
                                                Adt12::C0(_, _, h1309) => {
                                                    h1309
                                                }
                                            }))
                                        }
                                    }
                                } else {
                                    f150(v0, v1, v2, f137(f17(37u64, v4), f12(List::<Adt0>::nil()), Adt0::C5), v6)
                                }
                            } else {
                                if f72(v5.clone(), f10(Str::lit("apply"))) {
                                    f149(v2, f17(38u64, v4), v6)
                                } else {
                                    if f72(v5.clone(), f10(Str::lit("project"))) {
                                        f149(v2, f17(39u64, v4), v6)
                                    } else {
                                        if if f72(v5.clone(), f10(Str::lit("ctor"))) {
                                            true
                                        } else {
                                            if f72(v5.clone(), f10(Str::lit("ref"))) {
                                                true
                                            } else {
                                                if f72(v5.clone(), f10(Str::lit("record"))) {
                                                    true
                                                } else {
                                                    f72(v5.clone(), f10(Str::lit("checked")))
                                                }
                                            }
                                        } {
                                            let v9: Adt12 = f112(v0.clone(), v1, v6)?;
                                            let m1313 = match v9.clone() {
                                                Adt12::C0(_, _, h1312) => {
                                                    h1312
                                                }
                                            };
                                            match m1313 {
                                                None => {
                                                    f220(v0, v1, v2, f14(f137(f17(if f72(v5.clone(), f10(Str::lit("ctor"))) {
                                                        40u64
                                                    } else {
                                                        if f72(v5.clone(), f10(Str::lit("ref"))) {
                                                            41u64
                                                        } else {
                                                            if f72(v5.clone(), f10(Str::lit("record"))) {
                                                                42u64
                                                            } else {
                                                                44u64
                                                            }
                                                        }
                                                    }, v4), match v9.clone() {
                                                        Adt12::C0(h1315, _, _) => {
                                                            (*h1315).clone()
                                                        }
                                                    }, Adt0::C5), if f72(v5, f10(Str::lit("checked"))) {
                                                        f10(Str::lit("with"))
                                                    } else {
                                                        f10(Str::lit(""))
                                                    }, 0u64), match v9 {
                                                        Adt12::C0(_, h1316, _) => {
                                                            h1316
                                                        }
                                                    })
                                                }
                                                Some(_) => {
                                                    Ok(f113(v2, match v9 {
                                                        Adt12::C0(_, _, h1314) => {
                                                            h1314
                                                        }
                                                    }))
                                                }
                                            }
                                        } else {
                                            if f72(v5.clone(), f10(Str::lit("prim"))) {
                                                let v11: Adt12 = f136(v0.clone(), v1, v6, f10(Str::lit("a primitive operation")))?;
                                                let m1318 = match v11.clone() {
                                                    Adt12::C0(_, _, h1317) => {
                                                        h1317
                                                    }
                                                };
                                                match m1318 {
                                                    None => {
                                                        f154(v0, v1, v2, f137(f17(43u64, v4), match v11.clone() {
                                                            Adt12::C0(h1320, _, _) => {
                                                                (*h1320).clone()
                                                            }
                                                        }, Adt0::C5), match v11 {
                                                            Adt12::C0(_, h1321, _) => {
                                                                h1321
                                                            }
                                                        })
                                                    }
                                                    Some(_) => {
                                                        Ok(f113(v2, match v11 {
                                                            Adt12::C0(_, _, h1319) => {
                                                                h1319
                                                            }
                                                        }))
                                                    }
                                                }
                                            } else {
                                                if f72(v5, f10(Str::lit("match"))) {
                                                    f149(v2, f17(45u64, v4), v6)
                                                } else {
                                                    f221(v0, v1, v2, v3, v4)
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

pub fn f182(v0: Bytes) -> Bytes {
    f131(f131(f10(Str::lit("`")), v0), f10(Str::lit("`")))
}

pub fn f183(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let (h1322, _) = f81(Fn12::F222(v0.clone()), {
            let a1324 = {
                let a1323 = v0.clone();
                length_bytes(a1323)
            };
            let a1325 = 1u64;
            nat_add(a1324, a1325)?
        }, 0u64)?;
        h1322
    };
    Ok(f120({
        let a1327 = v1;
        let a1328 = {
            let a1326 = v0.clone();
            length_bytes(a1326)
        };
        nat_eq(a1327, a1328)
    }, {
        let a1333 = {
            let a1330 = {
                let a1329 = v0;
                length_bytes(a1329)
            };
            let a1331 = 2u64;
            let a1332 = 0u64;
            nat_rem(a1330, a1331, a1332)
        };
        let a1334 = 0u64;
        nat_eq(a1333, a1334)
    }))
}

pub fn f184(v0: Bytes) -> R<bool> {
    Ok(f120(f121(v0.clone())?, f120(!f129(v0.clone(), f185()), !f72(v0, f10(Str::lit("false"))))))
}

pub fn f185() -> List<Bytes> {
    List::cons(f10(Str::lit("let")), List::cons(f10(Str::lit("if")), List::cons(f10(Str::lit("match")), List::cons(f10(Str::lit("fun")), List::cons(f10(Str::lit("forall")), List::cons(f10(Str::lit("nil")), List::cons(f10(Str::lit("cons")), List::cons(f10(Str::lit("first")), List::cons(f10(Str::lit("second")), List::cons(f10(Str::lit("not")), List::cons(f10(Str::lit("apply")), List::cons(f10(Str::lit("ctor")), List::cons(f10(Str::lit("record")), List::cons(f10(Str::lit("project")), List::cons(f10(Str::lit("prim")), List::cons(f10(Str::lit("ref")), List::cons(f10(Str::lit("checked")), List::cons(f10(Str::lit("then")), List::cons(f10(Str::lit("else")), List::cons(f10(Str::lit("with")), List::cons(f10(Str::lit("true")), List::<Bytes>::nil())))))))))))))))))))))
}

pub fn f186(v0: u64, v1: Bytes) -> Option<Adt1> {
    Some(Adt1::C0(v0, v1))
}

pub fn f187(v0: Fn18, p1339: u64, p1340: Adt13) -> R<(Adt13, bool)> {
    let m1338 = (p1339, p1340);
    {
        let mut m1338 = m1338;
        loop {
            let step = {
                let (v1, v2) = m1338;
                let m1335 = v1;
                if m1335 == 0 {
                    Err::<(u64, Adt13), R<(Adt13, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1335 - 1;
                    let m1337 = {
                        let c1336: Fn18 = v0.clone();
                        c1336.apply(v2.clone())?
                    };
                    match m1337 {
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
                Ok(next) => { m1338 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f188(v0: u64, v1: List<Adt2>, v2: Adt13) -> R<Option<Adt13>> {
    f223(v1, v0, v2)
}

pub fn f189(v0: Fn19, p1344: bool, p1345: List<(Bytes, Adt0)>) -> bool {
    let m1343 = (p1344, p1345);
    {
        let mut m1343 = m1343;
        loop {
            let step = {
                let (v1, v2) = m1343;
                let m1341 = v2;
                match m1341.uncons() {
                    None => {
                        Err::<(bool, List<(Bytes, Adt0)>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<(Bytes, Adt0)>), bool>(({
                            let c1342: Fn19 = v0.clone();
                            c1342.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1343 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f190(v0: Bytes, v1: bool, v2: (Bytes, Adt0)) -> bool {
    if v1 {
        true
    } else {
        let a1347 = {
            let (h1346, _) = v2;
            h1346
        };
        let a1348 = v0;
        equal(a1347, a1348)
    }
}

pub fn f191(v0: Adt5, v1: Adt6, v2: u64) -> R<Adt5> {
    Ok(f116(v0, v1.clone(), v2, 4u64, Adt7::C3, {
        let a1350 = match v1 {
            Adt6::C0(_, _, h1349, _, _, _, _, _, _, _, _, _) => {
                h1349
            }
        };
        let a1351 = 1u64;
        nat_add(a1350, a1351)?
    }))
}

pub fn f192(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let v5: u64 = match v3.clone() {
        Adt6::C0(h1352, _, _, _, _, _, _, _, _, _, _, _) => {
            h1352
        }
    };
    let v6: Adt0 = f12(match v3.clone() {
        Adt6::C0(_, _, _, _, _, _, _, h1353, _, _, _, _) => {
            h1353
        }
    });
    let a1354 = v5;
    let a1355 = 38u64;
    if nat_eq(a1354, a1355) {
        Ok(f114(v2, v4, f125(f10(Str::lit("apply")), f5(Str::lit("function"), match v3 {
            Adt6::C0(_, _, _, _, _, _, _, _, _, h1356, _, _) => {
                (*h1356).clone()
            }
        }, Str::lit("arguments"), v6))?))
    } else {
        let a1357 = v5;
        let a1358 = 40u64;
        if nat_eq(a1357, a1358) {
            Ok(f114(v2, v4, f125(f10(Str::lit("constructor")), f193(f5(Str::lit("constructor"), match v3.clone() {
                Adt6::C0(_, _, _, _, _, _, _, _, _, h1359, _, _) => {
                    (*h1359).clone()
                }
            }, Str::lit("arguments"), v6), match v3 {
                Adt6::C0(_, _, _, _, _, _, _, _, _, _, h1360, _) => {
                    (*h1360).clone()
                }
            }))?))
        } else {
            let a1361 = v5;
            let a1362 = 46u64;
            if nat_eq(a1361, a1362) {
                Ok(f114(v2, v4, f125(f10(Str::lit("call")), f193(f5(Str::lit("function"), match v3.clone() {
                    Adt6::C0(_, _, _, _, _, _, _, _, _, h1363, _, _) => {
                        (*h1363).clone()
                    }
                }, Str::lit("arguments"), v6), match v3 {
                    Adt6::C0(_, _, _, _, _, _, _, _, _, _, h1364, _) => {
                        (*h1364).clone()
                    }
                }))?))
            } else {
                let v7: Adt12 = f219(v0, v1, {
                    let a1365 = v4;
                    let a1366 = 1u64;
                    nat_add(a1365, a1366)?
                }, f10(Str::lit("a check")))?;
                let m1368 = match v7.clone() {
                    Adt12::C0(_, _, h1367) => {
                        h1367
                    }
                };
                match m1368 {
                    None => {
                        Ok(f114(v2, match v7.clone() {
                            Adt12::C0(_, h1370, _) => {
                                h1370
                            }
                        }, f125(f10(Str::lit("checked_apply")), f193(List::cons((f10(Str::lit("checks")), match v7 {
                            Adt12::C0(h1371, _, _) => {
                                (*h1371).clone()
                            }
                        }), f5(Str::lit("model"), match v3.clone() {
                            Adt6::C0(_, _, _, _, _, _, _, _, _, h1372, _, _) => {
                                (*h1372).clone()
                            }
                        }, Str::lit("arguments"), v6)), match v3 {
                            Adt6::C0(_, _, _, _, _, _, _, _, _, _, h1373, _) => {
                                (*h1373).clone()
                            }
                        }))?))
                    }
                    Some(_) => {
                        Ok(f113(v2, match v7 {
                            Adt12::C0(_, _, h1369) => {
                                h1369
                            }
                        }))
                    }
                }
            }
        }
    }
}

pub fn f193(v0: List<(Bytes, Adt0)>, v1: Adt0) -> List<(Bytes, Adt0)> {
    let m1374 = f224(v1.clone());
    match m1374 {
        None => {
            v0
        }
        Some(_) => {
            List::cons((f10(Str::lit("type_arguments")), v1), v0)
        }
    }
}

pub fn f194(v0: Fn20, p1379: u64, p1380: Adt15) -> R<(Adt15, bool)> {
    let m1378 = (p1379, p1380);
    {
        let mut m1378 = m1378;
        loop {
            let step = {
                let (v1, v2) = m1378;
                let m1375 = v1;
                if m1375 == 0 {
                    Err::<(u64, Adt15), R<(Adt15, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1375 - 1;
                    let m1377 = {
                        let c1376: Fn20 = v0.clone();
                        c1376.apply(v2.clone())?
                    };
                    match m1377 {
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
                Ok(next) => { m1378 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f195(v0: u64, v1: List<Adt2>, v2: Adt15) -> R<Option<Adt15>> {
    let m1382 = match v2.clone() {
        Adt15::C0(_, _, _, h1381) => {
            h1381
        }
    };
    match m1382 {
        None => {
            if f148(v1.clone(), match v2.clone() {
                Adt15::C0(_, h1383, _, _) => {
                    h1383
                }
            }, f10(Str::lit("=>"))) {
                Ok(None::<Adt15>)
            } else {
                let v4: Adt12 = f136(v1, v0, match v2.clone() {
                    Adt15::C0(_, h1384, _, _) => {
                        h1384
                    }
                }, f10(Str::lit("a binder name")))?;
                let m1386 = match v4.clone() {
                    Adt12::C0(_, _, h1385) => {
                        h1385
                    }
                };
                match m1386 {
                    None => {
                        Ok(Some(Adt15::C0(List::cons(match v4.clone() {
                            Adt12::C0(h1390, _, _) => {
                                (*h1390).clone()
                            }
                        }, match v2 {
                            Adt15::C0(h1391, _, _, _) => {
                                h1391
                            }
                        }), match v4 {
                            Adt12::C0(_, h1392, _) => {
                                h1392
                            }
                        }, true, None::<Adt1>)))
                    }
                    Some(_) => {
                        Ok(Some(Adt15::C0(match v2.clone() {
                            Adt15::C0(h1387, _, _, _) => {
                                h1387
                            }
                        }, match v2 {
                            Adt15::C0(_, h1388, _, _) => {
                                h1388
                            }
                        }, false, match v4 {
                            Adt12::C0(_, _, h1389) => {
                                h1389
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

pub fn f196(v0: List<(Bytes, Adt0)>, v1: List<(Bytes, Adt0)>) -> R<List<(Bytes, Adt0)>> {
    let v2: u64 = {
        let a1397 = {
            let a1395 = {
                let a1393 = v0.clone();
                length_list(a1393)
            };
            let a1396 = {
                let a1394 = v1.clone();
                length_list(a1394)
            };
            nat_add(a1395, a1396)?
        };
        let a1398 = 1u64;
        nat_add(a1397, a1398)?
    };
    Ok(f33({
        let (_, h1399) = {
            let (_, h1400) = {
                let (h1401, _) = f225(Fn24::F226, v2, (v0, (v1, List::<(Bytes, Adt0)>::nil())));
                h1401
            };
            h1400
        };
        h1399
    }))
}

pub fn f197(v0: u64) -> Bytes {
    f66(Bytes::lit(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xff]), v0, 1u64)
}

pub fn f198(v0: Bytes, v1: Adt9) -> R<Adt9> {
    let v2: u64 = match v1.clone() {
        Adt9::C0(h1402, _, _, _) => {
            h1402
        }
    };
    let m1405 = f227(v0, {
        let a1403 = v2;
        let a1404 = 2u64;
        nat_add(a1403, a1404)?
    })?;
    match m1405 {
        None => {
            Ok(f160(v1, v2, f64(Str::lit("a `\\u` escape takes four hexadecimal digits"))))
        }
        Some(v3) => {
            let a1406 = 55296u64;
            let a1407 = v3;
            if nat_le(a1406, a1407) {
                let a1408 = v3;
                let a1409 = 57343u64;
                if nat_le(a1408, a1409) {
                    Ok(f160(v1, v2, f200(f200(f64(Str::lit("`\\u")), f228(v3)), f64(Str::lit("` is not a Unicode scalar value")))))
                } else {
                    Ok(f162(v1, {
                        let a1410 = v2;
                        let a1411 = 6u64;
                        nat_add(a1410, a1411)?
                    }, f229(v3)?))
                }
            } else {
                Ok(f162(v1, {
                    let a1412 = v2;
                    let a1413 = 6u64;
                    nat_add(a1412, a1413)?
                }, f229(v3)?))
            }
        }
    }
}

pub fn f199(v0: Bytes, v1: Adt9) -> R<Adt9> {
    let v2: u64 = match v1.clone() {
        Adt9::C0(h1414, _, _, _) => {
            h1414
        }
    };
    let m1417 = f227(v0.clone(), {
        let a1415 = v2;
        let a1416 = 2u64;
        nat_add(a1415, a1416)?
    })?;
    match m1417 {
        None => {
            Ok(f160(v1, v2, f64(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
        }
        Some(v3) => {
            let m1420 = f227(v0, {
                let a1418 = v2;
                let a1419 = 6u64;
                nat_add(a1418, a1419)?
            })?;
            match m1420 {
                None => {
                    Ok(f160(v1, v2, f64(Str::lit("a `\\U` escape takes eight hexadecimal digits"))))
                }
                Some(v4) => {
                    let v5: u64 = {
                        let a1423 = {
                            let a1421 = v3;
                            let a1422 = 65536u64;
                            nat_mul(a1421, a1422)?
                        };
                        let a1424 = v4;
                        nat_add(a1423, a1424)?
                    };
                    let a1425 = v5;
                    let a1426 = 55296u64;
                    if nat_lt(a1425, a1426) {
                        Ok(f162(v1, {
                            let a1427 = v2;
                            let a1428 = 10u64;
                            nat_add(a1427, a1428)?
                        }, f229(v5)?))
                    } else {
                        let a1429 = v5;
                        let a1430 = 57344u64;
                        if nat_lt(a1429, a1430) {
                            Ok(f160(v1, v2, f230(v5)))
                        } else {
                            let a1431 = v5;
                            let a1432 = 1114112u64;
                            if nat_lt(a1431, a1432) {
                                Ok(f162(v1, {
                                    let a1433 = v2;
                                    let a1434 = 10u64;
                                    nat_add(a1433, a1434)?
                                }, f229(v5)?))
                            } else {
                                Ok(f160(v1, v2, f230(v5)))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f200(v0: Bytes, v1: Bytes) -> Bytes {
    let a1435 = v0;
    let a1436 = v1;
    append_bytes(a1435, a1436)
}

pub fn f201(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f159(v0, v1)?;
    let a1437 = v2;
    let a1438 = 128u64;
    if nat_lt(a1437, a1438) {
        Ok(1u64)
    } else {
        let a1439 = v2;
        let a1440 = 224u64;
        if nat_lt(a1439, a1440) {
            Ok(2u64)
        } else {
            let a1441 = v2;
            let a1442 = 240u64;
            if nat_lt(a1441, a1442) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f202(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f231(v1, v0, v2)
}

pub fn f203(v0: Fn21, p1446: (Option<Bytes>, List<Bytes>), p1447: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m1445 = (p1446, p1447);
    {
        let mut m1445 = m1445;
        loop {
            let step = {
                let (v1, v2) = m1445;
                let m1443 = v2;
                match m1443.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c1444: Fn21 = v0.clone();
                            c1444.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1445 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f204(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f232(v0, v1)
}

pub fn f205(v0: Bytes, v1: u64) -> bool {
    if f40(v0.clone(), v1, 123u8) {
        true
    } else {
        if f40(v0.clone(), v1, 125u8) {
            true
        } else {
            if f40(v0.clone(), v1, 91u8) {
                true
            } else {
                if f40(v0.clone(), v1, 93u8) {
                    true
                } else {
                    if f40(v0.clone(), v1, 40u8) {
                        true
                    } else {
                        if f40(v0.clone(), v1, 41u8) {
                            true
                        } else {
                            if f40(v0.clone(), v1, 44u8) {
                                true
                            } else {
                                if f40(v0.clone(), v1, 58u8) {
                                    true
                                } else {
                                    if f40(v0.clone(), v1, 59u8) {
                                        true
                                    } else {
                                        f40(v0, v1, 34u8)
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

pub fn f206(v0: Adt3) -> u64 {
    let m1448 = v0;
    match m1448 {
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

pub fn f207(v0: Adt3) -> Bytes {
    let m1449 = v0;
    match m1449 {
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

pub fn f208(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f233(v0, v1)
}

pub fn f209(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f234(v0, v1)
}

pub fn f210(v0: Option<Adt0>) -> Option<Adt0> {
    let m1450 = v0;
    match m1450 {
        None => {
            None::<Adt0>
        }
        Some(v1) => {
            f224(v1)
        }
    }
}

pub fn f211(v0: Fn22, p1454: Option<Adt0>, p1455: List<Adt0>) -> R<Option<Adt0>> {
    let m1453 = (p1454, p1455);
    {
        let mut m1453 = m1453;
        loop {
            let step = {
                let (v1, v2) = m1453;
                let m1451 = v2;
                match m1451.uncons() {
                    None => {
                        Err::<(Option<Adt0>, List<Adt0>), R<Option<Adt0>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(Option<Adt0>, List<Adt0>), R<Option<Adt0>>>(({
                            let c1452: Fn22 = v0.clone();
                            c1452.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1453 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f212(v0: Bytes, v1: Adt0, v2: Option<Adt0>, v3: Adt0) -> R<Option<Adt0>> {
    let m1456 = v2.clone();
    match m1456 {
        None => {
            let v5: Adt0 = f48(v1, v3)?;
            if f235(v5.clone(), v0)? {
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

pub fn f213(v0: Adt0) -> List<Adt0> {
    f236({
        let m1459 = {
            let (h1458, _) = f237(Fn25::F238, 1000000u64, Adt16::C0(std::rc::Rc::new(v0), List::<Adt0>::nil()));
            h1458
        };
        match m1459 {
            Adt16::C0(_, h1457) => {
                h1457
            }
        }
    })
}

pub fn f214(v0: Fn23, p1463: bool, p1464: List<Adt0>) -> R<bool> {
    let m1462 = (p1463, p1464);
    {
        let mut m1462 = m1462;
        loop {
            let step = {
                let (v1, v2) = m1462;
                let m1460 = v2;
                match m1460.uncons() {
                    None => {
                        Err::<(bool, List<Adt0>), R<bool>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Adt0>), R<bool>>(({
                            let c1461: Fn23 = v0.clone();
                            c1461.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1462 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f215(v0: Adt0, v1: bool, v2: Adt0) -> R<bool> {
    if v1 {
        let m1465 = f24(f48(v0, v2)?, f10(Str::lit("properties")));
        match m1465 {
            None => {
                Ok(false)
            }
            Some(v3) => {
                Ok(f239(f24(v3, f10(Str::lit("kind")))))
            }
        }
    } else {
        Ok(false)
    }
}

pub fn f216(v0: Bytes, v1: Bytes) -> Bytes {
    let a1466 = v0;
    let a1467 = v1;
    append_bytes(a1466, a1467)
}

pub fn f217(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a1468 = v0.clone();
        length_bytes(a1468)
    };
    let v2: Adt17 = {
        let (h1469, _) = f240(Fn26::F241(v1, v0), {
            let a1470 = v1;
            let a1471 = 1u64;
            nat_add(a1470, a1471)?
        }, Adt17::C0(0u64, List::<Bytes>::nil()))?;
        h1469
    };
    Ok(f200(f200(f64(Str::lit("\"")), f62(match v2 {
        Adt17::C0(_, h1472) => {
            h1472
        }
    })), f64(Str::lit("\""))))
}

pub fn f218(v0: Bytes) -> Option<Bytes> {
    if f72(v0.clone(), f10(Str::lit("Int"))) {
        Some(f10(Str::lit("int")))
    } else {
        if f72(v0.clone(), f10(Str::lit("Int8"))) {
            Some(f10(Str::lit("int8")))
        } else {
            if f72(v0.clone(), f10(Str::lit("Int16"))) {
                Some(f10(Str::lit("int16")))
            } else {
                if f72(v0.clone(), f10(Str::lit("Int32"))) {
                    Some(f10(Str::lit("int32")))
                } else {
                    if f72(v0.clone(), f10(Str::lit("Int64"))) {
                        Some(f10(Str::lit("int64")))
                    } else {
                        if f72(v0.clone(), f10(Str::lit("UInt8"))) {
                            Some(f10(Str::lit("uint8")))
                        } else {
                            if f72(v0.clone(), f10(Str::lit("UInt16"))) {
                                Some(f10(Str::lit("uint16")))
                            } else {
                                if f72(v0.clone(), f10(Str::lit("UInt32"))) {
                                    Some(f10(Str::lit("uint32")))
                                } else {
                                    if f72(v0, f10(Str::lit("UInt64"))) {
                                        Some(f10(Str::lit("uint64")))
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

pub fn f219(v0: List<Adt2>, v1: u64, v2: u64, v3: Bytes) -> R<Adt12> {
    let a1473 = f111(v0.clone(), v2);
    let a1474 = 2u64;
    if nat_eq(a1473, a1474) {
        let v4: Adt15 = {
            let (h1475, _) = f194(Fn20::F242(v1, v0.clone(), v3), {
                let a1477 = {
                    let a1476 = v0.clone();
                    length_list(a1476)
                };
                let a1478 = 2u64;
                nat_add(a1477, a1478)?
            }, Adt15::C0(List::<Adt0>::nil(), {
                let a1479 = v2;
                let a1480 = 1u64;
                nat_add(a1479, a1480)?
            }, true, None::<Adt1>))?;
            h1475
        };
        let m1482 = match v4.clone() {
            Adt15::C0(_, _, _, h1481) => {
                h1481
            }
        };
        match m1482 {
            None => {
                let a1486 = f111(v0.clone(), match v4.clone() {
                    Adt15::C0(_, h1485, _, _) => {
                        h1485
                    }
                });
                let a1487 = 3u64;
                if nat_eq(a1486, a1487) {
                    Ok(Adt12::C0(std::rc::Rc::new(f12(match v4.clone() {
                        Adt15::C0(h1488, _, _, _) => {
                            h1488
                        }
                    })), {
                        let a1490 = match v4 {
                            Adt15::C0(_, h1489, _, _) => {
                                h1489
                            }
                        };
                        let a1491 = 1u64;
                        nat_add(a1490, a1491)?
                    }, None::<Adt1>))
                } else {
                    Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), match v4.clone() {
                        Adt15::C0(_, h1492, _, _) => {
                            h1492
                        }
                    }, f186(f18(v0, v1, match v4 {
                        Adt15::C0(_, h1493, _, _) => {
                            h1493
                        }
                    }), f10(Str::lit("expected `,` or `]`")))))
                }
            }
            Some(_) => {
                Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), match v4.clone() {
                    Adt15::C0(_, h1483, _, _) => {
                        h1483
                    }
                }, match v4 {
                    Adt15::C0(_, _, _, h1484) => {
                        h1484
                    }
                }))
            }
        }
    } else {
        Ok(Adt12::C0(std::rc::Rc::new(Adt0::C5), v2, f186(f18(v0, v1, v2), f10(Str::lit("expected `[`")))))
    }
}

pub fn f220(v0: List<Adt2>, v1: u64, v2: Adt5, v3: Adt6, v4: u64) -> R<Adt5> {
    let a1494 = f111(v0.clone(), v4);
    let a1495 = 2u64;
    if nat_eq(a1494, a1495) {
        Ok(f116(v2, v3.clone(), v4, 6u64, Adt7::C5, match v3 {
            Adt6::C0(_, _, h1496, _, _, _, _, _, _, _, _, _) => {
                h1496
            }
        }))
    } else {
        f152(v0, v1, Adt5::C0(v4, match v2.clone() {
            Adt5::C0(_, h1497, _, _, _, _, _, _, _) => {
                h1497
            }
        }, std::rc::Rc::new(Adt0::C5), 1u64, match v2.clone() {
            Adt5::C0(_, _, _, _, h1498, _, _, _, _) => {
                h1498
            }
        }, std::rc::Rc::new(match v2.clone() {
            Adt5::C0(_, _, _, _, _, h1499, _, _, _) => {
                (*h1499).clone()
            }
        }), match v2.clone() {
            Adt5::C0(_, _, _, _, _, _, h1500, _, _) => {
                h1500
            }
        }, None::<Adt1>, match v2 {
            Adt5::C0(_, _, _, _, _, _, _, _, h1501) => {
                h1501
            }
        }), v3)
    }
}

pub fn f221(v0: List<Adt2>, v1: u64, v2: Adt5, v3: u64, v4: u64) -> R<Adt5> {
    let v5: Bytes = f119(v0.clone(), v3);
    let v6: u64 = {
        let a1504 = f111(v0.clone(), {
            let a1502 = v3;
            let a1503 = 1u64;
            nat_add(a1502, a1503)?
        });
        let a1505 = 9u64;
        if nat_eq(a1504, a1505) {
            3u64
        } else {
            1u64
        }
    };
    let v7: bool = {
        let a1508 = f111(v0.clone(), {
            let a1506 = v3;
            let a1507 = v6;
            nat_add(a1506, a1507)?
        });
        let a1509 = 6u64;
        if nat_eq(a1508, a1509) {
            true
        } else {
            f120({
                let a1512 = f111(v0.clone(), {
                    let a1510 = v3;
                    let a1511 = v6;
                    nat_add(a1510, a1511)?
                });
                let a1513 = 12u64;
                nat_eq(a1512, a1513)
            }, f243(f119(v0.clone(), {
                let a1514 = v3;
                let a1515 = v6;
                nat_add(a1514, a1515)?
            })))
        }
    };
    let v8: bool = {
        let a1518 = f111(v0.clone(), {
            let a1516 = v3;
            let a1517 = 1u64;
            nat_add(a1516, a1517)?
        });
        let a1519 = 0u64;
        nat_eq(a1518, a1519)
    };
    if f120({
        let a1520 = f111(v0.clone(), v3);
        let a1521 = 12u64;
        nat_eq(a1520, a1521)
    }, f120(f184(v5.clone())?, f120(!v7, f120(!v8, !f122(v5)?)))) {
        let v9: Adt12 = f112(v0.clone(), v1, v3)?;
        let m1523 = match v9.clone() {
            Adt12::C0(_, _, h1522) => {
                h1522
            }
        };
        match m1523 {
            None => {
                f220(v0, v1, v2, f137(f17(46u64, v4), match v9.clone() {
                    Adt12::C0(h1525, _, _) => {
                        (*h1525).clone()
                    }
                }, Adt0::C5), match v9 {
                    Adt12::C0(_, h1526, _) => {
                        h1526
                    }
                })
            }
            Some(_) => {
                Ok(f113(v2, match v9 {
                    Adt12::C0(_, _, h1524) => {
                        h1524
                    }
                }))
            }
        }
    } else {
        f149(v2, f17(47u64, v4), v3)
    }
}

pub fn f222(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1527 = f60(v0, v1);
    match m1527 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let v4: u64 = {
                let v3: u8 = v2;
                let a1572 = {
                    let a1548 = {
                        let a1536 = {
                            let a1530 = {
                                let a1528 = v3;
                                let a1529 = 128u8;
                                fixed_u8::bit_and(a1528, a1529)
                            };
                            let a1531 = 128u8;
                            if equal(a1530, a1531) {
                                128u64
                            } else {
                                0u64
                            }
                        };
                        let a1537 = {
                            let a1534 = {
                                let a1532 = v3;
                                let a1533 = 64u8;
                                fixed_u8::bit_and(a1532, a1533)
                            };
                            let a1535 = 64u8;
                            if equal(a1534, a1535) {
                                64u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1536, a1537)?
                    };
                    let a1549 = {
                        let a1546 = {
                            let a1540 = {
                                let a1538 = v3;
                                let a1539 = 32u8;
                                fixed_u8::bit_and(a1538, a1539)
                            };
                            let a1541 = 32u8;
                            if equal(a1540, a1541) {
                                32u64
                            } else {
                                0u64
                            }
                        };
                        let a1547 = {
                            let a1544 = {
                                let a1542 = v3;
                                let a1543 = 16u8;
                                fixed_u8::bit_and(a1542, a1543)
                            };
                            let a1545 = 16u8;
                            if equal(a1544, a1545) {
                                16u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1546, a1547)?
                    };
                    nat_add(a1548, a1549)?
                };
                let a1573 = {
                    let a1570 = {
                        let a1558 = {
                            let a1552 = {
                                let a1550 = v3;
                                let a1551 = 8u8;
                                fixed_u8::bit_and(a1550, a1551)
                            };
                            let a1553 = 8u8;
                            if equal(a1552, a1553) {
                                8u64
                            } else {
                                0u64
                            }
                        };
                        let a1559 = {
                            let a1556 = {
                                let a1554 = v3;
                                let a1555 = 4u8;
                                fixed_u8::bit_and(a1554, a1555)
                            };
                            let a1557 = 4u8;
                            if equal(a1556, a1557) {
                                4u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1558, a1559)?
                    };
                    let a1571 = {
                        let a1568 = {
                            let a1562 = {
                                let a1560 = v3;
                                let a1561 = 2u8;
                                fixed_u8::bit_and(a1560, a1561)
                            };
                            let a1563 = 2u8;
                            if equal(a1562, a1563) {
                                2u64
                            } else {
                                0u64
                            }
                        };
                        let a1569 = {
                            let a1566 = {
                                let a1564 = v3;
                                let a1565 = 1u8;
                                fixed_u8::bit_and(a1564, a1565)
                            };
                            let a1567 = 1u8;
                            if equal(a1566, a1567) {
                                1u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1568, a1569)?
                    };
                    nat_add(a1570, a1571)?
                };
                nat_add(a1572, a1573)?
            };
            if if f120({
                let a1574 = 48u64;
                let a1575 = v4;
                nat_le(a1574, a1575)
            }, {
                let a1576 = v4;
                let a1577 = 57u64;
                nat_le(a1576, a1577)
            }) {
                true
            } else {
                f120({
                    let a1578 = 97u64;
                    let a1579 = v4;
                    nat_le(a1578, a1579)
                }, {
                    let a1580 = v4;
                    let a1581 = 102u64;
                    nat_le(a1580, a1581)
                })
            } {
                Ok(Some({
                    let a1582 = v1;
                    let a1583 = 1u64;
                    nat_add(a1582, a1583)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f223(v0: List<Adt2>, v1: u64, v2: Adt13) -> R<Option<Adt13>> {
    let m1585 = match v2.clone() {
        Adt13::C0(_, _, _, _, _, h1584) => {
            h1584
        }
    };
    match m1585 {
        None => {
            let a1587 = match v2.clone() {
                Adt13::C0(_, _, h1586, _, _, _) => {
                    h1586
                }
            };
            let a1588 = 9u64;
            if nat_eq(a1587, a1588) {
                Ok(None::<Adt13>)
            } else {
                Ok(Some(f244(v0, v1, v2)?))
            }
        }
        Some(_) => {
            Ok(None::<Adt13>)
        }
    }
}

pub fn f224(v0: Adt0) -> Option<Adt0> {
    let m1589 = v0;
    match m1589 {
        Adt0::C0(_) => {
            None::<Adt0>
        }
        Adt0::C1(_, _) => {
            None::<Adt0>
        }
        Adt0::C2(_) => {
            None::<Adt0>
        }
        Adt0::C3(r1590) => {
            let v1 = (*r1590).clone();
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

pub fn f225(v0: Fn24, p1595: u64, p1596: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool) {
    let m1594 = (p1595, p1596);
    {
        let mut m1594 = m1594;
        loop {
            let step = {
                let (v1, v2) = m1594;
                let m1591 = v1;
                if m1591 == 0 {
                    Err::<(u64, (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))), ((List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>)), bool)>((v2, false))
                } else {
                    let v3 = m1591 - 1;
                    let m1593 = {
                        let c1592: Fn24 = v0.clone();
                        c1592.apply(v2.clone())
                    };
                    match m1593 {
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
                Ok(next) => { m1594 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f226(v0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
    f245(v0)
}

pub fn f227(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1597 = f246(v0.clone(), v1)?;
    match m1597 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            let m1600 = f246(v0.clone(), {
                let a1598 = v1;
                let a1599 = 1u64;
                nat_add(a1598, a1599)?
            })?;
            match m1600 {
                None => {
                    Ok(None::<u64>)
                }
                Some(v3) => {
                    let m1603 = f246(v0.clone(), {
                        let a1601 = v1;
                        let a1602 = 2u64;
                        nat_add(a1601, a1602)?
                    })?;
                    match m1603 {
                        None => {
                            Ok(None::<u64>)
                        }
                        Some(v4) => {
                            let m1606 = f246(v0, {
                                let a1604 = v1;
                                let a1605 = 3u64;
                                nat_add(a1604, a1605)?
                            })?;
                            match m1606 {
                                None => {
                                    Ok(None::<u64>)
                                }
                                Some(v5) => {
                                    Ok(Some({
                                        let a1617 = {
                                            let a1615 = {
                                                let a1613 = {
                                                    let a1611 = {
                                                        let a1609 = {
                                                            let a1607 = v2;
                                                            let a1608 = 16u64;
                                                            nat_mul(a1607, a1608)?
                                                        };
                                                        let a1610 = v3;
                                                        nat_add(a1609, a1610)?
                                                    };
                                                    let a1612 = 16u64;
                                                    nat_mul(a1611, a1612)?
                                                };
                                                let a1614 = v4;
                                                nat_add(a1613, a1614)?
                                            };
                                            let a1616 = 16u64;
                                            nat_mul(a1615, a1616)?
                                        };
                                        let a1618 = v5;
                                        nat_add(a1617, a1618)?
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

pub fn f228(v0: u64) -> Bytes {
    f200(f200(f247(v0, 4096u64), f247(v0, 256u64)), f200(f247(v0, 16u64), f248(v0)))
}

pub fn f229(v0: u64) -> R<Bytes> {
    let a1619 = v0;
    let a1620 = 128u64;
    if nat_lt(a1619, a1620) {
        Ok(f197(v0))
    } else {
        let a1621 = v0;
        let a1622 = 2048u64;
        if nat_lt(a1621, a1622) {
            Ok(f200(f197({
                let a1626 = 192u64;
                let a1627 = {
                    let a1623 = v0;
                    let a1624 = 64u64;
                    let a1625 = 0u64;
                    nat_quot(a1623, a1624, a1625)
                };
                nat_add(a1626, a1627)?
            }), f197({
                let a1631 = 128u64;
                let a1632 = {
                    let a1628 = v0;
                    let a1629 = 64u64;
                    let a1630 = 0u64;
                    nat_rem(a1628, a1629, a1630)
                };
                nat_add(a1631, a1632)?
            })))
        } else {
            let a1633 = v0;
            let a1634 = 65536u64;
            if nat_lt(a1633, a1634) {
                Ok(f200(f197({
                    let a1638 = 224u64;
                    let a1639 = {
                        let a1635 = v0;
                        let a1636 = 4096u64;
                        let a1637 = 0u64;
                        nat_quot(a1635, a1636, a1637)
                    };
                    nat_add(a1638, a1639)?
                }), f200(f197({
                    let a1646 = 128u64;
                    let a1647 = {
                        let a1643 = {
                            let a1640 = v0;
                            let a1641 = 64u64;
                            let a1642 = 0u64;
                            nat_quot(a1640, a1641, a1642)
                        };
                        let a1644 = 64u64;
                        let a1645 = 0u64;
                        nat_rem(a1643, a1644, a1645)
                    };
                    nat_add(a1646, a1647)?
                }), f197({
                    let a1651 = 128u64;
                    let a1652 = {
                        let a1648 = v0;
                        let a1649 = 64u64;
                        let a1650 = 0u64;
                        nat_rem(a1648, a1649, a1650)
                    };
                    nat_add(a1651, a1652)?
                }))))
            } else {
                Ok(f200(f197({
                    let a1656 = 240u64;
                    let a1657 = {
                        let a1653 = v0;
                        let a1654 = 262144u64;
                        let a1655 = 0u64;
                        nat_quot(a1653, a1654, a1655)
                    };
                    nat_add(a1656, a1657)?
                }), f200(f197({
                    let a1664 = 128u64;
                    let a1665 = {
                        let a1661 = {
                            let a1658 = v0;
                            let a1659 = 4096u64;
                            let a1660 = 0u64;
                            nat_quot(a1658, a1659, a1660)
                        };
                        let a1662 = 64u64;
                        let a1663 = 0u64;
                        nat_rem(a1661, a1662, a1663)
                    };
                    nat_add(a1664, a1665)?
                }), f200(f197({
                    let a1672 = 128u64;
                    let a1673 = {
                        let a1669 = {
                            let a1666 = v0;
                            let a1667 = 64u64;
                            let a1668 = 0u64;
                            nat_quot(a1666, a1667, a1668)
                        };
                        let a1670 = 64u64;
                        let a1671 = 0u64;
                        nat_rem(a1669, a1670, a1671)
                    };
                    nat_add(a1672, a1673)?
                }), f197({
                    let a1677 = 128u64;
                    let a1678 = {
                        let a1674 = v0;
                        let a1675 = 64u64;
                        let a1676 = 0u64;
                        nat_rem(a1674, a1675, a1676)
                    };
                    nat_add(a1677, a1678)?
                })))))
            }
        }
    }
}

pub fn f230(v0: u64) -> Bytes {
    f200(f200(f64(Str::lit("`\\U")), f200(f228({
        let a1679 = v0;
        let a1680 = 65536u64;
        let a1681 = 0u64;
        nat_quot(a1679, a1680, a1681)
    }), f228(v0))), f64(Str::lit("` is not a Unicode scalar value")))
}

pub fn f231(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1682 = v2;
    let a1683 = v1;
    if nat_lt(a1682, a1683) {
        let v3: u64 = f159(v0, v2)?;
        let a1684 = v3;
        let a1685 = 32u64;
        if nat_lt(a1684, a1685) {
            Ok(None::<u64>)
        } else {
            let a1686 = v3;
            let a1687 = 34u64;
            if nat_eq(a1686, a1687) {
                Ok(None::<u64>)
            } else {
                let a1688 = v3;
                let a1689 = 92u64;
                if nat_eq(a1688, a1689) {
                    Ok(None::<u64>)
                } else {
                    Ok(Some({
                        let a1690 = v2;
                        let a1691 = 1u64;
                        nat_add(a1690, a1691)?
                    }))
                }
            }
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f232(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m1693 = {
        let (h1692, _) = v0;
        h1692
    };
    match m1693 {
        None => {
            (Some(v1), {
                let (_, h1694) = v0;
                h1694
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a1695 = v2;
                let a1696 = v1;
                append_bytes(a1695, a1696)
            }, {
                let (_, h1697) = v0;
                h1697
            }))
        }
    }
}

pub fn f233(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f249(f169(v0, v1)?) {
        Ok(Some({
            let a1698 = v1;
            let a1699 = 1u64;
            nat_add(a1698, a1699)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f234(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let v2: u64 = f169(v0, v1)?;
    let a1700 = 47u64;
    let a1701 = v2;
    if nat_lt(a1700, a1701) {
        let a1702 = v2;
        let a1703 = 58u64;
        if nat_lt(a1702, a1703) {
            Ok(Some({
                let a1704 = v1;
                let a1705 = 1u64;
                nat_add(a1704, a1705)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f235(v0: Adt0, v1: Bytes) -> R<bool> {
    let m1706 = f24(v0, f10(Str::lit("properties")));
    match m1706 {
        None => {
            Ok(false)
        }
        Some(v2) => {
            let m1707 = f24(v2, f10(Str::lit("kind")));
            match m1707 {
                None => {
                    Ok(false)
                }
                Some(v3) => {
                    let m1708 = f70(f24(v3.clone(), f10(Str::lit("const"))));
                    if match m1708 {
                        None => {
                            false
                        }
                        Some(v4) => {
                            f72(v4, v1.clone())
                        }
                    } {
                        Ok(true)
                    } else {
                        let m1709 = f210(f24(v3, f10(Str::lit("enum"))));
                        match m1709 {
                            None => {
                                Ok(false)
                            }
                            Some(v5) => {
                                f214(Fn23::F250(v1), false, f213(v5))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f236(v0: List<Adt0>) -> List<Adt0> {
    f251(Fn27::F252, List::<Adt0>::nil(), v0)
}

pub fn f237(v0: Fn25, p1714: u64, p1715: Adt16) -> (Adt16, bool) {
    let m1713 = (p1714, p1715);
    {
        let mut m1713 = m1713;
        loop {
            let step = {
                let (v1, v2) = m1713;
                let m1710 = v1;
                if m1710 == 0 {
                    Err::<(u64, Adt16), (Adt16, bool)>((v2, false))
                } else {
                    let v3 = m1710 - 1;
                    let m1712 = {
                        let c1711: Fn25 = v0.clone();
                        c1711.apply(v2.clone())
                    };
                    match m1712 {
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
                Ok(next) => { m1713 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f238(v0: Adt16) -> Option<Adt16> {
    f253(v0)
}

pub fn f239(v0: Option<Adt0>) -> bool {
    let m1716 = v0;
    match m1716 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f240(v0: Fn26, p1721: u64, p1722: Adt17) -> R<(Adt17, bool)> {
    let m1720 = (p1721, p1722);
    {
        let mut m1720 = m1720;
        loop {
            let step = {
                let (v1, v2) = m1720;
                let m1717 = v1;
                if m1717 == 0 {
                    Err::<(u64, Adt17), R<(Adt17, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1717 - 1;
                    let m1719 = {
                        let c1718: Fn26 = v0.clone();
                        c1718.apply(v2.clone())?
                    };
                    match m1719 {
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
                Ok(next) => { m1720 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f241(v0: u64, v1: Bytes, v2: Adt17) -> R<Option<Adt17>> {
    f254(v1, v0, v2)
}

pub fn f242(v0: u64, v1: List<Adt2>, v2: Bytes, v3: Adt15) -> R<Option<Adt15>> {
    f255(v1, v0, v2, v3)
}

pub fn f243(v0: Bytes) -> bool {
    let m1723 = f156(v0);
    match m1723 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f244(v0: List<Adt2>, v1: u64, v2: Adt13) -> R<Adt13> {
    let v3: u64 = match v2.clone() {
        Adt13::C0(_, _, h1724, _, _, _) => {
            h1724
        }
    };
    let a1725 = v3;
    let a1726 = 0u64;
    if nat_eq(a1725, a1726) {
        f256(v0, v1, v2)
    } else {
        let a1727 = v3;
        let a1728 = 1u64;
        if nat_eq(a1727, a1728) {
            f257(v0, v2)
        } else {
            let a1729 = v3;
            let a1730 = 2u64;
            if nat_eq(a1729, a1730) {
                f258(v0, v1, v2)
            } else {
                let a1731 = v3;
                let a1732 = 3u64;
                if nat_eq(a1731, a1732) {
                    f259(v0, v2)
                } else {
                    let a1733 = v3;
                    let a1734 = 4u64;
                    if nat_eq(a1733, a1734) {
                        f260(v0, v1, v2, 3u64, f179(Str::lit("expected `,` or `]`")))
                    } else {
                        f260(v0, v1, v2, 1u64, f179(Str::lit("expected `,` or `}`")))
                    }
                }
            }
        }
    }
}

pub fn f245(v0: (List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))) -> Option<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))> {
    let v1: List<(Bytes, Adt0)> = {
        let (h1735, _) = v0.clone();
        h1735
    };
    let v2: List<(Bytes, Adt0)> = {
        let (h1736, _) = {
            let (_, h1737) = v0.clone();
            h1737
        };
        h1736
    };
    let v3: List<(Bytes, Adt0)> = {
        let (_, h1738) = {
            let (_, h1739) = v0;
            h1739
        };
        h1738
    };
    let m1740 = v1.clone();
    match m1740.uncons() {
        None => {
            let m1741 = v2;
            match m1741.uncons() {
                None => {
                    None::<(List<(Bytes, Adt0)>, (List<(Bytes, Adt0)>, List<(Bytes, Adt0)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Adt0)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m1742 = v2.clone();
            match m1742.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Adt0)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f261({
                        let (h1743, _) = v8.clone();
                        h1743
                    }, {
                        let (h1744, _) = v6.clone();
                        h1744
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

pub fn f246(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m1745 = f60(v0, v1);
    match m1745 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            f262(v2)
        }
    }
}

pub fn f247(v0: u64, v1: u64) -> Bytes {
    f248({
        let a1746 = v0;
        let a1747 = v1;
        let a1748 = 0u64;
        nat_quot(a1746, a1747, a1748)
    })
}

pub fn f248(v0: u64) -> Bytes {
    f66(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a1749 = v0;
        let a1750 = 16u64;
        let a1751 = 0u64;
        nat_rem(a1749, a1750, a1751)
    }, 1u64)
}

pub fn f249(v0: u64) -> bool {
    if f168(v0) {
        true
    } else {
        let a1752 = 47u64;
        let a1753 = v0;
        if if nat_lt(a1752, a1753) {
            let a1754 = v0;
            let a1755 = 58u64;
            nat_lt(a1754, a1755)
        } else {
            false
        } {
            true
        } else {
            let a1756 = v0;
            let a1757 = 46u64;
            if nat_eq(a1756, a1757) {
                true
            } else {
                let a1758 = v0;
                let a1759 = 39u64;
                if nat_eq(a1758, a1759) {
                    true
                } else {
                    let a1760 = v0;
                    let a1761 = 47u64;
                    if nat_eq(a1760, a1761) {
                        true
                    } else {
                        let a1762 = v0;
                        let a1763 = 45u64;
                        nat_eq(a1762, a1763)
                    }
                }
            }
        }
    }
}

pub fn f250(v0: Bytes, v1: bool, v2: Adt0) -> bool {
    if v1 {
        true
    } else {
        let m1764 = f85(v2);
        match m1764 {
            None => {
                false
            }
            Some(v3) => {
                f72(v3, v0)
            }
        }
    }
}

pub fn f251(v0: Fn27, p1768: List<Adt0>, p1769: List<Adt0>) -> List<Adt0> {
    let m1767 = (p1768, p1769);
    {
        let mut m1767 = m1767;
        loop {
            let step = {
                let (v1, v2) = m1767;
                let m1765 = v2;
                match m1765.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Adt0>), List<Adt0>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt0>, List<Adt0>), List<Adt0>>(({
                            let c1766: Fn27 = v0.clone();
                            c1766.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m1767 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f252(v0: List<Adt0>, v1: Adt0) -> List<Adt0> {
    List::cons(v1, v0)
}

pub fn f253(v0: Adt16) -> Option<Adt16> {
    let m1771 = f263(match v0.clone() {
        Adt16::C0(h1770, _) => {
            (*h1770).clone()
        }
    });
    match m1771 {
        None => {
            None::<Adt16>
        }
        Some(v1) => {
            Some(Adt16::C0(std::rc::Rc::new(match v1.clone() {
                Adt18::C0(_, h1772) => {
                    (*h1772).clone()
                }
            }), List::cons(match v1 {
                Adt18::C0(h1773, _) => {
                    (*h1773).clone()
                }
            }, match v0 {
                Adt16::C0(_, h1774) => {
                    h1774
                }
            })))
        }
    }
}

pub fn f254(v0: Bytes, v1: u64, v2: Adt17) -> R<Option<Adt17>> {
    let v3: u64 = match v2.clone() {
        Adt17::C0(h1775, _) => {
            h1775
        }
    };
    let a1776 = v3;
    let a1777 = v1;
    if nat_lt(a1776, a1777) {
        let v4: u64 = f159(v0.clone(), v3)?;
        let a1778 = v4;
        let a1779 = 32u64;
        if if nat_lt(a1778, a1779) {
            true
        } else {
            let a1780 = v4;
            let a1781 = 34u64;
            if nat_eq(a1780, a1781) {
                true
            } else {
                let a1782 = v4;
                let a1783 = 92u64;
                if nat_eq(a1782, a1783) {
                    true
                } else {
                    let a1784 = v4;
                    let a1785 = 37u64;
                    if nat_eq(a1784, a1785) {
                        true
                    } else {
                        let a1786 = v4;
                        let a1787 = 127u64;
                        nat_eq(a1786, a1787)
                    }
                }
            }
        } {
            Ok(Some(Adt17::C0({
                let a1788 = v3;
                let a1789 = 1u64;
                nat_add(a1788, a1789)?
            }, List::cons(f264(v4), match v2 {
                Adt17::C0(_, h1790) => {
                    h1790
                }
            }))))
        } else {
            let a1791 = v4;
            let a1792 = 128u64;
            if nat_lt(a1791, a1792) {
                let v5: u64 = f265(v0.clone(), v1, v3)?;
                Ok(Some(Adt17::C0(v5, List::cons(f66(v0, v3, {
                    let a1793 = v5;
                    let a1794 = v3;
                    nat_sub(a1793, a1794)
                }), match v2 {
                    Adt17::C0(_, h1795) => {
                        h1795
                    }
                }))))
            } else {
                let v6: u64 = f201(v0.clone(), v3)?;
                let v7: u64 = f266(v0.clone(), v3)?;
                Ok(Some(Adt17::C0({
                    let a1796 = v3;
                    let a1797 = v6;
                    nat_add(a1796, a1797)?
                }, List::cons(if f267(v7)? {
                    f268(v7)
                } else {
                    f66(v0, v3, v6)
                }, match v2 {
                    Adt17::C0(_, h1798) => {
                        h1798
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt17>)
    }
}

pub fn f255(v0: List<Adt2>, v1: u64, v2: Bytes, v3: Adt15) -> R<Option<Adt15>> {
    let m1800 = match v3.clone() {
        Adt15::C0(_, _, _, h1799) => {
            h1799
        }
    };
    match m1800 {
        None => {
            if match v3.clone() {
                Adt15::C0(_, _, h1801, _) => {
                    h1801
                }
            } {
                let v5: u64 = match v3.clone() {
                    Adt15::C0(_, h1802, _, _) => {
                        h1802
                    }
                };
                let a1803 = f111(v0.clone(), v5);
                let a1804 = 3u64;
                if nat_eq(a1803, a1804) {
                    Ok(None::<Adt15>)
                } else {
                    let v6: Adt12 = f136(v0.clone(), v1, v5, v2)?;
                    let m1806 = match v6.clone() {
                        Adt12::C0(_, _, h1805) => {
                            h1805
                        }
                    };
                    match m1806 {
                        None => {
                            let a1810 = f111(v0, match v6.clone() {
                                Adt12::C0(_, h1809, _) => {
                                    h1809
                                }
                            });
                            let a1811 = 6u64;
                            if nat_eq(a1810, a1811) {
                                Ok(Some(Adt15::C0(List::cons(match v6.clone() {
                                    Adt12::C0(h1812, _, _) => {
                                        (*h1812).clone()
                                    }
                                }, match v3 {
                                    Adt15::C0(h1813, _, _, _) => {
                                        h1813
                                    }
                                }), {
                                    let a1815 = match v6 {
                                        Adt12::C0(_, h1814, _) => {
                                            h1814
                                        }
                                    };
                                    let a1816 = 1u64;
                                    nat_add(a1815, a1816)?
                                }, true, None::<Adt1>)))
                            } else {
                                Ok(Some(Adt15::C0(List::cons(match v6.clone() {
                                    Adt12::C0(h1817, _, _) => {
                                        (*h1817).clone()
                                    }
                                }, match v3 {
                                    Adt15::C0(h1818, _, _, _) => {
                                        h1818
                                    }
                                }), match v6 {
                                    Adt12::C0(_, h1819, _) => {
                                        h1819
                                    }
                                }, false, None::<Adt1>)))
                            }
                        }
                        Some(_) => {
                            Ok(Some(Adt15::C0(match v3 {
                                Adt15::C0(h1807, _, _, _) => {
                                    h1807
                                }
                            }, v5, false, match v6 {
                                Adt12::C0(_, _, h1808) => {
                                    h1808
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

pub fn f256(v0: List<Adt2>, v1: u64, v2: Adt13) -> R<Adt13> {
    let v3: u64 = match v2.clone() {
        Adt13::C0(h1820, _, _, _, _, _) => {
            h1820
        }
    };
    let a1822 = 256u64;
    let a1823 = match v2.clone() {
        Adt13::C0(_, h1821, _, _, _, _) => {
            h1821
        }
    };
    if nat_lt(a1822, a1823) {
        Ok(f269(v2, f18(v0, v1, v3), f179(Str::lit("nested more deeply than the notation reads"))))
    } else {
        let v4: u64 = f165(v0.clone(), v3);
        let a1824 = v4;
        let a1825 = 99u64;
        if nat_eq(a1824, a1825) {
            Ok(f269(v2, v1, f179(Str::lit("expected a value, found the end of the text"))))
        } else {
            let a1826 = v4;
            let a1827 = 11u64;
            if nat_eq(a1826, a1827) {
                Ok(f270(v2, {
                    let a1828 = v3;
                    let a1829 = 1u64;
                    nat_add(a1828, a1829)?
                }, Adt0::C2(f167(v0, v3))))
            } else {
                let a1830 = v4;
                let a1831 = 2u64;
                if nat_eq(a1830, a1831) {
                    f271(v2, {
                        let a1832 = v3;
                        let a1833 = 1u64;
                        nat_add(a1832, a1833)?
                    }, Adt14::C0(List::<Adt0>::nil()), 1u64)
                } else {
                    let a1834 = v4;
                    let a1835 = 0u64;
                    if nat_eq(a1834, a1835) {
                        f271(v2, {
                            let a1836 = v3;
                            let a1837 = 1u64;
                            nat_add(a1836, a1837)?
                        }, Adt14::C1(Bytes::lit(&[]), 0u64, List::<(Bytes, Adt0)>::nil()), 2u64)
                    } else {
                        let a1838 = v4;
                        let a1839 = 12u64;
                        if nat_eq(a1838, a1839) {
                            f272(v0.clone(), v1, v2, f18(v0, v1, v3))
                        } else {
                            Ok(f269(v2, f18(v0.clone(), v1, v3), f216(f179(Str::lit("expected a value, found ")), f133(v0, v3)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f257(v0: List<Adt2>, v1: Adt13) -> R<Adt13> {
    let a1841 = f165(v0, match v1.clone() {
        Adt13::C0(h1840, _, _, _, _, _) => {
            h1840
        }
    });
    let a1842 = 3u64;
    if nat_eq(a1841, a1842) {
        f273(v1)
    } else {
        Ok(Adt13::C0(match v1.clone() {
            Adt13::C0(h1843, _, _, _, _, _) => {
                h1843
            }
        }, match v1.clone() {
            Adt13::C0(_, h1844, _, _, _, _) => {
                h1844
            }
        }, 0u64, match v1 {
            Adt13::C0(_, _, _, h1845, _, _) => {
                h1845
            }
        }, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    }
}

pub fn f258(v0: List<Adt2>, v1: u64, v2: Adt13) -> R<Adt13> {
    let m1847 = match v2.clone() {
        Adt13::C0(_, _, _, h1846, _, _) => {
            h1846
        }
    };
    match m1847.uncons() {
        None => {
            Ok(f269(v2, 0u64, f179(Str::lit("no object is open"))))
        }
        Some((v3, v4)) => {
            let m1848 = v3;
            match m1848 {
                Adt14::C0(_) => {
                    Ok(f269(v2, 0u64, f179(Str::lit("no object is open"))))
                }
                Adt14::C1(_, _, v8) => {
                    let a1850 = f165(v0.clone(), match v2.clone() {
                        Adt13::C0(h1849, _, _, _, _, _) => {
                            h1849
                        }
                    });
                    let a1851 = 1u64;
                    if nat_eq(a1850, a1851) {
                        f273(v2)
                    } else {
                        f274(v0, v1, v2, v8, v4)
                    }
                }
            }
        }
    }
}

pub fn f259(v0: List<Adt2>, v1: Adt13) -> R<Adt13> {
    let m1853 = match v1.clone() {
        Adt13::C0(_, _, _, h1852, _, _) => {
            h1852
        }
    };
    match m1853.uncons() {
        None => {
            Ok(Adt13::C0(match v1.clone() {
                Adt13::C0(h1854, _, _, _, _, _) => {
                    h1854
                }
            }, match v1.clone() {
                Adt13::C0(_, h1855, _, _, _, _) => {
                    h1855
                }
            }, 9u64, List::<Adt14>::nil(), std::rc::Rc::new(match v1 {
                Adt13::C0(_, _, _, _, h1856, _) => {
                    (*h1856).clone()
                }
            }), None::<Adt1>))
        }
        Some((v2, v3)) => {
            let m1857 = v2;
            match m1857 {
                Adt14::C0(v4) => {
                    f275(v0, v1.clone(), List::cons(Adt14::C0(List::cons(match v1 {
                        Adt13::C0(_, _, _, _, h1858, _) => {
                            (*h1858).clone()
                        }
                    }, v4)), v3), 1u64, 4u64)
                }
                Adt14::C1(v5, v6, v7) => {
                    if f143(v7.clone(), v5.clone()) {
                        Ok(f269(v1, v6, f216(f216(f179(Str::lit("the member `")), v5), f179(Str::lit("` is written twice")))))
                    } else {
                        f275(v0, v1.clone(), List::cons(Adt14::C1(Bytes::lit(&[]), 0u64, List::cons((v5, match v1 {
                            Adt13::C0(_, _, _, _, h1859, _) => {
                                (*h1859).clone()
                            }
                        }), v7)), v3), 2u64, 5u64)
                    }
                }
            }
        }
    }
}

pub fn f260(v0: List<Adt2>, v1: u64, v2: Adt13, v3: u64, v4: Bytes) -> R<Adt13> {
    let a1861 = f165(v0.clone(), match v2.clone() {
        Adt13::C0(h1860, _, _, _, _, _) => {
            h1860
        }
    });
    let a1862 = v3;
    if nat_eq(a1861, a1862) {
        f273(v2)
    } else {
        Ok(f269(v2.clone(), f18(v0, v1, match v2 {
            Adt13::C0(h1863, _, _, _, _, _) => {
                h1863
            }
        }), v4))
    }
}

pub fn f261(v0: Bytes, v1: Bytes) -> bool {
    let a1868 = {
        let a1864 = v0;
        let a1865 = v1;
        compare_bytes(a1864, a1865)
    };
    let a1869 = {
        let a1866 = Bytes::lit(&[]);
        let a1867 = Bytes::lit(&[0x01]);
        compare_bytes(a1866, a1867)
    };
    equal(a1868, a1869)
}

pub fn f262(v0: u8) -> R<Option<u64>> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a1914 = {
            let a1890 = {
                let a1878 = {
                    let a1872 = {
                        let a1870 = v1;
                        let a1871 = 128u8;
                        fixed_u8::bit_and(a1870, a1871)
                    };
                    let a1873 = 128u8;
                    if equal(a1872, a1873) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a1879 = {
                    let a1876 = {
                        let a1874 = v1;
                        let a1875 = 64u8;
                        fixed_u8::bit_and(a1874, a1875)
                    };
                    let a1877 = 64u8;
                    if equal(a1876, a1877) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1878, a1879)?
            };
            let a1891 = {
                let a1888 = {
                    let a1882 = {
                        let a1880 = v1;
                        let a1881 = 32u8;
                        fixed_u8::bit_and(a1880, a1881)
                    };
                    let a1883 = 32u8;
                    if equal(a1882, a1883) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a1889 = {
                    let a1886 = {
                        let a1884 = v1;
                        let a1885 = 16u8;
                        fixed_u8::bit_and(a1884, a1885)
                    };
                    let a1887 = 16u8;
                    if equal(a1886, a1887) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1888, a1889)?
            };
            nat_add(a1890, a1891)?
        };
        let a1915 = {
            let a1912 = {
                let a1900 = {
                    let a1894 = {
                        let a1892 = v1;
                        let a1893 = 8u8;
                        fixed_u8::bit_and(a1892, a1893)
                    };
                    let a1895 = 8u8;
                    if equal(a1894, a1895) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a1901 = {
                    let a1898 = {
                        let a1896 = v1;
                        let a1897 = 4u8;
                        fixed_u8::bit_and(a1896, a1897)
                    };
                    let a1899 = 4u8;
                    if equal(a1898, a1899) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1900, a1901)?
            };
            let a1913 = {
                let a1910 = {
                    let a1904 = {
                        let a1902 = v1;
                        let a1903 = 2u8;
                        fixed_u8::bit_and(a1902, a1903)
                    };
                    let a1905 = 2u8;
                    if equal(a1904, a1905) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a1911 = {
                    let a1908 = {
                        let a1906 = v1;
                        let a1907 = 1u8;
                        fixed_u8::bit_and(a1906, a1907)
                    };
                    let a1909 = 1u8;
                    if equal(a1908, a1909) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a1910, a1911)?
            };
            nat_add(a1912, a1913)?
        };
        nat_add(a1914, a1915)?
    };
    let a1916 = v2;
    let a1917 = 48u64;
    if nat_lt(a1916, a1917) {
        Ok(None::<u64>)
    } else {
        let a1918 = v2;
        let a1919 = 57u64;
        if nat_le(a1918, a1919) {
            Ok(Some({
                let a1920 = v2;
                let a1921 = 48u64;
                nat_sub(a1920, a1921)
            }))
        } else {
            let a1922 = v2;
            let a1923 = 65u64;
            if nat_lt(a1922, a1923) {
                Ok(None::<u64>)
            } else {
                let a1924 = v2;
                let a1925 = 70u64;
                if nat_le(a1924, a1925) {
                    Ok(Some({
                        let a1926 = v2;
                        let a1927 = 55u64;
                        nat_sub(a1926, a1927)
                    }))
                } else {
                    let a1928 = v2;
                    let a1929 = 97u64;
                    if nat_lt(a1928, a1929) {
                        Ok(None::<u64>)
                    } else {
                        let a1930 = v2;
                        let a1931 = 102u64;
                        if nat_le(a1930, a1931) {
                            Ok(Some({
                                let a1932 = v2;
                                let a1933 = 87u64;
                                nat_sub(a1932, a1933)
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

pub fn f263(v0: Adt0) -> Option<Adt18> {
    let m1934 = v0;
    match m1934 {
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
        Adt0::C6(r1935, r1936) => {
            let v1 = (*r1935).clone();
            let v2 = (*r1936).clone();
            Some(Adt18::C0(std::rc::Rc::new(v1), std::rc::Rc::new(v2)))
        }
        Adt0::C7(_, _, _) => {
            None::<Adt18>
        }
    }
}

pub fn f264(v0: u64) -> Bytes {
    let a1937 = v0;
    let a1938 = 34u64;
    if nat_eq(a1937, a1938) {
        f64(Str::lit("\\\""))
    } else {
        let a1939 = v0;
        let a1940 = 92u64;
        if nat_eq(a1939, a1940) {
            f64(Str::lit("\\\\"))
        } else {
            let a1941 = v0;
            let a1942 = 8u64;
            if nat_eq(a1941, a1942) {
                f64(Str::lit("\\b"))
            } else {
                let a1943 = v0;
                let a1944 = 12u64;
                if nat_eq(a1943, a1944) {
                    f64(Str::lit("\\f"))
                } else {
                    let a1945 = v0;
                    let a1946 = 10u64;
                    if nat_eq(a1945, a1946) {
                        f64(Str::lit("\\n"))
                    } else {
                        let a1947 = v0;
                        let a1948 = 13u64;
                        if nat_eq(a1947, a1948) {
                            f64(Str::lit("\\r"))
                        } else {
                            let a1949 = v0;
                            let a1950 = 9u64;
                            if nat_eq(a1949, a1950) {
                                f64(Str::lit("\\t"))
                            } else {
                                f200(f64(Str::lit("\\u00")), f276(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f265(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h1951, _) = f81(Fn12::F277(v1, v0), {
        let a1952 = v1;
        let a1953 = v2;
        nat_sub(a1952, a1953)
    }, v2)?;
    Ok(h1951)
}

pub fn f266(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f159(v0.clone(), v1)?;
    let v3: u64 = {
        let a1956 = f159(v0.clone(), {
            let a1954 = v1;
            let a1955 = 1u64;
            nat_add(a1954, a1955)?
        })?;
        let a1957 = 128u64;
        nat_sub(a1956, a1957)
    };
    let v4: u64 = {
        let a1960 = f159(v0.clone(), {
            let a1958 = v1;
            let a1959 = 2u64;
            nat_add(a1958, a1959)?
        })?;
        let a1961 = 128u64;
        nat_sub(a1960, a1961)
    };
    let a1962 = v2;
    let a1963 = 128u64;
    if nat_lt(a1962, a1963) {
        Ok(v2)
    } else {
        let a1964 = v2;
        let a1965 = 224u64;
        if nat_lt(a1964, a1965) {
            let a1970 = {
                let a1968 = {
                    let a1966 = v2;
                    let a1967 = 192u64;
                    nat_sub(a1966, a1967)
                };
                let a1969 = 64u64;
                nat_mul(a1968, a1969)?
            };
            let a1971 = v3;
            nat_add(a1970, a1971)
        } else {
            let a1972 = v2;
            let a1973 = 240u64;
            if nat_lt(a1972, a1973) {
                let a1982 = {
                    let a1976 = {
                        let a1974 = v2;
                        let a1975 = 224u64;
                        nat_sub(a1974, a1975)
                    };
                    let a1977 = 4096u64;
                    nat_mul(a1976, a1977)?
                };
                let a1983 = {
                    let a1980 = {
                        let a1978 = v3;
                        let a1979 = 64u64;
                        nat_mul(a1978, a1979)?
                    };
                    let a1981 = v4;
                    nat_add(a1980, a1981)?
                };
                nat_add(a1982, a1983)
            } else {
                let a2000 = {
                    let a1986 = {
                        let a1984 = v2;
                        let a1985 = 240u64;
                        nat_sub(a1984, a1985)
                    };
                    let a1987 = 262144u64;
                    nat_mul(a1986, a1987)?
                };
                let a2001 = {
                    let a1998 = {
                        let a1988 = v3;
                        let a1989 = 4096u64;
                        nat_mul(a1988, a1989)?
                    };
                    let a1999 = {
                        let a1996 = {
                            let a1990 = v4;
                            let a1991 = 64u64;
                            nat_mul(a1990, a1991)?
                        };
                        let a1997 = {
                            let a1994 = f159(v0, {
                                let a1992 = v1;
                                let a1993 = 3u64;
                                nat_add(a1992, a1993)?
                            })?;
                            let a1995 = 128u64;
                            nat_sub(a1994, a1995)
                        };
                        nat_add(a1996, a1997)?
                    };
                    nat_add(a1998, a1999)?
                };
                nat_add(a2000, a2001)
            }
        }
    }
}

pub fn f267(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a2003 = {
            let a2002 = f278();
            length_bytes(a2002)
        };
        let a2004 = 6u64;
        let a2005 = 0u64;
        nat_quot(a2003, a2004, a2005)
    };
    let v2: u64 = {
        let m2008 = {
            let (h2007, _) = f279(Fn28::F280(v0), 32u64, Adt19::C0(0u64, v1))?;
            h2007
        };
        match m2008 {
            Adt19::C0(h2006, _) => {
                h2006
            }
        }
    };
    let a2009 = v2;
    let a2010 = v1;
    if nat_lt(a2009, a2010) {
        let a2011 = f281(v2, 0u64)?;
        let a2012 = v0;
        Ok(nat_le(a2011, a2012))
    } else {
        Ok(false)
    }
}

pub fn f268(v0: u64) -> Bytes {
    let a2013 = v0;
    let a2014 = 65536u64;
    if nat_lt(a2013, a2014) {
        f200(f64(Str::lit("\\u")), f228(v0))
    } else {
        f200(f64(Str::lit("\\U")), f200(f228({
            let a2015 = v0;
            let a2016 = 65536u64;
            let a2017 = 0u64;
            nat_quot(a2015, a2016, a2017)
        }), f228(v0)))
    }
}

pub fn f269(v0: Adt13, v1: u64, v2: Bytes) -> Adt13 {
    Adt13::C0(match v0.clone() {
        Adt13::C0(h2018, _, _, _, _, _) => {
            h2018
        }
    }, match v0.clone() {
        Adt13::C0(_, h2019, _, _, _, _) => {
            h2019
        }
    }, 9u64, match v0.clone() {
        Adt13::C0(_, _, _, h2020, _, _) => {
            h2020
        }
    }, std::rc::Rc::new(match v0 {
        Adt13::C0(_, _, _, _, h2021, _) => {
            (*h2021).clone()
        }
    }), Some(f282(v1, v2)))
}

pub fn f270(v0: Adt13, v1: u64, v2: Adt0) -> Adt13 {
    Adt13::C0(v1, match v0.clone() {
        Adt13::C0(_, h2022, _, _, _, _) => {
            h2022
        }
    }, 3u64, match v0 {
        Adt13::C0(_, _, _, h2023, _, _) => {
            h2023
        }
    }, std::rc::Rc::new(v2), None::<Adt1>)
}

pub fn f271(v0: Adt13, v1: u64, v2: Adt14, v3: u64) -> R<Adt13> {
    Ok(Adt13::C0(v1, {
        let a2025 = match v0.clone() {
            Adt13::C0(_, h2024, _, _, _, _) => {
                h2024
            }
        };
        let a2026 = 1u64;
        nat_add(a2025, a2026)?
    }, v3, List::cons(v2, match v0 {
        Adt13::C0(_, _, _, h2027, _, _) => {
            h2027
        }
    }), std::rc::Rc::new(Adt0::C5), None::<Adt1>))
}

pub fn f272(v0: List<Adt2>, _: u64, v2: Adt13, v3: u64) -> R<Adt13> {
    let v4: u64 = match v2.clone() {
        Adt13::C0(h2028, _, _, _, _, _) => {
            h2028
        }
    };
    let v5: Bytes = f167(v0.clone(), v4);
    let a2029 = v5.clone();
    let a2030 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a2029, a2030) {
        Ok(f270(v2, {
            let a2031 = v4;
            let a2032 = 1u64;
            nat_add(a2031, a2032)?
        }, Adt0::C0(true)))
    } else {
        let a2033 = v5.clone();
        let a2034 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        if equal(a2033, a2034) {
            Ok(f270(v2, {
                let a2035 = v4;
                let a2036 = 1u64;
                nat_add(a2035, a2036)?
            }, Adt0::C0(false)))
        } else {
            if f283(v5.clone())? {
                let m2037 = f284(v5.clone())?;
                match m2037 {
                    None => {
                        Ok(f269(v2, v3, f216(f216(f179(Str::lit("`")), v5), f179(Str::lit("` does not fit a 64-bit integer")))))
                    }
                    Some(v6) => {
                        Ok(f270(v2, {
                            let a2038 = v4;
                            let a2039 = 1u64;
                            nat_add(a2038, a2039)?
                        }, v6))
                    }
                }
            } else {
                if f121(v5.clone())? {
                    let a2042 = f165(v0, {
                        let a2040 = v4;
                        let a2041 = 1u64;
                        nat_add(a2040, a2041)?
                    });
                    let a2043 = 0u64;
                    if nat_eq(a2042, a2043) {
                        f271(v2, {
                            let a2044 = v4;
                            let a2045 = 2u64;
                            nat_add(a2044, a2045)?
                        }, Adt14::C1(Bytes::lit(&[]), 0u64, List::cons((f179(Str::lit("kind")), Adt0::C2(v5)), List::<(Bytes, Adt0)>::nil())), 2u64)
                    } else {
                        Ok(f270(v2, {
                            let a2046 = v4;
                            let a2047 = 1u64;
                            nat_add(a2046, a2047)?
                        }, Adt0::C2(v5)))
                    }
                } else {
                    Ok(f269(v2, v3, f216(f216(f179(Str::lit("`")), v5), f179(Str::lit("` is not a name; quote it to write a string")))))
                }
            }
        }
    }
}

pub fn f273(v0: Adt13) -> R<Adt13> {
    let m2049 = match v0.clone() {
        Adt13::C0(_, _, _, h2048, _, _) => {
            h2048
        }
    };
    match m2049.uncons() {
        None => {
            Ok(f269(v0, 0u64, f179(Str::lit("nothing to close"))))
        }
        Some((v1, v2)) => {
            let m2050 = v1;
            match m2050 {
                Adt14::C0(v3) => {
                    Ok(Adt13::C0({
                        let a2052 = match v0.clone() {
                            Adt13::C0(h2051, _, _, _, _, _) => {
                                h2051
                            }
                        };
                        let a2053 = 1u64;
                        nat_add(a2052, a2053)?
                    }, {
                        let a2055 = match v0 {
                            Adt13::C0(_, h2054, _, _, _, _) => {
                                h2054
                            }
                        };
                        let a2056 = 1u64;
                        nat_sub(a2055, a2056)
                    }, 3u64, v2, std::rc::Rc::new(Adt0::C3(std::rc::Rc::new(f27(v3)))), None::<Adt1>))
                }
                Adt14::C1(_, _, v6) => {
                    Ok(Adt13::C0({
                        let a2058 = match v0.clone() {
                            Adt13::C0(h2057, _, _, _, _, _) => {
                                h2057
                            }
                        };
                        let a2059 = 1u64;
                        nat_add(a2058, a2059)?
                    }, {
                        let a2061 = match v0 {
                            Adt13::C0(_, h2060, _, _, _, _) => {
                                h2060
                            }
                        };
                        let a2062 = 1u64;
                        nat_sub(a2061, a2062)
                    }, 3u64, v2, std::rc::Rc::new(Adt0::C4(std::rc::Rc::new(f19(f20(v6)?)))), None::<Adt1>))
                }
            }
        }
    }
}

pub fn f274(v0: List<Adt2>, v1: u64, v2: Adt13, v3: List<(Bytes, Adt0)>, v4: List<Adt14>) -> R<Adt13> {
    let v5: u64 = match v2.clone() {
        Adt13::C0(h2063, _, _, _, _, _) => {
            h2063
        }
    };
    let v6: u64 = f165(v0.clone(), v5);
    let v7: Bytes = f167(v0.clone(), v5);
    let a2064 = v6;
    let a2065 = 11u64;
    if if nat_eq(a2064, a2065) {
        true
    } else {
        let a2066 = v6;
        let a2067 = 12u64;
        if nat_eq(a2066, a2067) {
            f121(v7.clone())?
        } else {
            false
        }
    } {
        let a2070 = f165(v0.clone(), {
            let a2068 = v5;
            let a2069 = 1u64;
            nat_add(a2068, a2069)?
        });
        let a2071 = 7u64;
        if nat_eq(a2070, a2071) {
            Ok(Adt13::C0({
                let a2072 = v5;
                let a2073 = 2u64;
                nat_add(a2072, a2073)?
            }, match v2 {
                Adt13::C0(_, h2074, _, _, _, _) => {
                    h2074
                }
            }, 0u64, List::cons(Adt14::C1(v7, f18(v0, v1, v5), v3), v4), std::rc::Rc::new(Adt0::C5), None::<Adt1>))
        } else {
            Ok(f269(v2, f18(v0, v1, {
                let a2075 = v5;
                let a2076 = 1u64;
                nat_add(a2075, a2076)?
            }), f179(Str::lit("expected `:` after a member name"))))
        }
    } else {
        Ok(f269(v2, f18(v0, v1, v5), f179(Str::lit("expected a member name"))))
    }
}

pub fn f275(v0: List<Adt2>, v1: Adt13, v2: List<Adt14>, v3: u64, v4: u64) -> R<Adt13> {
    let a2078 = f165(v0, match v1.clone() {
        Adt13::C0(h2077, _, _, _, _, _) => {
            h2077
        }
    });
    let a2079 = 6u64;
    if nat_eq(a2078, a2079) {
        Ok(Adt13::C0({
            let a2081 = match v1.clone() {
                Adt13::C0(h2080, _, _, _, _, _) => {
                    h2080
                }
            };
            let a2082 = 1u64;
            nat_add(a2081, a2082)?
        }, match v1 {
            Adt13::C0(_, h2083, _, _, _, _) => {
                h2083
            }
        }, v3, v2, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    } else {
        Ok(Adt13::C0(match v1.clone() {
            Adt13::C0(h2084, _, _, _, _, _) => {
                h2084
            }
        }, match v1 {
            Adt13::C0(_, h2085, _, _, _, _) => {
                h2085
            }
        }, v4, v2, std::rc::Rc::new(Adt0::C5), None::<Adt1>))
    }
}

pub fn f276(v0: u64) -> Bytes {
    f200(f247(v0, 16u64), f248(v0))
}

pub fn f277(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f285(v1, v0, v2)
}

pub fn f278() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f279(v0: Fn28, p2090: u64, p2091: Adt19) -> R<(Adt19, bool)> {
    let m2089 = (p2090, p2091);
    {
        let mut m2089 = m2089;
        loop {
            let step = {
                let (v1, v2) = m2089;
                let m2086 = v1;
                if m2086 == 0 {
                    Err::<(u64, Adt19), R<(Adt19, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2086 - 1;
                    let m2088 = {
                        let c2087: Fn28 = v0.clone();
                        c2087.apply(v2.clone())?
                    };
                    match m2088 {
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
                Ok(next) => { m2089 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f280(v0: u64, v1: Adt19) -> R<Option<Adt19>> {
    f286(v0, v1)
}

pub fn f281(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a2094 = {
            let a2092 = v0;
            let a2093 = 6u64;
            nat_mul(a2092, a2093)?
        };
        let a2095 = v1;
        nat_add(a2094, a2095)?
    };
    let a2106 = {
        let a2096 = f159(f278(), v2)?;
        let a2097 = 65536u64;
        nat_mul(a2096, a2097)?
    };
    let a2107 = {
        let a2104 = {
            let a2100 = f159(f278(), {
                let a2098 = v2;
                let a2099 = 1u64;
                nat_add(a2098, a2099)?
            })?;
            let a2101 = 256u64;
            nat_mul(a2100, a2101)?
        };
        let a2105 = f159(f278(), {
            let a2102 = v2;
            let a2103 = 2u64;
            nat_add(a2102, a2103)?
        })?;
        nat_add(a2104, a2105)?
    };
    nat_add(a2106, a2107)
}

pub fn f282(v0: u64, v1: Bytes) -> Adt1 {
    Adt1::C0(v0, v1)
}

pub fn f283(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a2108 = f169(v0.clone(), 0u64)?;
        let a2109 = 45u64;
        if nat_eq(a2108, a2109) {
            1u64
        } else {
            0u64
        }
    };
    let a2111 = v1;
    let a2112 = {
        let a2110 = v0.clone();
        length_bytes(a2110)
    };
    if nat_lt(a2111, a2112) {
        let a2114 = f172(v0.clone(), v1)?;
        let a2115 = {
            let a2113 = v0;
            length_bytes(a2113)
        };
        Ok(nat_eq(a2114, a2115))
    } else {
        Ok(false)
    }
}

pub fn f284(v0: Bytes) -> R<Option<Adt0>> {
    let v1: bool = {
        let a2116 = f169(v0.clone(), 0u64)?;
        let a2117 = 45u64;
        nat_eq(a2116, a2117)
    };
    let v2: u64 = if v1 {
        1u64
    } else {
        0u64
    };
    let v3: u64 = f287(v0.clone(), v2)?;
    let v4: Bytes = f66(v0.clone(), v3, {
        let a2119 = {
            let a2118 = v0;
            length_bytes(a2118)
        };
        let a2120 = v3;
        nat_sub(a2119, a2120)
    });
    let a2122 = {
        let a2121 = v4.clone();
        length_bytes(a2121)
    };
    let a2123 = 0u64;
    if nat_eq(a2122, a2123) {
        Ok(Some(Adt0::C1(false, 0u64)))
    } else {
        let a2125 = 19u64;
        let a2126 = {
            let a2124 = v4.clone();
            length_bytes(a2124)
        };
        if nat_lt(a2125, a2126) {
            Ok(None::<Adt0>)
        } else {
            let m2127 = f288(v4)?;
            match m2127 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v5) => {
                    if f289(v1, v5) {
                        Ok(Some(Adt0::C1(v1, v5)))
                    } else {
                        Ok(None::<Adt0>)
                    }
                }
            }
        }
    }
}

pub fn f285(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a2128 = v2;
    let a2129 = v1;
    if nat_lt(a2128, a2129) {
        if f290(f159(v0, v2)?) {
            Ok(Some({
                let a2130 = v2;
                let a2131 = 1u64;
                nat_add(a2130, a2131)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f286(v0: u64, v1: Adt19) -> R<Option<Adt19>> {
    let v2: u64 = match v1.clone() {
        Adt19::C0(h2132, _) => {
            h2132
        }
    };
    let v3: u64 = match v1 {
        Adt19::C0(_, h2133) => {
            h2133
        }
    };
    let a2134 = v2;
    let a2135 = v3;
    if nat_lt(a2134, a2135) {
        let v4: u64 = {
            let a2138 = {
                let a2136 = v2;
                let a2137 = v3;
                nat_add(a2136, a2137)?
            };
            let a2139 = 2u64;
            let a2140 = 0u64;
            nat_quot(a2138, a2139, a2140)
        };
        let a2141 = f281(v4, 3u64)?;
        let a2142 = v0;
        if nat_lt(a2141, a2142) {
            Ok(Some(Adt19::C0({
                let a2143 = v4;
                let a2144 = 1u64;
                nat_add(a2143, a2144)?
            }, v3)))
        } else {
            Ok(Some(Adt19::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt19>)
    }
}

pub fn f287(v0: Bytes, v1: u64) -> R<u64> {
    let (h2145, _) = f81(Fn12::F291(v0.clone()), {
        let a2147 = {
            let a2146 = v0;
            length_bytes(a2146)
        };
        let a2148 = 1u64;
        nat_add(a2147, a2148)?
    }, v1)?;
    Ok(h2145)
}

pub fn f288(v0: Bytes) -> R<Option<u64>> {
    if f292(v0.clone())? {
        Ok(Some({
            let (_, h2149) = {
                let (h2150, _) = f293(Fn29::F294(v0.clone()), {
                    let a2151 = v0;
                    length_bytes(a2151)
                }, (0u64, 0u64))?;
                h2150
            };
            h2149
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f289(v0: bool, v1: u64) -> bool {
    if v0 {
        let a2152 = 0u64;
        let a2153 = v1;
        if nat_lt(a2152, a2153) {
            let a2154 = v1;
            let a2155 = 9223372036854775808u64;
            nat_le(a2154, a2155)
        } else {
            false
        }
    } else {
        let a2156 = v1;
        let a2157 = 9223372036854775807u64;
        nat_le(a2156, a2157)
    }
}

pub fn f290(v0: u64) -> bool {
    let a2158 = v0;
    let a2159 = 32u64;
    if nat_lt(a2158, a2159) {
        false
    } else {
        let a2160 = v0;
        let a2161 = 127u64;
        if nat_lt(a2160, a2161) {
            let a2162 = v0;
            let a2163 = 34u64;
            if nat_eq(a2162, a2163) {
                false
            } else {
                let a2164 = v0;
                let a2165 = 92u64;
                if nat_eq(a2164, a2165) {
                    false
                } else {
                    let a2168 = {
                        let a2166 = v0;
                        let a2167 = 37u64;
                        nat_eq(a2166, a2167)
                    };
                    bool_not(a2168)
                }
            }
        } else {
            false
        }
    }
}

pub fn f291(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f295(v0, v1)
}

pub fn f292(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a2169 = v0.clone();
        length_bytes(a2169)
    };
    let a2170 = 0u64;
    let a2171 = v1;
    if nat_lt(a2170, a2171) {
        let a2172 = f296(v0.clone())?;
        let a2173 = v1;
        if nat_eq(a2172, a2173) {
            let a2174 = 1u64;
            let a2175 = v1;
            if nat_lt(a2174, a2175) {
                let m2178 = {
                    let a2176 = v0;
                    let a2177 = 0u64;
                    index_bytes(a2176, a2177)
                };
                match m2178 {
                    None => {
                        Ok(false)
                    }
                    Some(v2) => {
                        let a2179 = v2;
                        let a2180 = 48u8;
                        Ok(!equal(a2179, a2180))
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

pub fn f293(v0: Fn29, p2185: u64, p2186: (u64, u64)) -> R<((u64, u64), bool)> {
    let m2184 = (p2185, p2186);
    {
        let mut m2184 = m2184;
        loop {
            let step = {
                let (v1, v2) = m2184;
                let m2181 = v1;
                if m2181 == 0 {
                    Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m2181 - 1;
                    let m2183 = {
                        let c2182: Fn29 = v0.clone();
                        c2182.apply(v2)?
                    };
                    match m2183 {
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
                Ok(next) => { m2184 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f294(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    f297(v0, v1)
}

pub fn f295(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let a2187 = f169(v0, v1)?;
    let a2188 = 48u64;
    if nat_eq(a2187, a2188) {
        Ok(Some({
            let a2189 = v1;
            let a2190 = 1u64;
            nat_add(a2189, a2190)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f296(v0: Bytes) -> R<u64> {
    let (h2191, _) = f81(Fn12::F298(v0.clone()), {
        let a2192 = v0;
        length_bytes(a2192)
    }, 0u64)?;
    Ok(h2191)
}

pub fn f297(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    let m2196 = {
        let a2194 = v0;
        let a2195 = {
            let (h2193, _) = v1;
            h2193
        };
        index_bytes(a2194, a2195)
    };
    match m2196 {
        None => {
            Ok(None::<(u64, u64)>)
        }
        Some(v2) => {
            Ok(Some(({
                let a2198 = {
                    let (h2197, _) = v1;
                    h2197
                };
                let a2199 = 1u64;
                nat_add(a2198, a2199)?
            }, {
                let a2203 = {
                    let a2201 = {
                        let (_, h2200) = v1;
                        h2200
                    };
                    let a2202 = 10u64;
                    nat_mul(a2201, a2202)?
                };
                let a2204 = f299(v2)?;
                nat_add(a2203, a2204)?
            })))
        }
    }
}

pub fn f298(v0: Bytes, v1: u64) -> R<Option<u64>> {
    let m2207 = {
        let a2205 = v0;
        let a2206 = v1;
        index_bytes(a2205, a2206)
    };
    match m2207 {
        None => {
            Ok(None::<u64>)
        }
        Some(v2) => {
            if f300(v2)? {
                Ok(Some({
                    let a2208 = v1;
                    let a2209 = 1u64;
                    nat_add(a2208, a2209)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f299(v0: u8) -> R<u64> {
    let a2256 = {
        let v1: u8 = v0;
        let a2254 = {
            let a2230 = {
                let a2218 = {
                    let a2212 = {
                        let a2210 = v1;
                        let a2211 = 128u8;
                        fixed_u8::bit_and(a2210, a2211)
                    };
                    let a2213 = 128u8;
                    if equal(a2212, a2213) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a2219 = {
                    let a2216 = {
                        let a2214 = v1;
                        let a2215 = 64u8;
                        fixed_u8::bit_and(a2214, a2215)
                    };
                    let a2217 = 64u8;
                    if equal(a2216, a2217) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2218, a2219)?
            };
            let a2231 = {
                let a2228 = {
                    let a2222 = {
                        let a2220 = v1;
                        let a2221 = 32u8;
                        fixed_u8::bit_and(a2220, a2221)
                    };
                    let a2223 = 32u8;
                    if equal(a2222, a2223) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2229 = {
                    let a2226 = {
                        let a2224 = v1;
                        let a2225 = 16u8;
                        fixed_u8::bit_and(a2224, a2225)
                    };
                    let a2227 = 16u8;
                    if equal(a2226, a2227) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2228, a2229)?
            };
            nat_add(a2230, a2231)?
        };
        let a2255 = {
            let a2252 = {
                let a2240 = {
                    let a2234 = {
                        let a2232 = v1;
                        let a2233 = 8u8;
                        fixed_u8::bit_and(a2232, a2233)
                    };
                    let a2235 = 8u8;
                    if equal(a2234, a2235) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2241 = {
                    let a2238 = {
                        let a2236 = v1;
                        let a2237 = 4u8;
                        fixed_u8::bit_and(a2236, a2237)
                    };
                    let a2239 = 4u8;
                    if equal(a2238, a2239) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2240, a2241)?
            };
            let a2253 = {
                let a2250 = {
                    let a2244 = {
                        let a2242 = v1;
                        let a2243 = 2u8;
                        fixed_u8::bit_and(a2242, a2243)
                    };
                    let a2245 = 2u8;
                    if equal(a2244, a2245) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2251 = {
                    let a2248 = {
                        let a2246 = v1;
                        let a2247 = 1u8;
                        fixed_u8::bit_and(a2246, a2247)
                    };
                    let a2249 = 1u8;
                    if equal(a2248, a2249) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2250, a2251)?
            };
            nat_add(a2252, a2253)?
        };
        nat_add(a2254, a2255)?
    };
    let a2257 = 48u64;
    Ok(nat_sub(a2256, a2257))
}

pub fn f300(v0: u8) -> R<bool> {
    let v2: u64 = {
        let v1: u8 = v0;
        let a2302 = {
            let a2278 = {
                let a2266 = {
                    let a2260 = {
                        let a2258 = v1;
                        let a2259 = 128u8;
                        fixed_u8::bit_and(a2258, a2259)
                    };
                    let a2261 = 128u8;
                    if equal(a2260, a2261) {
                        128u64
                    } else {
                        0u64
                    }
                };
                let a2267 = {
                    let a2264 = {
                        let a2262 = v1;
                        let a2263 = 64u8;
                        fixed_u8::bit_and(a2262, a2263)
                    };
                    let a2265 = 64u8;
                    if equal(a2264, a2265) {
                        64u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2266, a2267)?
            };
            let a2279 = {
                let a2276 = {
                    let a2270 = {
                        let a2268 = v1;
                        let a2269 = 32u8;
                        fixed_u8::bit_and(a2268, a2269)
                    };
                    let a2271 = 32u8;
                    if equal(a2270, a2271) {
                        32u64
                    } else {
                        0u64
                    }
                };
                let a2277 = {
                    let a2274 = {
                        let a2272 = v1;
                        let a2273 = 16u8;
                        fixed_u8::bit_and(a2272, a2273)
                    };
                    let a2275 = 16u8;
                    if equal(a2274, a2275) {
                        16u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2276, a2277)?
            };
            nat_add(a2278, a2279)?
        };
        let a2303 = {
            let a2300 = {
                let a2288 = {
                    let a2282 = {
                        let a2280 = v1;
                        let a2281 = 8u8;
                        fixed_u8::bit_and(a2280, a2281)
                    };
                    let a2283 = 8u8;
                    if equal(a2282, a2283) {
                        8u64
                    } else {
                        0u64
                    }
                };
                let a2289 = {
                    let a2286 = {
                        let a2284 = v1;
                        let a2285 = 4u8;
                        fixed_u8::bit_and(a2284, a2285)
                    };
                    let a2287 = 4u8;
                    if equal(a2286, a2287) {
                        4u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2288, a2289)?
            };
            let a2301 = {
                let a2298 = {
                    let a2292 = {
                        let a2290 = v1;
                        let a2291 = 2u8;
                        fixed_u8::bit_and(a2290, a2291)
                    };
                    let a2293 = 2u8;
                    if equal(a2292, a2293) {
                        2u64
                    } else {
                        0u64
                    }
                };
                let a2299 = {
                    let a2296 = {
                        let a2294 = v1;
                        let a2295 = 1u8;
                        fixed_u8::bit_and(a2294, a2295)
                    };
                    let a2297 = 1u8;
                    if equal(a2296, a2297) {
                        1u64
                    } else {
                        0u64
                    }
                };
                nat_add(a2298, a2299)?
            };
            nat_add(a2300, a2301)?
        };
        nat_add(a2302, a2303)?
    };
    let a2304 = 48u64;
    let a2305 = v2;
    if nat_le(a2304, a2305) {
        let a2306 = v2;
        let a2307 = 57u64;
        Ok(nat_le(a2306, a2307))
    } else {
        Ok(false)
    }
}

pub fn run(p0: Adt0, p1: Bytes, p2: Bytes) -> R<Result<Adt0, Adt1>> {
    f0(p0, p1, p2)
}
