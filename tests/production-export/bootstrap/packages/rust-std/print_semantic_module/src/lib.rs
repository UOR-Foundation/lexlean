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
    C6,
    C7,
    C8,
    C9,
    C10,
    C11,
    C12,
    C13,
    C14,
}

#[derive(Clone)]
pub enum Adt3 {
    C0(std::rc::Rc<Adt0>, Option<Adt0>),
}

#[derive(Clone)]
pub enum Adt4 {
    C0(std::rc::Rc<Adt0>, u64),
}

#[derive(Clone)]
pub enum Adt5 {
    C0(std::rc::Rc<Adt0>, List<Adt0>),
}

#[derive(Clone)]
pub enum Adt6 {
    C0,
    C1(Bytes),
    C2(std::rc::Rc<Adt6>, std::rc::Rc<Adt6>),
    C3(u64, std::rc::Rc<Adt6>),
    C4,
    C5,
    C6(std::rc::Rc<Adt6>),
}

#[derive(Clone)]
pub enum Adt7 {
    C0(List<Bytes>, u64, List<Adt8>),
}

#[derive(Clone)]
pub enum Adt8 {
    C0(u64, bool, std::rc::Rc<Adt6>),
}

#[derive(Clone)]
pub enum Adt9 {
    C0(Option<Adt0>),
    C1(Bytes),
    C2,
    C3,
    C4,
    C5,
    C6,
}

#[derive(Clone)]
pub enum Adt10 {
    C0(Bytes, std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
}

#[derive(Clone)]
pub enum Adt11 {
    C0(std::rc::Rc<Adt0>, std::rc::Rc<Adt0>),
}

#[derive(Clone)]
pub enum Adt12 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Adt13 {
    C0(u64, List<Bytes>),
}

#[derive(Clone)]
pub enum Adt14 {
    C0(u64, u64, bool, List<Adt8>, List<Adt8>, Option<bool>),
}

#[derive(Clone)]
pub enum Adt15 {
    C0(u64, u64),
}

#[derive(Clone)]
pub enum Fn0 {
    F10(std::rc::Rc<Adt2>, std::rc::Rc<Adt0>),
}

impl Fn0 {
    pub fn apply(&self, p0: (bool, Bytes), p1: Adt0) -> R<(bool, Bytes)> {
        match self {
            Fn0::F10(k0, k1) => f10((**k0).clone(), (**k1).clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn1 {
    F15(Bytes),
}

impl Fn1 {
    pub fn apply(&self, p0: Adt3) -> Option<Adt3> {
        match self {
            Fn1::F15(k0) => f15(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn2 {
    F17,
}

impl Fn2 {
    pub fn apply(&self, p0: Adt4) -> R<Option<Adt4>> {
        match self {
            Fn2::F17 => f17(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn3 {
    F27,
}

impl Fn3 {
    pub fn apply(&self, p0: Adt5) -> Option<Adt5> {
        match self {
            Fn3::F27 => f27(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn4 {
    F42,
}

impl Fn4 {
    pub fn apply(&self, p0: List<Adt0>, p1: Adt0) -> List<Adt0> {
        match self {
            Fn4::F42 => f42(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn5 {
    F48(std::rc::Rc<Adt0>),
}

impl Fn5 {
    pub fn apply(&self, p0: Adt0) -> R<Option<Adt0>> {
        match self {
            Fn5::F48(k0) => f48((**k0).clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn6 {
    F51(u64, u64),
}

impl Fn6 {
    pub fn apply(&self, p0: Adt7) -> R<Option<Adt7>> {
        match self {
            Fn6::F51(k0, k1) => f51(*k0, *k1, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn7 {
    F72,
    F114(Bytes, Bytes),
    F120,
}

impl Fn7 {
    pub fn apply(&self, p0: List<Adt6>, p1: Adt6) -> List<Adt6> {
        match self {
            Fn7::F72 => f72(p0, p1),
            Fn7::F114(k0, k1) => f114(k0.clone(), k1.clone(), p0, p1),
            Fn7::F120 => f120(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn8 {
    F84(Bytes),
}

impl Fn8 {
    pub fn apply(&self, p0: Adt12) -> R<Option<Adt12>> {
        match self {
            Fn8::F84(k0) => f84(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn9 {
    F105,
}

impl Fn9 {
    pub fn apply(&self, p0: Adt6, p1: Adt6) -> Adt6 {
        match self {
            Fn9::F105 => f105(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn10 {
    F107(Bytes),
}

impl Fn10 {
    pub fn apply(&self, p0: Adt6, p1: (Bytes, Adt6)) -> Adt6 {
        match self {
            Fn10::F107(k0) => f107(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn11 {
    F116(Bytes),
}

impl Fn11 {
    pub fn apply(&self, p0: (bool, List<Adt6>), p1: Adt6) -> (bool, List<Adt6>) {
        match self {
            Fn11::F116(k0) => f116(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn12 {
    F119,
}

impl Fn12 {
    pub fn apply(&self, p0: (bool, Adt6), p1: Adt6) -> (bool, Adt6) {
        match self {
            Fn12::F119 => f119(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn13 {
    F123(Option<Bytes>),
    F255,
}

impl Fn13 {
    pub fn apply(&self, p0: List<(Bytes, Adt6)>, p1: (Bytes, Adt6)) -> R<List<(Bytes, Adt6)>> {
        match self {
            Fn13::F123(k0) => f123(k0.clone(), p0, p1),
            Fn13::F255 => Ok(f255(p0, p1)),
        }
    }
}

#[derive(Clone)]
pub enum Fn14 {
    F125,
}

impl Fn14 {
    pub fn apply(&self, p0: List<Adt6>, p1: (Bytes, Adt6)) -> List<Adt6> {
        match self {
            Fn14::F125 => f125(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn15 {
    F130,
}

impl Fn15 {
    pub fn apply(&self, p0: List<Bytes>) -> Option<List<Bytes>> {
        match self {
            Fn15::F130 => f130(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn16 {
    F132,
}

impl Fn16 {
    pub fn apply(&self, p0: List<Bytes>, p1: Bytes) -> List<Bytes> {
        match self {
            Fn16::F132 => f132(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn17 {
    F143,
    F144,
    F149,
    F150,
    F151,
    F215,
}

impl Fn17 {
    pub fn apply(&self, p0: Adt0) -> R<bool> {
        match self {
            Fn17::F143 => f143(p0),
            Fn17::F144 => f144(p0),
            Fn17::F149 => f149(p0),
            Fn17::F150 => f150(p0),
            Fn17::F151 => f151(p0),
            Fn17::F215 => f215(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn18 {
    F153(u64, Bytes),
}

impl Fn18 {
    pub fn apply(&self, p0: Adt13) -> R<Option<Adt13>> {
        match self {
            Fn18::F153(k0, k1) => f153(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn19 {
    F158,
}

impl Fn19 {
    pub fn apply(&self, p0: List<Adt6>, p1: Adt0) -> List<Adt6> {
        match self {
            Fn19::F158 => f158(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn20 {
    F165(Bytes, std::rc::Rc<Adt0>),
}

impl Fn20 {
    pub fn apply(&self, p0: Option<Adt0>, p1: Adt0) -> R<Option<Adt0>> {
        match self {
            Fn20::F165(k0, k1) => f165(k0.clone(), (**k1).clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn21 {
    F167(std::rc::Rc<Adt0>),
    F188(Fn17),
    F224(Bytes),
}

impl Fn21 {
    pub fn apply(&self, p0: bool, p1: Adt0) -> R<bool> {
        match self {
            Fn21::F167(k0) => f167((**k0).clone(), p0, p1),
            Fn21::F188(k0) => f188(k0.clone(), p0, p1),
            Fn21::F224(k0) => Ok(f224(k0.clone(), p0, p1)),
        }
    }
}

#[derive(Clone)]
pub enum Fn22 {
    F175,
}

impl Fn22 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt6)>>, p1: (Bytes, Adt6)) -> List<List<(Bytes, Adt6)>> {
        match self {
            Fn22::F175 => f175(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn23 {
    F177,
}

impl Fn23 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt6)>>) -> R<Option<List<List<(Bytes, Adt6)>>>> {
        match self {
            Fn23::F177 => f177(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn24 {
    F194(Bytes),
    F214(bool, Bytes),
    F233(u64, Bytes),
}

impl Fn24 {
    pub fn apply(&self, p0: u64) -> R<Option<u64>> {
        match self {
            Fn24::F194(k0) => f194(k0.clone(), p0),
            Fn24::F214(k0, k1) => f214(*k0, k1.clone(), p0),
            Fn24::F233(k0, k1) => f233(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn25 {
    F198(u64, Bytes),
}

impl Fn25 {
    pub fn apply(&self, p0: (u64, Bytes)) -> Option<(u64, Bytes)> {
        match self {
            Fn25::F198(k0, k1) => f198(*k0, k1.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn26 {
    F202,
}

impl Fn26 {
    pub fn apply(&self, p0: List<List<(Bytes, Adt6)>>, p1: List<(Bytes, Adt6)>) -> List<List<(Bytes, Adt6)>> {
        match self {
            Fn26::F202 => f202(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn27 {
    F205(Bytes),
}

impl Fn27 {
    pub fn apply(&self, p0: (u64, u64)) -> R<Option<(u64, u64)>> {
        match self {
            Fn27::F205(k0) => f205(k0.clone(), p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn28 {
    F208,
}

impl Fn28 {
    pub fn apply(&self, p0: Adt14) -> R<Option<Adt14>> {
        match self {
            Fn28::F208 => f208(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn29 {
    F210,
}

impl Fn29 {
    pub fn apply(&self, p0: (Option<Bytes>, List<Bytes>), p1: Bytes) -> (Option<Bytes>, List<Bytes>) {
        match self {
            Fn29::F210 => f210(p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn30 {
    F212(std::rc::Rc<Adt0>),
    F213(Bytes),
}

impl Fn30 {
    pub fn apply(&self, p0: bool, p1: Bytes) -> bool {
        match self {
            Fn30::F212(k0) => f212((**k0).clone(), p0, p1),
            Fn30::F213(k0) => f213(k0.clone(), p0, p1),
        }
    }
}

#[derive(Clone)]
pub enum Fn31 {
    F229(u64),
}

impl Fn31 {
    pub fn apply(&self, p0: (u64, List<Bytes>)) -> R<Option<(u64, List<Bytes>)>> {
        match self {
            Fn31::F229(k0) => f229(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn32 {
    F236(u64),
}

impl Fn32 {
    pub fn apply(&self, p0: Adt15) -> R<Option<Adt15>> {
        match self {
            Fn32::F236(k0) => f236(*k0, p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn33 {
    F241,
}

impl Fn33 {
    pub fn apply(&self, p0: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<Option<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>> {
        match self {
            Fn33::F241 => f241(p0),
        }
    }
}

#[derive(Clone)]
pub enum Fn34 {
    F254,
}

impl Fn34 {
    pub fn apply(&self, p0: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> Option<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))> {
        match self {
            Fn34::F254 => f254(p0),
        }
    }
}

pub fn f0(v0: Adt0, v1: Adt0) -> R<Result<Bytes, Adt1>> {
    let m1 = f1(v1);
    match m1 {
        None => {
            Ok(f12(f4(Str::lit("a module is an object"))))
        }
        Some(v2) => {
            let m2 = f2(f3(v2.clone(), f4(Str::lit("declarations"))));
            match m2 {
                None => {
                    Ok(f12(f4(Str::lit("a module has a `declarations` array"))))
                }
                Some(v3) => {
                    if f5({
                        let a3 = f6(v2.clone())?;
                        let a4 = 2u64;
                        nat_eq(a3, a4)
                    }, {
                        let m5 = f7(f3(v2, f4(Str::lit("spec"))));
                        match m5 {
                            None => {
                                false
                            }
                            Some(_) => {
                                true
                            }
                        }
                    }) {
                        let v5: Adt2 = f8(v0.clone(), 0u64)?;
                        Ok(Ok::<Bytes, Adt1>({
                            let (_, h6) = f9(Fn0::F10(std::rc::Rc::new(v5), std::rc::Rc::new(v0)), (true, f4(Str::lit(""))), f11(v3))?;
                            h6
                        }))
                    } else {
                        Ok(f12(f4(Str::lit("a module has exactly a `spec` and its `declarations`"))))
                    }
                }
            }
        }
    }
}

pub fn f1(v0: Adt0) -> Option<Adt0> {
    let m7 = v0;
    match m7 {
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
        Adt0::C4(r8) => {
            let v1 = (*r8).clone();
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

pub fn f2(v0: Option<Adt0>) -> Option<Adt0> {
    let m9 = v0;
    match m9 {
        None => {
            None::<Adt0>
        }
        Some(v1) => {
            f13(v1)
        }
    }
}

pub fn f3(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m12 = {
        let (h11, _) = f14(Fn1::F15(v1), 1000000u64, Adt3::C0(std::rc::Rc::new(v0), None::<Adt0>));
        h11
    };
    match m12 {
        Adt3::C0(_, h10) => {
            h10
        }
    }
}

pub fn f4(v0: Str) -> Bytes {
    let a13 = v0;
    utf8_encode(a13)
}

pub fn f5(v0: bool, v1: bool) -> bool {
    if v0 {
        v1
    } else {
        false
    }
}

pub fn f6(v0: Adt0) -> R<u64> {
    let m16 = {
        let (h15, _) = f16(Fn2::F17, 1000000u64, Adt4::C0(std::rc::Rc::new(v0), 0u64))?;
        h15
    };
    match m16 {
        Adt4::C0(_, h14) => {
            Ok(h14)
        }
    }
}

pub fn f7(v0: Option<Adt0>) -> Option<Bytes> {
    let m17 = v0;
    match m17 {
        None => {
            None::<Bytes>
        }
        Some(v1) => {
            f18(v1)
        }
    }
}

pub fn f8(v0: Adt0, v1: u64) -> R<Adt2> {
    let a18 = v1;
    let a19 = 0u64;
    if nat_eq(a18, a19) {
        let m20 = f19(v0.clone(), f4(Str::lit("properties")));
        match m20 {
            None => {
                Ok(Adt2::C5)
            }
            Some(v2) => {
                let m21 = f19(v2, f4(Str::lit("declarations")));
                match m21 {
                    None => {
                        Ok(Adt2::C5)
                    }
                    Some(v3) => {
                        f20(v0, v3)
                    }
                }
            }
        }
    } else {
        let a22 = v1;
        let a23 = 1u64;
        if nat_eq(a22, a23) {
            Ok(Adt2::C0)
        } else {
            let a24 = v1;
            let a25 = 2u64;
            if nat_eq(a24, a25) {
                Ok(Adt2::C1)
            } else {
                let m26 = f21(v0, f4(Str::lit("proof")));
                match m26 {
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

pub fn f9(v0: Fn0, p30: (bool, Bytes), p31: List<Adt0>) -> R<(bool, Bytes)> {
    let m29 = (p30, p31);
    {
        let mut m29 = m29;
        loop {
            let step = {
                let (v1, v2) = m29;
                let m27 = v2;
                match m27.uncons() {
                    None => {
                        Err::<((bool, Bytes), List<Adt0>), R<(bool, Bytes)>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<((bool, Bytes), List<Adt0>), R<(bool, Bytes)>>(({
                            let c28: Fn0 = v0.clone();
                            c28.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m29 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f10(v0: Adt2, v1: Adt0, v2: (bool, Bytes), v3: Adt0) -> R<(bool, Bytes)> {
    Ok((false, f22({
        let (h32, _) = v2;
        if h32 {
            let (_, h33) = v2;
            h33
        } else {
            f22({
                let (_, h34) = v2;
                h34
            }, f4(Str::lit("\u{a}")))
        }
    }, f22(f23(f24(v1, v3, v0)?)?, f4(Str::lit("\u{a}"))))))
}

pub fn f11(v0: Adt0) -> List<Adt0> {
    f25({
        let m37 = {
            let (h36, _) = f26(Fn3::F27, 1000000u64, Adt5::C0(std::rc::Rc::new(v0), List::<Adt0>::nil()));
            h36
        };
        match m37 {
            Adt5::C0(_, h35) => {
                h35
            }
        }
    })
}

pub fn f12(v0: Bytes) -> Result<Bytes, Adt1> {
    Err::<Bytes, Adt1>(Adt1::C0(0u64, v0))
}

pub fn f13(v0: Adt0) -> Option<Adt0> {
    let m38 = v0;
    match m38 {
        Adt0::C0(_) => {
            None::<Adt0>
        }
        Adt0::C1(_, _) => {
            None::<Adt0>
        }
        Adt0::C2(_) => {
            None::<Adt0>
        }
        Adt0::C3(r39) => {
            let v1 = (*r39).clone();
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

pub fn f14(v0: Fn1, p44: u64, p45: Adt3) -> (Adt3, bool) {
    let m43 = (p44, p45);
    {
        let mut m43 = m43;
        loop {
            let step = {
                let (v1, v2) = m43;
                let m40 = v1;
                if m40 == 0 {
                    Err::<(u64, Adt3), (Adt3, bool)>((v2, false))
                } else {
                    let v3 = m40 - 1;
                    let m42 = {
                        let c41: Fn1 = v0.clone();
                        c41.apply(v2.clone())
                    };
                    match m42 {
                        None => {
                            Err::<(u64, Adt3), (Adt3, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt3), (Adt3, bool)>((v3, v4))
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

pub fn f15(v0: Bytes, v1: Adt3) -> Option<Adt3> {
    f28(v0, v1)
}

pub fn f16(v0: Fn2, p50: u64, p51: Adt4) -> R<(Adt4, bool)> {
    let m49 = (p50, p51);
    {
        let mut m49 = m49;
        loop {
            let step = {
                let (v1, v2) = m49;
                let m46 = v1;
                if m46 == 0 {
                    Err::<(u64, Adt4), R<(Adt4, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m46 - 1;
                    let m48 = {
                        let c47: Fn2 = v0.clone();
                        c47.apply(v2.clone())?
                    };
                    match m48 {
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
                Ok(next) => { m49 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f17(v0: Adt4) -> R<Option<Adt4>> {
    f29(v0)
}

pub fn f18(v0: Adt0) -> Option<Bytes> {
    let m52 = v0;
    match m52 {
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

pub fn f19(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m53 = f1(v0);
    match m53 {
        None => {
            None::<Adt0>
        }
        Some(v2) => {
            f3(v2, v1)
        }
    }
}

pub fn f20(v0: Adt0, v1: Adt0) -> R<Adt2> {
    let m54 = f19(f30(v0.clone(), v1)?, f4(Str::lit("items")));
    match m54 {
        None => {
            Ok(Adt2::C5)
        }
        Some(v2) => {
            f31(v0, v2)
        }
    }
}

pub fn f21(v0: Adt0, v1: Bytes) -> Option<Adt0> {
    let m55 = f19(v0, f4(Str::lit("$defs")));
    match m55 {
        None => {
            None::<Adt0>
        }
        Some(v2) => {
            f19(v2, v1)
        }
    }
}

pub fn f22(v0: Bytes, v1: Bytes) -> Bytes {
    let a56 = v0;
    let a57 = v1;
    append_bytes(a56, a57)
}

pub fn f23(v0: Adt6) -> R<Bytes> {
    f32(v0.clone(), 100u64, f33(v0)?)
}

pub fn f24(v0: Adt0, v1: Adt0, v2: Adt2) -> R<Adt6> {
    let m58 = v1;
    match m58 {
        Adt0::C0(v5) => {
            f40(Adt0::C0(v5))
        }
        Adt0::C1(v6, v7) => {
            f40(Adt0::C1(v6, v7))
        }
        Adt0::C2(v8) => {
            f40(Adt0::C2(v8))
        }
        Adt0::C3(r59) => {
            let v4 = (*r59).clone();
            Ok(f37(v2.clone(), f38(v0.clone(), v4, f39(v0, v2)?)?))
        }
        Adt0::C4(r60) => {
            let v3 = (*r60).clone();
            f34(v3.clone(), v2.clone(), f35(v0.clone(), v3.clone(), f36(v0, v3, v2)?)?)
        }
        Adt0::C5 => {
            Ok(Adt6::C0)
        }
        Adt0::C6(_, _) => {
            Ok(Adt6::C0)
        }
        Adt0::C7(_, _, _) => {
            Ok(Adt6::C0)
        }
    }
}

pub fn f25(v0: List<Adt0>) -> List<Adt0> {
    f41(Fn4::F42, List::<Adt0>::nil(), v0)
}

pub fn f26(v0: Fn3, p65: u64, p66: Adt5) -> (Adt5, bool) {
    let m64 = (p65, p66);
    {
        let mut m64 = m64;
        loop {
            let step = {
                let (v1, v2) = m64;
                let m61 = v1;
                if m61 == 0 {
                    Err::<(u64, Adt5), (Adt5, bool)>((v2, false))
                } else {
                    let v3 = m61 - 1;
                    let m63 = {
                        let c62: Fn3 = v0.clone();
                        c62.apply(v2.clone())
                    };
                    match m63 {
                        None => {
                            Err::<(u64, Adt5), (Adt5, bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt5), (Adt5, bool)>((v3, v4))
                        }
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

pub fn f27(v0: Adt5) -> Option<Adt5> {
    f43(v0)
}

pub fn f28(v0: Bytes, v1: Adt3) -> Option<Adt3> {
    let m68 = match v1.clone() {
        Adt3::C0(_, h67) => {
            h67
        }
    };
    match m68 {
        None => {
            let m70 = f44(match v1 {
                Adt3::C0(h69, _) => {
                    (*h69).clone()
                }
            });
            match m70 {
                None => {
                    None::<Adt3>
                }
                Some(v3) => {
                    if f45(match v3.clone() {
                        Adt10::C0(h71, _, _) => {
                            h71
                        }
                    }, v0) {
                        Some(Adt3::C0(std::rc::Rc::new(Adt0::C5), Some(match v3 {
                            Adt10::C0(_, h72, _) => {
                                (*h72).clone()
                            }
                        })))
                    } else {
                        Some(Adt3::C0(std::rc::Rc::new(match v3 {
                            Adt10::C0(_, _, h73) => {
                                (*h73).clone()
                            }
                        }), None::<Adt0>))
                    }
                }
            }
        }
        Some(_) => {
            None::<Adt3>
        }
    }
}

pub fn f29(v0: Adt4) -> R<Option<Adt4>> {
    let m75 = f44(match v0.clone() {
        Adt4::C0(h74, _) => {
            (*h74).clone()
        }
    });
    match m75 {
        None => {
            let m81 = f46(match v0.clone() {
                Adt4::C0(h80, _) => {
                    (*h80).clone()
                }
            });
            match m81 {
                None => {
                    Ok(None::<Adt4>)
                }
                Some(v2) => {
                    Ok(Some(Adt4::C0(std::rc::Rc::new(match v2 {
                        Adt11::C0(_, h82) => {
                            (*h82).clone()
                        }
                    }), {
                        let a84 = match v0 {
                            Adt4::C0(_, h83) => {
                                h83
                            }
                        };
                        let a85 = 1u64;
                        nat_add(a84, a85)?
                    })))
                }
            }
        }
        Some(v1) => {
            Ok(Some(Adt4::C0(std::rc::Rc::new(match v1 {
                Adt10::C0(_, _, h76) => {
                    (*h76).clone()
                }
            }), {
                let a78 = match v0 {
                    Adt4::C0(_, h77) => {
                        h77
                    }
                };
                let a79 = 1u64;
                nat_add(a78, a79)?
            })))
        }
    }
}

pub fn f30(v0: Adt0, v1: Adt0) -> R<Adt0> {
    let (h86, _) = f47(Fn5::F48(std::rc::Rc::new(v0)), 4096u64, v1)?;
    Ok(h86)
}

pub fn f31(v0: Adt0, v1: Adt0) -> R<Adt2> {
    let m87 = f7(f19(v1.clone(), f4(Str::lit("$ref"))));
    match m87 {
        None => {
            Ok(Adt2::C4(std::rc::Rc::new(v1)))
        }
        Some(v2) => {
            let v3: Bytes = f49(v2)?;
            if f45(v3.clone(), f4(Str::lit("term"))) {
                Ok(Adt2::C0)
            } else {
                if f45(v3.clone(), f4(Str::lit("type"))) {
                    Ok(Adt2::C1)
                } else {
                    if f45(v3.clone(), f4(Str::lit("member"))) {
                        Ok(Adt2::C2)
                    } else {
                        if f45(v3, f4(Str::lit("parameter"))) {
                            Ok(Adt2::C3)
                        } else {
                            Ok(Adt2::C4(std::rc::Rc::new(f30(v0, v1)?)))
                        }
                    }
                }
            }
        }
    }
}

pub fn f32(v0: Adt6, v1: u64, v2: u64) -> R<Bytes> {
    let v3: Adt7 = {
        let (h88, _) = f50(Fn6::F51(v2, v1), {
            let a89 = v2;
            let a90 = 1u64;
            nat_add(a89, a90)?
        }, Adt7::C0(List::<Bytes>::nil(), 0u64, List::cons(Adt8::C0(0u64, false, std::rc::Rc::new(v0)), List::<Adt8>::nil())))?;
        h88
    };
    Ok(f52(match v3 {
        Adt7::C0(h91, _, _) => {
            h91
        }
    }))
}

pub fn f33(v0: Adt6) -> R<u64> {
    let m92 = v0;
    match m92 {
        Adt6::C0 => {
            Ok(1u64)
        }
        Adt6::C1(_) => {
            Ok(1u64)
        }
        Adt6::C2(r101, r102) => {
            let v2 = (*r101).clone();
            let v3 = (*r102).clone();
            let v4: u64 = f33(v2)?;
            let v5: u64 = f33(v3)?;
            let a95 = {
                let a93 = 1u64;
                let a94 = v4;
                nat_add(a93, a94)?
            };
            let a96 = v5;
            nat_add(a95, a96)
        }
        Adt6::C3(_, r103) => {
            let v7 = (*r103).clone();
            let v8: u64 = f33(v7)?;
            let a97 = 1u64;
            let a98 = v8;
            nat_add(a97, a98)
        }
        Adt6::C4 => {
            Ok(1u64)
        }
        Adt6::C5 => {
            Ok(1u64)
        }
        Adt6::C6(r104) => {
            let v9 = (*r104).clone();
            let v10: u64 = f33(v9)?;
            let a99 = 1u64;
            let a100 = v10;
            nat_add(a99, a100)
        }
    }
}

pub fn f34(v0: Adt0, v1: Adt2, v2: List<(Bytes, Adt6)>) -> R<Adt6> {
    let m105 = v1;
    match m105 {
        Adt2::C0 => {
            if f53(v0.clone())? {
                f54(v0.clone(), {
                    let m106 = f55(v0);
                    match m106 {
                        None => {
                            f4(Str::lit(""))
                        }
                        Some(v3) => {
                            v3
                        }
                    }
                }, v2)
            } else {
                f56(v0, v2)
            }
        }
        Adt2::C1 => {
            if f57(v0.clone())? {
                f58(v0.clone(), {
                    let m107 = f55(v0);
                    match m107 {
                        None => {
                            f4(Str::lit(""))
                        }
                        Some(v4) => {
                            v4
                        }
                    }
                }, v2)
            } else {
                f56(v0, v2)
            }
        }
        Adt2::C2 => {
            let m108 = f59(Adt0::C4(std::rc::Rc::new(v0.clone())))?;
            match m108 {
                None => {
                    f40(Adt0::C4(std::rc::Rc::new(v0)))
                }
                Some(v5) => {
                    Ok(f60(v5))
                }
            }
        }
        Adt2::C3 => {
            if f61(Adt0::C4(std::rc::Rc::new(v0.clone())))? {
                Ok(f62(List::cons(f60(f22(f63(v0, f4(Str::lit("name"))), f4(Str::lit(" : ")))), List::cons(f64(v2, f4(Str::lit("type"))), List::<Adt6>::nil()))))
            } else {
                f56(v0, v2)
            }
        }
        Adt2::C4(_) => {
            f56(v0, v2)
        }
        Adt2::C5 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C6 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C7 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C8 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C9 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C10 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C11 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C12 => {
            Ok(f62(List::cons(f60(f22(f63(v0, f4(Str::lit("field"))), f4(Str::lit(" := ")))), List::cons(f64(v2, f4(Str::lit("value"))), List::<Adt6>::nil()))))
        }
        Adt2::C13 => {
            f40(Adt0::C4(std::rc::Rc::new(v0)))
        }
        Adt2::C14 => {
            f65(v0, v2)
        }
    }
}

pub fn f35(v0: Adt0, v1: Adt0, v2: Adt9) -> R<List<(Bytes, Adt6)>> {
    let m109 = v1;
    match m109 {
        Adt0::C0(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C1(_, _) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C2(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C3(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C4(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C5 => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C6(_, _) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C7(v3, r110, r111) => {
            let v4 = (*r110).clone();
            let v5 = (*r111).clone();
            if f66(v2.clone()) {
                Ok(List::<(Bytes, Adt6)>::nil())
            } else {
                Ok(List::cons((v3.clone(), f24(v0.clone(), v4, f67(v0.clone(), v2.clone(), v3)?)?), f35(v0, v5, v2)?))
            }
        }
    }
}

pub fn f36(v0: Adt0, v1: Adt0, v2: Adt2) -> R<Adt9> {
    let m112 = v2.clone();
    match m112 {
        Adt2::C0 => {
            if f53(v1.clone())? {
                Ok(Adt9::C1({
                    let m113 = f55(v1);
                    match m113 {
                        None => {
                            f4(Str::lit(""))
                        }
                        Some(v3) => {
                            v3
                        }
                    }
                }))
            } else {
                Ok(Adt9::C0(f68(v0, v1, v2)?))
            }
        }
        Adt2::C1 => {
            if f57(v1.clone())? {
                Ok(Adt9::C2)
            } else {
                Ok(Adt9::C0(f68(v0, v1, v2)?))
            }
        }
        Adt2::C2 => {
            Ok(Adt9::C6)
        }
        Adt2::C3 => {
            if f61(Adt0::C4(std::rc::Rc::new(v1.clone())))? {
                Ok(Adt9::C3)
            } else {
                Ok(Adt9::C0(f68(v0, v1, v2)?))
            }
        }
        Adt2::C4(_) => {
            Ok(Adt9::C0(f68(v0, v1, v2)?))
        }
        Adt2::C5 => {
            Ok(Adt9::C6)
        }
        Adt2::C6 => {
            Ok(Adt9::C6)
        }
        Adt2::C7 => {
            Ok(Adt9::C6)
        }
        Adt2::C8 => {
            Ok(Adt9::C6)
        }
        Adt2::C9 => {
            Ok(Adt9::C6)
        }
        Adt2::C10 => {
            Ok(Adt9::C6)
        }
        Adt2::C11 => {
            Ok(Adt9::C6)
        }
        Adt2::C12 => {
            Ok(Adt9::C4)
        }
        Adt2::C13 => {
            Ok(Adt9::C6)
        }
        Adt2::C14 => {
            Ok(Adt9::C5)
        }
    }
}

pub fn f37(v0: Adt2, v1: List<Adt6>) -> Adt6 {
    let m114 = v0;
    match m114 {
        Adt2::C0 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C1 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C2 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C3 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C4(_) => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C5 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C6 => {
            f62(f69(v1, f4(Str::lit(" ")), f4(Str::lit(""))))
        }
        Adt2::C7 => {
            f62(List::cons(f60(f4(Str::lit("["))), {
                let a115 = f70(v1, f4(Str::lit(", ")));
                let a116 = List::cons(f60(f4(Str::lit("]"))), List::<Adt6>::nil());
                append_list(a115, a116)
            }))
        }
        Adt2::C8 => {
            f62(f69(v1, f4(Str::lit("(")), f4(Str::lit(") "))))
        }
        Adt2::C9 => {
            f62(List::cons(f60(f4(Str::lit("("))), {
                let a117 = f70(v1, f4(Str::lit(" ")));
                let a118 = List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil());
                append_list(a117, a118)
            }))
        }
        Adt2::C10 => {
            f62(f69(v1, f4(Str::lit(" ")), f4(Str::lit(""))))
        }
        Adt2::C11 => {
            f62(List::cons(f60(f4(Str::lit("{"))), {
                let a119 = f70(v1, f4(Str::lit(", ")));
                let a120 = List::cons(f60(f4(Str::lit("}"))), List::<Adt6>::nil());
                append_list(a119, a120)
            }))
        }
        Adt2::C12 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
        Adt2::C13 => {
            f62(f71(Fn7::F72, List::<Adt6>::nil(), v1))
        }
        Adt2::C14 => {
            f73(f4(Str::lit("[")), f4(Str::lit("]")), f74(v1))
        }
    }
}

pub fn f38(v0: Adt0, v1: Adt0, v2: Adt2) -> R<List<Adt6>> {
    let m121 = v1;
    match m121 {
        Adt0::C0(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C1(_, _) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C2(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C3(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C4(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C5 => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C6(r122, r123) => {
            let v3 = (*r122).clone();
            let v4 = (*r123).clone();
            Ok(List::cons(f24(v0.clone(), v3, v2.clone())?, f38(v0, v4, v2)?))
        }
        Adt0::C7(_, _, _) => {
            Ok(List::<Adt6>::nil())
        }
    }
}

pub fn f39(v0: Adt0, v1: Adt2) -> R<Adt2> {
    let m124 = v1;
    match m124 {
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
        Adt2::C4(r125) => {
            let v2 = (*r125).clone();
            f20(v0, v2)
        }
        Adt2::C5 => {
            Ok(Adt2::C5)
        }
        Adt2::C6 => {
            Ok(Adt2::C0)
        }
        Adt2::C7 => {
            Ok(Adt2::C1)
        }
        Adt2::C8 => {
            Ok(Adt2::C3)
        }
        Adt2::C9 => {
            Ok(Adt2::C1)
        }
        Adt2::C10 => {
            Ok(Adt2::C1)
        }
        Adt2::C11 => {
            Ok(Adt2::C12)
        }
        Adt2::C12 => {
            Ok(Adt2::C5)
        }
        Adt2::C13 => {
            Ok(Adt2::C14)
        }
        Adt2::C14 => {
            Ok(Adt2::C5)
        }
    }
}

pub fn f40(v0: Adt0) -> R<Adt6> {
    let m126 = v0;
    match m126 {
        Adt0::C0(v1) => {
            Ok(Adt6::C1(if v1 {
                Bytes::lit(&[0x74, 0x72, 0x75, 0x65])
            } else {
                Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65])
            }))
        }
        Adt0::C1(v2, v3) => {
            Ok(Adt6::C1(f75(v2, v3)))
        }
        Adt0::C2(v4) => {
            Ok(Adt6::C1(f76(v4)?))
        }
        Adt0::C3(r127) => {
            let v5 = (*r127).clone();
            Ok(f73(f77(Str::lit("[")), f77(Str::lit("]")), f74(f78(v5)?)))
        }
        Adt0::C4(r128) => {
            let v6 = (*r128).clone();
            f79(f80(v6.clone())?, f81(v6)?)
        }
        Adt0::C5 => {
            Ok(Adt6::C0)
        }
        Adt0::C6(_, _) => {
            Ok(Adt6::C0)
        }
        Adt0::C7(_, _, _) => {
            Ok(Adt6::C0)
        }
    }
}

pub fn f41(v0: Fn4, p132: List<Adt0>, p133: List<Adt0>) -> List<Adt0> {
    let m131 = (p132, p133);
    {
        let mut m131 = m131;
        loop {
            let step = {
                let (v1, v2) = m131;
                let m129 = v2;
                match m129.uncons() {
                    None => {
                        Err::<(List<Adt0>, List<Adt0>), List<Adt0>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt0>, List<Adt0>), List<Adt0>>(({
                            let c130: Fn4 = v0.clone();
                            c130.apply(v1, v3)
                        }, v4))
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

pub fn f42(v0: List<Adt0>, v1: Adt0) -> List<Adt0> {
    List::cons(v1, v0)
}

pub fn f43(v0: Adt5) -> Option<Adt5> {
    let m135 = f46(match v0.clone() {
        Adt5::C0(h134, _) => {
            (*h134).clone()
        }
    });
    match m135 {
        None => {
            None::<Adt5>
        }
        Some(v1) => {
            Some(Adt5::C0(std::rc::Rc::new(match v1.clone() {
                Adt11::C0(_, h136) => {
                    (*h136).clone()
                }
            }), List::cons(match v1 {
                Adt11::C0(h137, _) => {
                    (*h137).clone()
                }
            }, match v0 {
                Adt5::C0(_, h138) => {
                    h138
                }
            })))
        }
    }
}

pub fn f44(v0: Adt0) -> Option<Adt10> {
    let m139 = v0;
    match m139 {
        Adt0::C0(_) => {
            None::<Adt10>
        }
        Adt0::C1(_, _) => {
            None::<Adt10>
        }
        Adt0::C2(_) => {
            None::<Adt10>
        }
        Adt0::C3(_) => {
            None::<Adt10>
        }
        Adt0::C4(_) => {
            None::<Adt10>
        }
        Adt0::C5 => {
            None::<Adt10>
        }
        Adt0::C6(_, _) => {
            None::<Adt10>
        }
        Adt0::C7(v1, r140, r141) => {
            let v2 = (*r140).clone();
            let v3 = (*r141).clone();
            Some(Adt10::C0(v1, std::rc::Rc::new(v2), std::rc::Rc::new(v3)))
        }
    }
}

pub fn f45(v0: Bytes, v1: Bytes) -> bool {
    let a142 = v0;
    let a143 = v1;
    equal(a142, a143)
}

pub fn f46(v0: Adt0) -> Option<Adt11> {
    let m144 = v0;
    match m144 {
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
        Adt0::C6(r145, r146) => {
            let v1 = (*r145).clone();
            let v2 = (*r146).clone();
            Some(Adt11::C0(std::rc::Rc::new(v1), std::rc::Rc::new(v2)))
        }
        Adt0::C7(_, _, _) => {
            None::<Adt11>
        }
    }
}

pub fn f47(v0: Fn5, p151: u64, p152: Adt0) -> R<(Adt0, bool)> {
    let m150 = (p151, p152);
    {
        let mut m150 = m150;
        loop {
            let step = {
                let (v1, v2) = m150;
                let m147 = v1;
                if m147 == 0 {
                    Err::<(u64, Adt0), R<(Adt0, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m147 - 1;
                    let m149 = {
                        let c148: Fn5 = v0.clone();
                        c148.apply(v2.clone())?
                    };
                    match m149 {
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
                Ok(next) => { m150 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f48(v0: Adt0, v1: Adt0) -> R<Option<Adt0>> {
    f82(v0, v1)
}

pub fn f49(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let m158 = {
            let (h154, _) = f83(Fn8::F84(v0.clone()), {
                let a156 = {
                    let a155 = v0.clone();
                    length_bytes(a155)
                };
                let a157 = 1u64;
                nat_add(a156, a157)?
            }, Adt12::C0(0u64, 0u64))?;
            h154
        };
        match m158 {
            Adt12::C0(_, h153) => {
                h153
            }
        }
    };
    Ok(f85(v0.clone(), v1, {
        let a160 = {
            let a159 = v0;
            length_bytes(a159)
        };
        let a161 = v1;
        nat_sub(a160, a161)
    }))
}

pub fn f50(v0: Fn6, p166: u64, p167: Adt7) -> R<(Adt7, bool)> {
    let m165 = (p166, p167);
    {
        let mut m165 = m165;
        loop {
            let step = {
                let (v1, v2) = m165;
                let m162 = v1;
                if m162 == 0 {
                    Err::<(u64, Adt7), R<(Adt7, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m162 - 1;
                    let m164 = {
                        let c163: Fn6 = v0.clone();
                        c163.apply(v2.clone())?
                    };
                    match m164 {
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
                Ok(next) => { m165 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f51(v0: u64, v1: u64, v2: Adt7) -> R<Option<Adt7>> {
    f86(v1, v0, v2)
}

pub fn f52(v0: List<Bytes>) -> Bytes {
    f87(f88(v0))
}

pub fn f53(v0: Adt0) -> R<bool> {
    let m168 = f55(v0.clone());
    match m168 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f89(v0, v1)
        }
    }
}

pub fn f54(v0: Adt0, v1: Bytes, v2: List<(Bytes, Adt6)>) -> R<Adt6> {
    let m169 = f90(v1.clone());
    match m169 {
        None => {
            if f45(v1.clone(), f4(Str::lit("var"))) {
                Ok(f60(f63(v0, f4(Str::lit("name")))))
            } else {
                if f45(v1.clone(), f4(Str::lit("nat"))) {
                    Ok(f60(f63(v0, f4(Str::lit("value")))))
                } else {
                    if f45(v1.clone(), f4(Str::lit("bool"))) {
                        Ok(f60({
                            let m170 = f3(v0, f4(Str::lit("value")));
                            match m170 {
                                None => {
                                    f4(Str::lit(""))
                                }
                                Some(v4) => {
                                    let m171 = f93(v4);
                                    match m171 {
                                        None => {
                                            f4(Str::lit(""))
                                        }
                                        Some(v5) => {
                                            if v5 {
                                                f4(Str::lit("true"))
                                            } else {
                                                f4(Str::lit("false"))
                                            }
                                        }
                                    }
                                }
                            }
                        }))
                    } else {
                        if f45(v1.clone(), f4(Str::lit("string"))) {
                            Ok(f60(f94(f63(v0, f4(Str::lit("value"))))?))
                        } else {
                            if f45(v1.clone(), f4(Str::lit("bytes"))) {
                                Ok(f60(f22(f4(Str::lit("0x")), f63(v0, f4(Str::lit("hex"))))))
                            } else {
                                if f45(v1.clone(), f4(Str::lit("unit"))) {
                                    Ok(f60(f4(Str::lit("()"))))
                                } else {
                                    if f45(v1.clone(), f4(Str::lit("integer"))) {
                                        Ok(f60(f22(f22(f22(f22(f4(Str::lit("(")), f63(v0.clone(), f4(Str::lit("value")))), f4(Str::lit(" : "))), {
                                            let m172 = f95(f63(v0, f4(Str::lit("representation"))));
                                            match m172 {
                                                None => {
                                                    f4(Str::lit(""))
                                                }
                                                Some(v6) => {
                                                    v6
                                                }
                                            }
                                        }), f4(Str::lit(")")))))
                                    } else {
                                        if f45(v1.clone(), f4(Str::lit("pair"))) {
                                            Ok(f62(List::cons(f60(f4(Str::lit("("))), List::cons(f64(v2.clone(), f4(Str::lit("left"))), List::cons(f60(f4(Str::lit(", "))), List::cons(f64(v2, f4(Str::lit("right"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))
                                        } else {
                                            if if f45(v1.clone(), f4(Str::lit("not"))) {
                                                true
                                            } else {
                                                if f45(v1.clone(), f4(Str::lit("first"))) {
                                                    true
                                                } else {
                                                    f45(v1.clone(), f4(Str::lit("second")))
                                                }
                                            } {
                                                Ok(f96(v1, List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("value"))), List::<Adt6>::nil()))))
                                            } else {
                                                if f45(v1.clone(), f4(Str::lit("cons"))) {
                                                    Ok(f96(v1, List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2.clone(), f4(Str::lit("head"))), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("tail"))), List::<Adt6>::nil()))))))
                                                } else {
                                                    if f45(v1.clone(), f4(Str::lit("nil"))) {
                                                        Ok(f96(v1, List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("element"))), List::<Adt6>::nil()))))
                                                    } else {
                                                        if f45(v1.clone(), f4(Str::lit("if"))) {
                                                            Ok(f62(List::cons(f60(f4(Str::lit("(if "))), List::cons(f64(v2.clone(), f4(Str::lit("condition"))), List::cons(f60(f4(Str::lit(" then "))), List::cons(f64(v2.clone(), f4(Str::lit("then_value"))), List::cons(f60(f4(Str::lit(" else "))), List::cons(f64(v2, f4(Str::lit("else_value"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))))
                                                        } else {
                                                            if f45(v1.clone(), f4(Str::lit("let"))) {
                                                                Ok(f62(List::cons(f60(f4(Str::lit("(let "))), List::cons(f64(v2.clone(), f4(Str::lit("binder"))), List::cons(f60(f4(Str::lit(" := "))), List::cons(f64(v2.clone(), f4(Str::lit("value"))), List::cons(f60(f4(Str::lit("; "))), List::cons(f64(v2, f4(Str::lit("body"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))))
                                                            } else {
                                                                if f45(v1.clone(), f4(Str::lit("forall"))) {
                                                                    Ok(f62(List::cons(f60(f4(Str::lit("(forall ("))), List::cons(f64(v2.clone(), f4(Str::lit("binder"))), List::cons(f60(f4(Str::lit("), "))), List::cons(f64(v2, f4(Str::lit("body"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))
                                                                } else {
                                                                    if f45(v1.clone(), f4(Str::lit("lambda"))) {
                                                                        let v7: List<Adt6> = f97(v0, f4(Str::lit("captures")));
                                                                        Ok(f62(List::cons(f60(f4(Str::lit("(fun "))), {
                                                                            let a178 = {
                                                                                let a174 = 0u64;
                                                                                let a175 = {
                                                                                    let a173 = v7.clone();
                                                                                    length_list(a173)
                                                                                };
                                                                                if nat_lt(a174, a175) {
                                                                                    List::cons(f60(f4(Str::lit("["))), {
                                                                                        let a176 = f70(v7, f4(Str::lit(", ")));
                                                                                        let a177 = List::cons(f60(f4(Str::lit("]"))), List::cons(f60(f4(Str::lit(" "))), List::<Adt6>::nil()));
                                                                                        append_list(a176, a177)
                                                                                    })
                                                                                } else {
                                                                                    List::<Adt6>::nil()
                                                                                }
                                                                            };
                                                                            let a179 = List::cons(f64(v2.clone(), f4(Str::lit("parameters"))), List::cons(f60(f4(Str::lit("=> "))), List::cons(f64(v2, f4(Str::lit("body"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil()))));
                                                                            append_list(a178, a179)
                                                                        })))
                                                                    } else {
                                                                        if f45(v1.clone(), f4(Str::lit("apply"))) {
                                                                            Ok(f96(f4(Str::lit("apply")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2.clone(), f4(Str::lit("function"))), List::cons(f64(v2, f4(Str::lit("arguments"))), List::<Adt6>::nil())))))
                                                                        } else {
                                                                            if f45(v1.clone(), f4(Str::lit("project"))) {
                                                                                Ok(f96(f4(Str::lit("project")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("value"))), List::cons(f60(f22(f4(Str::lit(" ")), f63(v0, f4(Str::lit("field"))))), List::<Adt6>::nil())))))
                                                                            } else {
                                                                                if f45(v1.clone(), f4(Str::lit("call"))) {
                                                                                    Ok(f62(List::cons(f60(f22(f4(Str::lit("(")), f98(v0.clone(), f4(Str::lit("function")))?)), {
                                                                                        let a180 = f99(v0, v2.clone());
                                                                                        let a181 = List::cons(f64(v2, f4(Str::lit("arguments"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil()));
                                                                                        append_list(a180, a181)
                                                                                    })))
                                                                                } else {
                                                                                    if f45(v1.clone(), f4(Str::lit("constructor"))) {
                                                                                        Ok(f96(f4(Str::lit("ctor")), List::cons(f60(f22(f4(Str::lit(" ")), f98(v0.clone(), f4(Str::lit("constructor")))?)), {
                                                                                            let a182 = f99(v0, v2.clone());
                                                                                            let a183 = List::cons(f64(v2, f4(Str::lit("arguments"))), List::<Adt6>::nil());
                                                                                            append_list(a182, a183)
                                                                                        })))
                                                                                    } else {
                                                                                        if f45(v1.clone(), f4(Str::lit("function_ref"))) {
                                                                                            Ok(f96(f4(Str::lit("ref")), List::cons(f60(f22(f4(Str::lit(" ")), f98(v0.clone(), f4(Str::lit("function")))?)), f99(v0, v2))))
                                                                                        } else {
                                                                                            if f45(v1.clone(), f4(Str::lit("record"))) {
                                                                                                Ok(f96(f4(Str::lit("record")), List::cons(f60(f22(f4(Str::lit(" ")), f98(v0.clone(), f4(Str::lit("type")))?)), {
                                                                                                    let a184 = f99(v0, v2.clone());
                                                                                                    let a185 = List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("fields"))), List::<Adt6>::nil()));
                                                                                                    append_list(a184, a185)
                                                                                                })))
                                                                                            } else {
                                                                                                if f45(v1.clone(), f4(Str::lit("primitive"))) {
                                                                                                    Ok(f62(List::cons(f60(f22(f4(Str::lit("(prim ")), f63(v0, f4(Str::lit("operation"))))), List::cons(f64(v2.clone(), f4(Str::lit("arguments"))), List::cons(f60(f4(Str::lit(" : "))), List::cons(f64(v2, f4(Str::lit("result"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))
                                                                                                } else {
                                                                                                    if f45(v1, f4(Str::lit("checked_apply"))) {
                                                                                                        Ok(f96(f4(Str::lit("checked")), List::cons(f60(f22(f4(Str::lit(" ")), f98(v0.clone(), f4(Str::lit("model")))?)), {
                                                                                                            let a188 = f99(v0.clone(), v2.clone());
                                                                                                            let a189 = List::cons(f64(v2, f4(Str::lit("arguments"))), List::cons(f60(f4(Str::lit(" with "))), List::cons(f60(f4(Str::lit("["))), {
                                                                                                                let a186 = f70(f97(v0, f4(Str::lit("checks"))), f4(Str::lit(", ")));
                                                                                                                let a187 = List::cons(f60(f4(Str::lit("]"))), List::<Adt6>::nil());
                                                                                                                append_list(a186, a187)
                                                                                                            })));
                                                                                                            append_list(a188, a189)
                                                                                                        })))
                                                                                                    } else {
                                                                                                        Ok(Adt6::C6(std::rc::Rc::new(Adt6::C3(2u64, std::rc::Rc::new(f62(List::cons(f60(f4(Str::lit("(match "))), List::cons(f64(v2.clone(), f4(Str::lit("scrutinee"))), List::cons(f64(v2, f4(Str::lit("branches"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil()))))))))))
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
                    }
                }
            }
        }
        Some(v3) => {
            Ok(f62(List::cons(f60(f4(Str::lit("("))), List::cons(f64(v2.clone(), f91(v1.clone())), List::cons(f60(f22(f22(f4(Str::lit(" ")), v3), f4(Str::lit(" ")))), List::cons(f64(v2, f92(v1)), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))
        }
    }
}

pub fn f55(v0: Adt0) -> Option<Bytes> {
    f7(f3(v0, f4(Str::lit("kind"))))
}

pub fn f56(v0: Adt0, v1: List<(Bytes, Adt6)>) -> R<Adt6> {
    f79(f80(v0)?, v1)
}

pub fn f57(v0: Adt0) -> R<bool> {
    let m190 = f55(v0.clone());
    match m190 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f100(v0, v1)
        }
    }
}

pub fn f58(v0: Adt0, v1: Bytes, v2: List<(Bytes, Adt6)>) -> R<Adt6> {
    let m191 = f101(v1.clone());
    match m191 {
        None => {
            if f45(v1.clone(), f4(Str::lit("parameter"))) {
                Ok(f60(f22(f4(Str::lit("'")), f63(v0, f4(Str::lit("name"))))))
            } else {
                if f45(v1.clone(), f4(Str::lit("list"))) {
                    Ok(f96(f4(Str::lit("List")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("element"))), List::<Adt6>::nil()))))
                } else {
                    if f45(v1.clone(), f4(Str::lit("set"))) {
                        Ok(f96(f4(Str::lit("Set")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("element"))), List::<Adt6>::nil()))))
                    } else {
                        if f45(v1.clone(), f4(Str::lit("option"))) {
                            Ok(f96(f4(Str::lit("Option")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("value"))), List::<Adt6>::nil()))))
                        } else {
                            if f45(v1.clone(), f4(Str::lit("result"))) {
                                Ok(f96(f4(Str::lit("Result")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2.clone(), f4(Str::lit("ok"))), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("error"))), List::<Adt6>::nil()))))))
                            } else {
                                if f45(v1.clone(), f4(Str::lit("map"))) {
                                    Ok(f96(f4(Str::lit("Map")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2.clone(), f4(Str::lit("key"))), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("value"))), List::<Adt6>::nil()))))))
                                } else {
                                    if f45(v1.clone(), f4(Str::lit("product"))) {
                                        Ok(f62(List::cons(f60(f4(Str::lit("("))), List::cons(f64(v2.clone(), f4(Str::lit("left"))), List::cons(f60(f4(Str::lit(" * "))), List::cons(f64(v2, f4(Str::lit("right"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))))
                                    } else {
                                        if f45(v1, f4(Str::lit("function"))) {
                                            Ok(f96(f4(Str::lit("Fn")), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2.clone(), f4(Str::lit("parameters"))), List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v2, f4(Str::lit("result"))), List::<Adt6>::nil()))))))
                                        } else {
                                            let v4: Bytes = f98(v0.clone(), f4(Str::lit("member")))?;
                                            let m192 = f2(f3(v0, f4(Str::lit("arguments"))));
                                            match m192 {
                                                None => {
                                                    Ok(f60(v4))
                                                }
                                                Some(v5) => {
                                                    let a193 = f6(v5)?;
                                                    let a194 = 0u64;
                                                    if nat_eq(a193, a194) {
                                                        Ok(f60(v4))
                                                    } else {
                                                        Ok(f62(List::cons(f60(f22(f4(Str::lit("(")), v4)), List::cons(f64(v2, f4(Str::lit("arguments"))), List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil())))))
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
        Some(v3) => {
            Ok(f60(v3))
        }
    }
}

pub fn f59(v0: Adt0) -> R<Option<Bytes>> {
    let m195 = f1(v0);
    match m195 {
        None => {
            Ok(None::<Bytes>)
        }
        Some(v1) => {
            let m196 = f7(f3(v1.clone(), f4(Str::lit("name"))));
            match m196 {
                None => {
                    Ok(None::<Bytes>)
                }
                Some(v2) => {
                    let v3: Option<Adt0> = f3(v1.clone(), f4(Str::lit("module")));
                    if f5({
                        let a197 = f6(v1)?;
                        let a198 = if f102(v3.clone()) {
                            2u64
                        } else {
                            1u64
                        };
                        nat_eq(a197, a198)
                    }, f103(v2.clone())?) {
                        let m199 = v3;
                        match m199 {
                            None => {
                                Ok(Some(v2))
                            }
                            Some(v4) => {
                                let m200 = f18(v4);
                                match m200 {
                                    None => {
                                        Ok(None::<Bytes>)
                                    }
                                    Some(v5) => {
                                        if f103(v5.clone())? {
                                            Ok(Some(f22(f22(v5, f4(Str::lit("::"))), v2)))
                                        } else {
                                            Ok(None::<Bytes>)
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        Ok(None::<Bytes>)
                    }
                }
            }
        }
    }
}

pub fn f60(v0: Bytes) -> Adt6 {
    Adt6::C1(v0)
}

pub fn f61(v0: Adt0) -> R<bool> {
    let m201 = f1(v0);
    match m201 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let m202 = f7(f3(v1.clone(), f4(Str::lit("name"))));
            match m202 {
                None => {
                    Ok(false)
                }
                Some(v2) => {
                    Ok(f5(f102(f3(v1.clone(), f4(Str::lit("type")))), f5({
                        let a203 = f6(v1)?;
                        let a204 = 2u64;
                        nat_eq(a203, a204)
                    }, f103(v2)?)))
                }
            }
        }
    }
}

pub fn f62(v0: List<Adt6>) -> Adt6 {
    f104(Fn9::F105, Adt6::C0, f74(v0))
}

pub fn f63(v0: Adt0, v1: Bytes) -> Bytes {
    let m205 = f7(f3(v0, v1));
    match m205 {
        None => {
            f4(Str::lit(""))
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f64(v0: List<(Bytes, Adt6)>, v1: Bytes) -> Adt6 {
    f106(Fn10::F107(v1), Adt6::C0, v0)
}

pub fn f65(v0: Adt0, v1: List<(Bytes, Adt6)>) -> R<Adt6> {
    Ok(f62(List::cons(f60(f22(f4(Str::lit("| ")), f98(v0.clone(), f4(Str::lit("constructor")))?)), {
        let a206 = f69(f97(v0, f4(Str::lit("binders"))), f4(Str::lit(" ")), f4(Str::lit("")));
        let a207 = List::cons(f60(f4(Str::lit(" => "))), List::cons(f64(v1, f4(Str::lit("body"))), List::<Adt6>::nil()));
        append_list(a206, a207)
    })))
}

pub fn f66(v0: Adt9) -> bool {
    let m208 = v0;
    match m208 {
        Adt9::C0(_) => {
            false
        }
        Adt9::C1(_) => {
            false
        }
        Adt9::C2 => {
            false
        }
        Adt9::C3 => {
            false
        }
        Adt9::C4 => {
            false
        }
        Adt9::C5 => {
            false
        }
        Adt9::C6 => {
            true
        }
    }
}

pub fn f67(v0: Adt0, v1: Adt9, v2: Bytes) -> R<Adt2> {
    let m209 = v1;
    match m209 {
        Adt9::C0(v3) => {
            f108(v0, v3, v2)
        }
        Adt9::C1(v4) => {
            Ok(f109(v4, v2))
        }
        Adt9::C2 => {
            Ok(f110(v2))
        }
        Adt9::C3 => {
            if f45(v2, f4(Str::lit("type"))) {
                Ok(Adt2::C1)
            } else {
                Ok(Adt2::C5)
            }
        }
        Adt9::C4 => {
            if f45(v2, f4(Str::lit("value"))) {
                Ok(Adt2::C0)
            } else {
                Ok(Adt2::C5)
            }
        }
        Adt9::C5 => {
            if f45(v2.clone(), f4(Str::lit("body"))) {
                Ok(Adt2::C0)
            } else {
                if f45(v2, f4(Str::lit("constructor"))) {
                    Ok(Adt2::C2)
                } else {
                    Ok(Adt2::C5)
                }
            }
        }
        Adt9::C6 => {
            Ok(Adt2::C5)
        }
    }
}

pub fn f68(v0: Adt0, v1: Adt0, v2: Adt2) -> R<Option<Adt0>> {
    let v3: Option<Bytes> = f80(v1)?;
    let m210 = v2.clone();
    match m210 {
        Adt2::C0 => {
            let m211 = v3;
            match m211 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v4) => {
                    let m212 = f111(v0.clone(), v2)?;
                    match m212 {
                        None => {
                            Ok(None::<Adt0>)
                        }
                        Some(v5) => {
                            f112(v0, v5, v4)
                        }
                    }
                }
            }
        }
        Adt2::C1 => {
            let m213 = v3;
            match m213 {
                None => {
                    Ok(None::<Adt0>)
                }
                Some(v6) => {
                    let m214 = f111(v0.clone(), v2)?;
                    match m214 {
                        None => {
                            Ok(None::<Adt0>)
                        }
                        Some(v7) => {
                            f112(v0, v7, v6)
                        }
                    }
                }
            }
        }
        Adt2::C2 => {
            Ok(None::<Adt0>)
        }
        Adt2::C3 => {
            Ok(f21(v0, f4(Str::lit("parameter"))))
        }
        Adt2::C4(r216) => {
            let v8 = (*r216).clone();
            let m215 = v3;
            match m215 {
                None => {
                    Ok(Some(v8))
                }
                Some(v9) => {
                    if f113(v0.clone(), v8.clone())? {
                        f112(v0, v8, v9)
                    } else {
                        Ok(Some(v8))
                    }
                }
            }
        }
        Adt2::C5 => {
            Ok(None::<Adt0>)
        }
        Adt2::C6 => {
            Ok(None::<Adt0>)
        }
        Adt2::C7 => {
            Ok(None::<Adt0>)
        }
        Adt2::C8 => {
            Ok(None::<Adt0>)
        }
        Adt2::C9 => {
            Ok(None::<Adt0>)
        }
        Adt2::C10 => {
            Ok(None::<Adt0>)
        }
        Adt2::C11 => {
            Ok(None::<Adt0>)
        }
        Adt2::C12 => {
            Ok(None::<Adt0>)
        }
        Adt2::C13 => {
            Ok(None::<Adt0>)
        }
        Adt2::C14 => {
            Ok(None::<Adt0>)
        }
    }
}

pub fn f69(v0: List<Adt6>, v1: Bytes, v2: Bytes) -> List<Adt6> {
    f74(f71(Fn7::F114(v2, v1), List::<Adt6>::nil(), v0))
}

pub fn f70(v0: List<Adt6>, v1: Bytes) -> List<Adt6> {
    f74({
        let (_, h217) = f115(Fn11::F116(v1), (true, List::<Adt6>::nil()), v0);
        h217
    })
}

pub fn f71(v0: Fn7, p221: List<Adt6>, p222: List<Adt6>) -> List<Adt6> {
    let m220 = (p221, p222);
    {
        let mut m220 = m220;
        loop {
            let step = {
                let (v1, v2) = m220;
                let m218 = v2;
                match m218.uncons() {
                    None => {
                        Err::<(List<Adt6>, List<Adt6>), List<Adt6>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt6>, List<Adt6>), List<Adt6>>(({
                            let c219: Fn7 = v0.clone();
                            c219.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m220 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f72(v0: List<Adt6>, v1: Adt6) -> List<Adt6> {
    let a223 = v0;
    let a224 = List::cons(Adt6::C4, List::cons(v1, List::<Adt6>::nil()));
    append_list(a223, a224)
}

pub fn f73(v0: Bytes, v1: Bytes, v2: List<Adt6>) -> Adt6 {
    let m225 = v2.clone();
    match m225.uncons() {
        None => {
            Adt6::C1(f117(v0, v1))
        }
        Some((_, _)) => {
            let v5: (bool, Adt6) = f118(Fn12::F119, (true, Adt6::C0), v2);
            Adt6::C6(std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C1(v0)), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C3(2u64, std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C5), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new({
                let (_, h226) = v5;
                h226
            }), std::rc::Rc::new(Adt6::C0))))))), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C5), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C1(v1)), std::rc::Rc::new(Adt6::C0))))))))))
        }
    }
}

pub fn f74(v0: List<Adt6>) -> List<Adt6> {
    f71(Fn7::F120, List::<Adt6>::nil(), v0)
}

pub fn f75(v0: bool, v1: u64) -> Bytes {
    if if v0 {
        let a227 = 0u64;
        let a228 = v1;
        nat_lt(a227, a228)
    } else {
        false
    } {
        let a229 = Bytes::lit(&[0x2d]);
        let a230 = f121(v1);
        append_bytes(a229, a230)
    } else {
        f121(v1)
    }
}

pub fn f76(v0: Bytes) -> R<Bytes> {
    if f103(v0.clone())? {
        Ok(v0)
    } else {
        f94(v0)
    }
}

pub fn f77(v0: Str) -> Bytes {
    let a231 = v0;
    utf8_encode(a231)
}

pub fn f78(v0: Adt0) -> R<List<Adt6>> {
    let m232 = v0;
    match m232 {
        Adt0::C0(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C1(_, _) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C2(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C3(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C4(_) => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C5 => {
            Ok(List::<Adt6>::nil())
        }
        Adt0::C6(r233, r234) => {
            let v7 = (*r233).clone();
            let v8 = (*r234).clone();
            Ok(List::cons(f40(v7)?, f78(v8)?))
        }
        Adt0::C7(_, _, _) => {
            Ok(List::<Adt6>::nil())
        }
    }
}

pub fn f79(v0: Option<Bytes>, v1: List<(Bytes, Adt6)>) -> R<Adt6> {
    let v2: List<(Bytes, Adt6)> = f122(Fn13::F123(v0.clone()), List::<(Bytes, Adt6)>::nil(), v1)?;
    Ok(f73({
        let m235 = v0;
        match m235 {
            None => {
                f77(Str::lit("{"))
            }
            Some(v3) => {
                f117(v3, f77(Str::lit("{")))
            }
        }
    }, f77(Str::lit("}")), f124(Fn14::F125, List::<Adt6>::nil(), f126(v2)?)))
}

pub fn f80(p243: Adt0) -> R<Option<Bytes>> {
    let m242 = p243;
    {
        let mut m242 = m242;
        loop {
            let step = {
                let v0 = m242;
                let m236 = v0;
                match m236 {
                    Adt0::C0(_) => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C1(_, _) => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C2(_) => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C3(_) => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C4(_) => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C5 => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C6(_, _) => {
                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                    }
                    Adt0::C7(v9, r240, r241) => {
                        let v10 = (*r240).clone();
                        let v11 = (*r241).clone();
                        let a237 = v9;
                        let a238 = Bytes::lit(&[0x6b, 0x69, 0x6e, 0x64]);
                        if equal(a237, a238) {
                            let m239 = v10;
                            match m239 {
                                Adt0::C0(_) => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                                Adt0::C1(_, _) => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                                Adt0::C2(v12) => {
                                    if f103(v12.clone())? {
                                        Err::<Adt0, R<Option<Bytes>>>(Ok(Some(v12)))
                                    } else {
                                        Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                    }
                                }
                                Adt0::C3(_) => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                                Adt0::C4(_) => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                                Adt0::C5 => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                                Adt0::C6(_, _) => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                                Adt0::C7(_, _, _) => {
                                    Err::<Adt0, R<Option<Bytes>>>(Ok(None::<Bytes>))
                                }
                            }
                        } else {
                            Ok::<Adt0, R<Option<Bytes>>>(v11)
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m242 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f81(v0: Adt0) -> R<List<(Bytes, Adt6)>> {
    let m244 = v0;
    match m244 {
        Adt0::C0(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C1(_, _) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C2(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C3(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C4(_) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C5 => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C6(_, _) => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Adt0::C7(v9, r245, r246) => {
            let v10 = (*r245).clone();
            let v11 = (*r246).clone();
            Ok(List::cons((v9, f40(v10)?), f81(v11)?))
        }
    }
}

pub fn f82(v0: Adt0, v1: Adt0) -> R<Option<Adt0>> {
    let m247 = f7(f19(v1, f4(Str::lit("$ref"))));
    match m247 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v2) => {
            Ok(f21(v0, f49(v2)?))
        }
    }
}

pub fn f83(v0: Fn8, p252: u64, p253: Adt12) -> R<(Adt12, bool)> {
    let m251 = (p252, p253);
    {
        let mut m251 = m251;
        loop {
            let step = {
                let (v1, v2) = m251;
                let m248 = v1;
                if m248 == 0 {
                    Err::<(u64, Adt12), R<(Adt12, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m248 - 1;
                    let m250 = {
                        let c249: Fn8 = v0.clone();
                        c249.apply(v2.clone())?
                    };
                    match m250 {
                        None => {
                            Err::<(u64, Adt12), R<(Adt12, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt12), R<(Adt12, bool)>>((v3, v4))
                        }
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

pub fn f84(v0: Bytes, v1: Adt12) -> R<Option<Adt12>> {
    f127(v0, v1)
}

pub fn f85(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let m257 = {
        let a254 = v0;
        let a255 = v1;
        let a256 = v2;
        slice_bytes(a254, a255, a256)
    };
    match m257 {
        None => {
            Bytes::lit(&[])
        }
        Some(v3) => {
            v3
        }
    }
}

pub fn f86(v0: u64, v1: u64, v2: Adt7) -> R<Option<Adt7>> {
    let m259 = match v2.clone() {
        Adt7::C0(_, _, h258) => {
            h258
        }
    };
    match m259.uncons() {
        None => {
            Ok(None::<Adt7>)
        }
        Some((v3, v4)) => {
            Ok(Some(f128(v0, v1, v2, v3, v4)?))
        }
    }
}

pub fn f87(v0: List<Bytes>) -> Bytes {
    let m262 = {
        let (h260, _) = f129(Fn15::F130, {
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

pub fn f88(v0: List<Bytes>) -> List<Bytes> {
    f131(Fn16::F132, List::<Bytes>::nil(), v0)
}

pub fn f89(v0: Adt0, v1: Bytes) -> R<bool> {
    let m263 = f90(v1.clone());
    match m263 {
        None => {
            if f45(v1.clone(), f4(Str::lit("var"))) {
                Ok(f5(f133(v0.clone(), f134(Str::lit("name")))?, {
                    let m264 = f7(f3(v0, f4(Str::lit("name"))));
                    match m264 {
                        None => {
                            false
                        }
                        Some(v3) => {
                            f135(v3)?
                        }
                    }
                }))
            } else {
                if f45(v1.clone(), f4(Str::lit("nat"))) {
                    Ok(f5(f133(v0.clone(), f134(Str::lit("value")))?, {
                        let m265 = f7(f3(v0, f4(Str::lit("value"))));
                        match m265 {
                            None => {
                                false
                            }
                            Some(v4) => {
                                f136(v4)?
                            }
                        }
                    }))
                } else {
                    if f45(v1.clone(), f4(Str::lit("bool"))) {
                        Ok(f5(f133(v0.clone(), f134(Str::lit("value")))?, {
                            let m266 = f3(v0, f4(Str::lit("value")));
                            match m266 {
                                None => {
                                    false
                                }
                                Some(v5) => {
                                    let m267 = f93(v5);
                                    match m267 {
                                        None => {
                                            false
                                        }
                                        Some(_) => {
                                            true
                                        }
                                    }
                                }
                            }
                        }))
                    } else {
                        if f45(v1.clone(), f4(Str::lit("string"))) {
                            Ok(f5(f133(v0.clone(), f134(Str::lit("value")))?, {
                                let m268 = f7(f3(v0, f4(Str::lit("value"))));
                                match m268 {
                                    None => {
                                        false
                                    }
                                    Some(_) => {
                                        true
                                    }
                                }
                            }))
                        } else {
                            if f45(v1.clone(), f4(Str::lit("bytes"))) {
                                Ok(f5(f133(v0.clone(), f134(Str::lit("hex")))?, {
                                    let m269 = f7(f3(v0, f4(Str::lit("hex"))));
                                    match m269 {
                                        None => {
                                            false
                                        }
                                        Some(v8) => {
                                            f137(v8)?
                                        }
                                    }
                                }))
                            } else {
                                if f45(v1.clone(), f4(Str::lit("unit"))) {
                                    f133(v0, List::cons(f4(Str::lit("kind")), List::<Bytes>::nil()))
                                } else {
                                    if f45(v1.clone(), f4(Str::lit("integer"))) {
                                        Ok(f5(f133(v0.clone(), f138(Str::lit("representation"), Str::lit("value")))?, {
                                            let m270 = f7(f3(v0.clone(), f4(Str::lit("value"))));
                                            match m270 {
                                                None => {
                                                    false
                                                }
                                                Some(v9) => {
                                                    let m271 = f7(f3(v0, f4(Str::lit("representation"))));
                                                    match m271 {
                                                        None => {
                                                            false
                                                        }
                                                        Some(v10) => {
                                                            f5(f102({
                                                                let m272 = f95(v10);
                                                                match m272 {
                                                                    None => {
                                                                        None::<Adt0>
                                                                    }
                                                                    Some(_) => {
                                                                        Some(Adt0::C5)
                                                                    }
                                                                }
                                                            }), f139(v9)?)
                                                        }
                                                    }
                                                }
                                            }
                                        }))
                                    } else {
                                        if f45(v1.clone(), f4(Str::lit("pair"))) {
                                            f133(v0, f138(Str::lit("left"), Str::lit("right")))
                                        } else {
                                            if if f45(v1.clone(), f4(Str::lit("not"))) {
                                                true
                                            } else {
                                                if f45(v1.clone(), f4(Str::lit("first"))) {
                                                    true
                                                } else {
                                                    f45(v1.clone(), f4(Str::lit("second")))
                                                }
                                            } {
                                                f133(v0, f134(Str::lit("value")))
                                            } else {
                                                if f45(v1.clone(), f4(Str::lit("cons"))) {
                                                    f133(v0, f138(Str::lit("head"), Str::lit("tail")))
                                                } else {
                                                    if f45(v1.clone(), f4(Str::lit("nil"))) {
                                                        f133(v0, f134(Str::lit("element")))
                                                    } else {
                                                        if f45(v1.clone(), f4(Str::lit("if"))) {
                                                            f133(v0, f140(Str::lit("condition"), Str::lit("then_value"), Str::lit("else_value")))
                                                        } else {
                                                            if f45(v1.clone(), f4(Str::lit("let"))) {
                                                                Ok(f5(f133(v0.clone(), f140(Str::lit("binder"), Str::lit("value"), Str::lit("body")))?, f141(f3(v0, f4(Str::lit("binder"))))?))
                                                            } else {
                                                                if f45(v1.clone(), f4(Str::lit("forall"))) {
                                                                    Ok(f5(f133(v0.clone(), f138(Str::lit("binder"), Str::lit("body")))?, f141(f3(v0, f4(Str::lit("binder"))))?))
                                                                } else {
                                                                    if f45(v1.clone(), f4(Str::lit("lambda"))) {
                                                                        Ok(f5(f133(v0.clone(), f140(Str::lit("parameters"), Str::lit("captures"), Str::lit("body")))?, f5(f142(v0.clone(), f4(Str::lit("parameters")), Fn17::F143)?, f142(v0, f4(Str::lit("captures")), Fn17::F144)?)))
                                                                    } else {
                                                                        if f45(v1.clone(), f4(Str::lit("apply"))) {
                                                                            Ok(f5(f133(v0.clone(), f138(Str::lit("function"), Str::lit("arguments")))?, f145(v0, f4(Str::lit("arguments")))))
                                                                        } else {
                                                                            if f45(v1.clone(), f4(Str::lit("project"))) {
                                                                                Ok(f5(f133(v0.clone(), f138(Str::lit("value"), Str::lit("field")))?, {
                                                                                    let m273 = f7(f3(v0, f4(Str::lit("field"))));
                                                                                    match m273 {
                                                                                        None => {
                                                                                            false
                                                                                        }
                                                                                        Some(v12) => {
                                                                                            f103(v12)?
                                                                                        }
                                                                                    }
                                                                                }))
                                                                            } else {
                                                                                if f45(v1.clone(), f4(Str::lit("call"))) {
                                                                                    Ok(f5(f146(v0.clone(), f138(Str::lit("function"), Str::lit("arguments")))?, f5({
                                                                                        let m274 = f3(v0.clone(), f4(Str::lit("function")));
                                                                                        match m274 {
                                                                                            None => {
                                                                                                false
                                                                                            }
                                                                                            Some(v13) => {
                                                                                                let m275 = f59(v13.clone())?;
                                                                                                match m275 {
                                                                                                    None => {
                                                                                                        false
                                                                                                    }
                                                                                                    Some(_) => {
                                                                                                        let m276 = f7(f19(v13, f4(Str::lit("name"))));
                                                                                                        match m276 {
                                                                                                            None => {
                                                                                                                false
                                                                                                            }
                                                                                                            Some(v15) => {
                                                                                                                f135(v15)?
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }, f5(f147(v0.clone())?, f145(v0, f4(Str::lit("arguments")))))))
                                                                                } else {
                                                                                    if f45(v1.clone(), f4(Str::lit("constructor"))) {
                                                                                        Ok(f5(f146(v0.clone(), f138(Str::lit("constructor"), Str::lit("arguments")))?, f5(f148(f3(v0.clone(), f4(Str::lit("constructor"))))?, f5(f147(v0.clone())?, f145(v0, f4(Str::lit("arguments")))))))
                                                                                    } else {
                                                                                        if f45(v1.clone(), f4(Str::lit("function_ref"))) {
                                                                                            Ok(f5(f146(v0.clone(), f134(Str::lit("function")))?, f5(f148(f3(v0.clone(), f4(Str::lit("function"))))?, f147(v0)?)))
                                                                                        } else {
                                                                                            if f45(v1.clone(), f4(Str::lit("record"))) {
                                                                                                Ok(f5(f146(v0.clone(), f138(Str::lit("type"), Str::lit("fields")))?, f5(f148(f3(v0.clone(), f4(Str::lit("type"))))?, f5(f147(v0.clone())?, f142(v0, f4(Str::lit("fields")), Fn17::F149)?))))
                                                                                            } else {
                                                                                                if f45(v1.clone(), f4(Str::lit("primitive"))) {
                                                                                                    Ok(f5(f133(v0.clone(), f140(Str::lit("operation"), Str::lit("arguments"), Str::lit("result")))?, f5({
                                                                                                        let m277 = f7(f3(v0.clone(), f4(Str::lit("operation"))));
                                                                                                        match m277 {
                                                                                                            None => {
                                                                                                                false
                                                                                                            }
                                                                                                            Some(v16) => {
                                                                                                                f103(v16)?
                                                                                                            }
                                                                                                        }
                                                                                                    }, f145(v0, f4(Str::lit("arguments"))))))
                                                                                                } else {
                                                                                                    if f45(v1.clone(), f4(Str::lit("checked_apply"))) {
                                                                                                        Ok(f5(f146(v0.clone(), f140(Str::lit("model"), Str::lit("arguments"), Str::lit("checks")))?, f5(f148(f3(v0.clone(), f4(Str::lit("model"))))?, f5(f147(v0.clone())?, f5(f145(v0.clone(), f4(Str::lit("arguments"))), f142(v0, f4(Str::lit("checks")), Fn17::F150)?)))))
                                                                                                    } else {
                                                                                                        if f45(v1, f4(Str::lit("match"))) {
                                                                                                            Ok(f5(f133(v0.clone(), f138(Str::lit("scrutinee"), Str::lit("branches")))?, f142(v0, f4(Str::lit("branches")), Fn17::F151)?))
                                                                                                        } else {
                                                                                                            Ok(false)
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
                        }
                    }
                }
            }
        }
        Some(_) => {
            f133(v0, List::cons(f4(Str::lit("kind")), List::cons(f91(v1.clone()), List::cons(f92(v1), List::<Bytes>::nil()))))
        }
    }
}

pub fn f90(v0: Bytes) -> Option<Bytes> {
    if f45(v0.clone(), f4(Str::lit("add"))) {
        Some(f4(Str::lit("+")))
    } else {
        if f45(v0.clone(), f4(Str::lit("eq"))) {
            Some(f4(Str::lit("=")))
        } else {
            if f45(v0.clone(), f4(Str::lit("le"))) {
                Some(f4(Str::lit("<=")))
            } else {
                if f45(v0.clone(), f4(Str::lit("lt"))) {
                    Some(f4(Str::lit("<")))
                } else {
                    if f45(v0.clone(), f4(Str::lit("beq"))) {
                        Some(f4(Str::lit("=?")))
                    } else {
                        if f45(v0.clone(), f4(Str::lit("ble"))) {
                            Some(f4(Str::lit("<=?")))
                        } else {
                            if f45(v0.clone(), f4(Str::lit("blt"))) {
                                Some(f4(Str::lit("<?")))
                            } else {
                                if f45(v0.clone(), f4(Str::lit("and"))) {
                                    Some(f4(Str::lit("&&")))
                                } else {
                                    if f45(v0.clone(), f4(Str::lit("or"))) {
                                        Some(f4(Str::lit("||")))
                                    } else {
                                        if f45(v0.clone(), f4(Str::lit("prop_and"))) {
                                            Some(f4(Str::lit("/\\")))
                                        } else {
                                            if f45(v0.clone(), f4(Str::lit("iff"))) {
                                                Some(f4(Str::lit("<->")))
                                            } else {
                                                if f45(v0, f4(Str::lit("implies"))) {
                                                    Some(f4(Str::lit("->")))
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

pub fn f91(v0: Bytes) -> Bytes {
    if f45(v0, f4(Str::lit("implies"))) {
        f4(Str::lit("premise"))
    } else {
        f4(Str::lit("left"))
    }
}

pub fn f92(v0: Bytes) -> Bytes {
    if f45(v0, f4(Str::lit("implies"))) {
        f4(Str::lit("conclusion"))
    } else {
        f4(Str::lit("right"))
    }
}

pub fn f93(v0: Adt0) -> Option<bool> {
    let m278 = v0;
    match m278 {
        Adt0::C0(v1) => {
            Some(v1)
        }
        Adt0::C1(_, _) => {
            None::<bool>
        }
        Adt0::C2(_) => {
            None::<bool>
        }
        Adt0::C3(_) => {
            None::<bool>
        }
        Adt0::C4(_) => {
            None::<bool>
        }
        Adt0::C5 => {
            None::<bool>
        }
        Adt0::C6(_, _) => {
            None::<bool>
        }
        Adt0::C7(_, _, _) => {
            None::<bool>
        }
    }
}

pub fn f94(v0: Bytes) -> R<Bytes> {
    let v1: u64 = {
        let a279 = v0.clone();
        length_bytes(a279)
    };
    let v2: Adt13 = {
        let (h280, _) = f152(Fn18::F153(v1, v0), {
            let a281 = v1;
            let a282 = 1u64;
            nat_add(a281, a282)?
        }, Adt13::C0(0u64, List::<Bytes>::nil()))?;
        h280
    };
    Ok(f154(f154(f155(Str::lit("\"")), f156(match v2 {
        Adt13::C0(_, h283) => {
            h283
        }
    })), f155(Str::lit("\""))))
}

pub fn f95(v0: Bytes) -> Option<Bytes> {
    if f45(v0.clone(), f4(Str::lit("int"))) {
        Some(f4(Str::lit("Int")))
    } else {
        if f45(v0.clone(), f4(Str::lit("int8"))) {
            Some(f4(Str::lit("Int8")))
        } else {
            if f45(v0.clone(), f4(Str::lit("int16"))) {
                Some(f4(Str::lit("Int16")))
            } else {
                if f45(v0.clone(), f4(Str::lit("int32"))) {
                    Some(f4(Str::lit("Int32")))
                } else {
                    if f45(v0.clone(), f4(Str::lit("int64"))) {
                        Some(f4(Str::lit("Int64")))
                    } else {
                        if f45(v0.clone(), f4(Str::lit("uint8"))) {
                            Some(f4(Str::lit("UInt8")))
                        } else {
                            if f45(v0.clone(), f4(Str::lit("uint16"))) {
                                Some(f4(Str::lit("UInt16")))
                            } else {
                                if f45(v0.clone(), f4(Str::lit("uint32"))) {
                                    Some(f4(Str::lit("UInt32")))
                                } else {
                                    if f45(v0, f4(Str::lit("uint64"))) {
                                        Some(f4(Str::lit("UInt64")))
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

pub fn f96(v0: Bytes, v1: List<Adt6>) -> Adt6 {
    f62(List::cons(f60(f22(f4(Str::lit("(")), v0)), {
        let a284 = v1;
        let a285 = List::cons(f60(f4(Str::lit(")"))), List::<Adt6>::nil());
        append_list(a284, a285)
    }))
}

pub fn f97(v0: Adt0, v1: Bytes) -> List<Adt6> {
    let m286 = f2(f3(v0, v1));
    match m286 {
        None => {
            List::<Adt6>::nil()
        }
        Some(v2) => {
            f157(Fn19::F158, List::<Adt6>::nil(), f11(v2))
        }
    }
}

pub fn f98(v0: Adt0, v1: Bytes) -> R<Bytes> {
    let m287 = f3(v0, v1);
    match m287 {
        None => {
            Ok(f4(Str::lit("")))
        }
        Some(v2) => {
            let m288 = f59(v2)?;
            match m288 {
                None => {
                    Ok(f4(Str::lit("")))
                }
                Some(v3) => {
                    Ok(v3)
                }
            }
        }
    }
}

pub fn f99(v0: Adt0, v1: List<(Bytes, Adt6)>) -> List<Adt6> {
    if f102(f3(v0, f4(Str::lit("type_arguments")))) {
        List::cons(f60(f4(Str::lit(" "))), List::cons(f64(v1, f4(Str::lit("type_arguments"))), List::<Adt6>::nil()))
    } else {
        List::<Adt6>::nil()
    }
}

pub fn f100(v0: Adt0, v1: Bytes) -> R<bool> {
    let m289 = f101(v1.clone());
    match m289 {
        None => {
            if f45(v1.clone(), f4(Str::lit("parameter"))) {
                Ok(f5(f133(v0.clone(), f134(Str::lit("name")))?, {
                    let m290 = f7(f3(v0, f4(Str::lit("name"))));
                    match m290 {
                        None => {
                            false
                        }
                        Some(v3) => {
                            f103(v3)?
                        }
                    }
                }))
            } else {
                if if f45(v1.clone(), f4(Str::lit("list"))) {
                    true
                } else {
                    f45(v1.clone(), f4(Str::lit("set")))
                } {
                    f133(v0, f134(Str::lit("element")))
                } else {
                    if f45(v1.clone(), f4(Str::lit("option"))) {
                        f133(v0, f134(Str::lit("value")))
                    } else {
                        if f45(v1.clone(), f4(Str::lit("result"))) {
                            f133(v0, f138(Str::lit("ok"), Str::lit("error")))
                        } else {
                            if f45(v1.clone(), f4(Str::lit("map"))) {
                                f133(v0, f138(Str::lit("key"), Str::lit("value")))
                            } else {
                                if f45(v1.clone(), f4(Str::lit("product"))) {
                                    f133(v0, f138(Str::lit("left"), Str::lit("right")))
                                } else {
                                    if f45(v1.clone(), f4(Str::lit("function"))) {
                                        Ok(f5(f133(v0.clone(), f138(Str::lit("parameters"), Str::lit("result")))?, f145(v0, f4(Str::lit("parameters")))))
                                    } else {
                                        if f45(v1, f4(Str::lit("named"))) {
                                            Ok(f5(f133(v0.clone(), f138(Str::lit("member"), Str::lit("arguments")))?, {
                                                let m291 = f3(v0.clone(), f4(Str::lit("member")));
                                                match m291 {
                                                    None => {
                                                        false
                                                    }
                                                    Some(v4) => {
                                                        let m292 = f1(v4.clone());
                                                        match m292 {
                                                            None => {
                                                                false
                                                            }
                                                            Some(v5) => {
                                                                let m293 = f7(f3(v5.clone(), f4(Str::lit("name"))));
                                                                match m293 {
                                                                    None => {
                                                                        false
                                                                    }
                                                                    Some(v6) => {
                                                                        f5(!f5(!f102(f3(v5, f4(Str::lit("module")))), f159(v6)), f5(f145(v0, f4(Str::lit("arguments"))), f102({
                                                                            let m294 = f59(v4)?;
                                                                            match m294 {
                                                                                None => {
                                                                                    None::<Adt0>
                                                                                }
                                                                                Some(_) => {
                                                                                    Some(Adt0::C5)
                                                                                }
                                                                            }
                                                                        })))
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }))
                                        } else {
                                            Ok(false)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Some(_) => {
            f133(v0, List::cons(f4(Str::lit("kind")), List::<Bytes>::nil()))
        }
    }
}

pub fn f101(v0: Bytes) -> Option<Bytes> {
    if f45(v0.clone(), f4(Str::lit("bool"))) {
        Some(f4(Str::lit("Bool")))
    } else {
        if f45(v0.clone(), f4(Str::lit("bytes"))) {
            Some(f4(Str::lit("Bytes")))
        } else {
            if f45(v0.clone(), f4(Str::lit("int"))) {
                Some(f4(Str::lit("Int")))
            } else {
                if f45(v0.clone(), f4(Str::lit("int8"))) {
                    Some(f4(Str::lit("Int8")))
                } else {
                    if f45(v0.clone(), f4(Str::lit("int16"))) {
                        Some(f4(Str::lit("Int16")))
                    } else {
                        if f45(v0.clone(), f4(Str::lit("int32"))) {
                            Some(f4(Str::lit("Int32")))
                        } else {
                            if f45(v0.clone(), f4(Str::lit("int64"))) {
                                Some(f4(Str::lit("Int64")))
                            } else {
                                if f45(v0.clone(), f4(Str::lit("nat"))) {
                                    Some(f4(Str::lit("Nat")))
                                } else {
                                    if f45(v0.clone(), f4(Str::lit("ordering"))) {
                                        Some(f4(Str::lit("Ordering")))
                                    } else {
                                        if f45(v0.clone(), f4(Str::lit("prop"))) {
                                            Some(f4(Str::lit("Prop")))
                                        } else {
                                            if f45(v0.clone(), f4(Str::lit("string"))) {
                                                Some(f4(Str::lit("String")))
                                            } else {
                                                if f45(v0.clone(), f4(Str::lit("type"))) {
                                                    Some(f4(Str::lit("Type")))
                                                } else {
                                                    if f45(v0.clone(), f4(Str::lit("uint8"))) {
                                                        Some(f4(Str::lit("UInt8")))
                                                    } else {
                                                        if f45(v0.clone(), f4(Str::lit("uint16"))) {
                                                            Some(f4(Str::lit("UInt16")))
                                                        } else {
                                                            if f45(v0.clone(), f4(Str::lit("uint32"))) {
                                                                Some(f4(Str::lit("UInt32")))
                                                            } else {
                                                                if f45(v0.clone(), f4(Str::lit("uint64"))) {
                                                                    Some(f4(Str::lit("UInt64")))
                                                                } else {
                                                                    if f45(v0.clone(), f4(Str::lit("unit"))) {
                                                                        Some(f4(Str::lit("Unit")))
                                                                    } else {
                                                                        if f45(v0.clone(), f4(Str::lit("contract_violation"))) {
                                                                            Some(f4(Str::lit("ContractViolation")))
                                                                        } else {
                                                                            if f45(v0, f4(Str::lit("reasoning_failure"))) {
                                                                                Some(f4(Str::lit("ReasoningFailure")))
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

pub fn f102(v0: Option<Adt0>) -> bool {
    let m295 = v0;
    match m295 {
        None => {
            false
        }
        Some(_) => {
            true
        }
    }
}

pub fn f103(v0: Bytes) -> R<bool> {
    let a297 = {
        let a296 = v0.clone();
        length_bytes(a296)
    };
    let a298 = 0u64;
    if nat_eq(a297, a298) {
        Ok(false)
    } else {
        if f160(f161(v0.clone(), 0u64)?) {
            let a300 = f162(v0.clone(), 1u64)?;
            let a301 = {
                let a299 = v0.clone();
                length_bytes(a299)
            };
            if nat_eq(a300, a301) {
                let a302 = f163(v0);
                Ok(bool_not(a302))
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}

pub fn f104(v0: Fn9, p306: Adt6, p307: List<Adt6>) -> Adt6 {
    let m305 = (p306, p307);
    {
        let mut m305 = m305;
        loop {
            let step = {
                let (v1, v2) = m305;
                let m303 = v2;
                match m303.uncons() {
                    None => {
                        Err::<(Adt6, List<Adt6>), Adt6>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt6, List<Adt6>), Adt6>(({
                            let c304: Fn9 = v0.clone();
                            c304.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m305 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f105(v0: Adt6, v1: Adt6) -> Adt6 {
    Adt6::C2(std::rc::Rc::new(v1), std::rc::Rc::new(v0))
}

pub fn f106(v0: Fn10, p311: Adt6, p312: List<(Bytes, Adt6)>) -> Adt6 {
    let m310 = (p311, p312);
    {
        let mut m310 = m310;
        loop {
            let step = {
                let (v1, v2) = m310;
                let m308 = v2;
                match m308.uncons() {
                    None => {
                        Err::<(Adt6, List<(Bytes, Adt6)>), Adt6>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(Adt6, List<(Bytes, Adt6)>), Adt6>(({
                            let c309: Fn10 = v0.clone();
                            c309.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m310 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f107(v0: Bytes, v1: Adt6, v2: (Bytes, Adt6)) -> Adt6 {
    if f45({
        let (h313, _) = v2;
        h313
    }, v0) {
        let (_, h314) = v2;
        h314
    } else {
        v1
    }
}

pub fn f108(v0: Adt0, v1: Option<Adt0>, v2: Bytes) -> R<Adt2> {
    let m315 = v1;
    match m315 {
        None => {
            Ok(Adt2::C5)
        }
        Some(v3) => {
            let m316 = f19(f30(v0.clone(), v3)?, f4(Str::lit("properties")));
            match m316 {
                None => {
                    Ok(Adt2::C5)
                }
                Some(v4) => {
                    let m317 = f19(v4, v2);
                    match m317 {
                        None => {
                            Ok(Adt2::C5)
                        }
                        Some(v5) => {
                            f31(v0, v5)
                        }
                    }
                }
            }
        }
    }
}

pub fn f109(v0: Bytes, v1: Bytes) -> Adt2 {
    if f45(v1.clone(), f4(Str::lit("element"))) {
        Adt2::C1
    } else {
        if f45(v1.clone(), f4(Str::lit("binder"))) {
            Adt2::C3
        } else {
            if f45(v1.clone(), f4(Str::lit("parameters"))) {
                Adt2::C8
            } else {
                if f45(v1.clone(), f4(Str::lit("arguments"))) {
                    Adt2::C6
                } else {
                    if f45(v1.clone(), f4(Str::lit("type_arguments"))) {
                        Adt2::C7
                    } else {
                        if f45(v1.clone(), f4(Str::lit("fields"))) {
                            Adt2::C11
                        } else {
                            if f45(v1.clone(), f4(Str::lit("branches"))) {
                                Adt2::C13
                            } else {
                                if f45(v1.clone(), f4(Str::lit("result"))) {
                                    Adt2::C1
                                } else {
                                    if if f45(v1.clone(), f4(Str::lit("type"))) {
                                        true
                                    } else {
                                        if f45(v1.clone(), f4(Str::lit("constructor"))) {
                                            true
                                        } else {
                                            f45(v1.clone(), f4(Str::lit("model")))
                                        }
                                    } {
                                        Adt2::C2
                                    } else {
                                        if f45(v1, f4(Str::lit("function"))) {
                                            if f45(v0, f4(Str::lit("apply"))) {
                                                Adt2::C0
                                            } else {
                                                Adt2::C2
                                            }
                                        } else {
                                            Adt2::C0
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

pub fn f110(v0: Bytes) -> Adt2 {
    if f45(v0.clone(), f4(Str::lit("parameters"))) {
        Adt2::C9
    } else {
        if f45(v0.clone(), f4(Str::lit("arguments"))) {
            Adt2::C10
        } else {
            if f45(v0.clone(), f4(Str::lit("member"))) {
                Adt2::C2
            } else {
                if f45(v0, f4(Str::lit("name"))) {
                    Adt2::C5
                } else {
                    Adt2::C1
                }
            }
        }
    }
}

pub fn f111(v0: Adt0, v1: Adt2) -> R<Option<Adt0>> {
    let m318 = v1;
    match m318 {
        Adt2::C0 => {
            Ok(f21(v0, f4(Str::lit("term"))))
        }
        Adt2::C1 => {
            Ok(f21(v0, f4(Str::lit("type"))))
        }
        Adt2::C2 => {
            Ok(None::<Adt0>)
        }
        Adt2::C3 => {
            Ok(None::<Adt0>)
        }
        Adt2::C4(r319) => {
            let v2 = (*r319).clone();
            if f113(v0, v2.clone())? {
                Ok(Some(v2))
            } else {
                Ok(None::<Adt0>)
            }
        }
        Adt2::C5 => {
            Ok(None::<Adt0>)
        }
        Adt2::C6 => {
            Ok(None::<Adt0>)
        }
        Adt2::C7 => {
            Ok(None::<Adt0>)
        }
        Adt2::C8 => {
            Ok(None::<Adt0>)
        }
        Adt2::C9 => {
            Ok(None::<Adt0>)
        }
        Adt2::C10 => {
            Ok(None::<Adt0>)
        }
        Adt2::C11 => {
            Ok(None::<Adt0>)
        }
        Adt2::C12 => {
            Ok(None::<Adt0>)
        }
        Adt2::C13 => {
            Ok(None::<Adt0>)
        }
        Adt2::C14 => {
            Ok(None::<Adt0>)
        }
    }
}

pub fn f112(v0: Adt0, v1: Adt0, v2: Bytes) -> R<Option<Adt0>> {
    let m320 = f2(f19(f30(v0.clone(), v1)?, f4(Str::lit("oneOf"))));
    match m320 {
        None => {
            Ok(None::<Adt0>)
        }
        Some(v3) => {
            f164(Fn20::F165(v2, std::rc::Rc::new(v0)), None::<Adt0>, f11(v3))
        }
    }
}

pub fn f113(v0: Adt0, v1: Adt0) -> R<bool> {
    let m321 = f2(f19(f30(v0.clone(), v1)?, f4(Str::lit("oneOf"))));
    match m321 {
        None => {
            Ok(false)
        }
        Some(v2) => {
            f166(Fn21::F167(std::rc::Rc::new(v0)), true, f11(v2))
        }
    }
}

pub fn f114(v0: Bytes, v1: Bytes, v2: List<Adt6>, v3: Adt6) -> List<Adt6> {
    List::cons(f60(v0), List::cons(v3, List::cons(f60(v1), v2)))
}

pub fn f115(v0: Fn11, p325: (bool, List<Adt6>), p326: List<Adt6>) -> (bool, List<Adt6>) {
    let m324 = (p325, p326);
    {
        let mut m324 = m324;
        loop {
            let step = {
                let (v1, v2) = m324;
                let m322 = v2;
                match m322.uncons() {
                    None => {
                        Err::<((bool, List<Adt6>), List<Adt6>), (bool, List<Adt6>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((bool, List<Adt6>), List<Adt6>), (bool, List<Adt6>)>(({
                            let c323: Fn11 = v0.clone();
                            c323.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m324 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f116(v0: Bytes, v1: (bool, List<Adt6>), v2: Adt6) -> (bool, List<Adt6>) {
    let (h327, _) = v1;
    if h327 {
        (false, List::cons(v2, {
            let (_, h328) = v1;
            h328
        }))
    } else {
        (false, List::cons(v2, List::cons(f60(v0), {
            let (_, h329) = v1;
            h329
        })))
    }
}

pub fn f117(v0: Bytes, v1: Bytes) -> Bytes {
    let a330 = v0;
    let a331 = v1;
    append_bytes(a330, a331)
}

pub fn f118(v0: Fn12, p335: (bool, Adt6), p336: List<Adt6>) -> (bool, Adt6) {
    let m334 = (p335, p336);
    {
        let mut m334 = m334;
        loop {
            let step = {
                let (v1, v2) = m334;
                let m332 = v2;
                match m332.uncons() {
                    None => {
                        Err::<((bool, Adt6), List<Adt6>), (bool, Adt6)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((bool, Adt6), List<Adt6>), (bool, Adt6)>(({
                            let c333: Fn12 = v0.clone();
                            c333.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m334 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f119(v0: (bool, Adt6), v1: Adt6) -> (bool, Adt6) {
    f168(v0, v1)
}

pub fn f120(v0: List<Adt6>, v1: Adt6) -> List<Adt6> {
    List::cons(v1, v0)
}

pub fn f121(v0: u64) -> Bytes {
    f169(f170(), 10u64, v0)
}

pub fn f122(v0: Fn13, p340: List<(Bytes, Adt6)>, p341: List<(Bytes, Adt6)>) -> R<List<(Bytes, Adt6)>> {
    let m339 = (p340, p341);
    {
        let mut m339 = m339;
        loop {
            let step = {
                let (v1, v2) = m339;
                let m337 = v2;
                match m337.uncons() {
                    None => {
                        Err::<(List<(Bytes, Adt6)>, List<(Bytes, Adt6)>), R<List<(Bytes, Adt6)>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<(Bytes, Adt6)>, List<(Bytes, Adt6)>), R<List<(Bytes, Adt6)>>>(({
                            let c338: Fn13 = v0.clone();
                            c338.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m339 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f123(v0: Option<Bytes>, v1: List<(Bytes, Adt6)>, v2: (Bytes, Adt6)) -> R<List<(Bytes, Adt6)>> {
    let m342 = v0;
    match m342 {
        None => {
            Ok(List::cons((f171({
                let (h349, _) = v2.clone();
                h349
            }), f172({
                let (h350, _) = v2;
                h350
            }, {
                let (_, h351) = v2;
                h351
            })?), v1))
        }
        Some(_) => {
            let a344 = {
                let (h343, _) = v2.clone();
                h343
            };
            let a345 = Bytes::lit(&[0x6b, 0x69, 0x6e, 0x64]);
            if equal(a344, a345) {
                Ok(v1)
            } else {
                Ok(List::cons((f171({
                    let (h346, _) = v2.clone();
                    h346
                }), f172({
                    let (h347, _) = v2;
                    h347
                }, {
                    let (_, h348) = v2;
                    h348
                })?), v1))
            }
        }
    }
}

pub fn f124(v0: Fn14, p355: List<Adt6>, p356: List<(Bytes, Adt6)>) -> List<Adt6> {
    let m354 = (p355, p356);
    {
        let mut m354 = m354;
        loop {
            let step = {
                let (v1, v2) = m354;
                let m352 = v2;
                match m352.uncons() {
                    None => {
                        Err::<(List<Adt6>, List<(Bytes, Adt6)>), List<Adt6>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt6>, List<(Bytes, Adt6)>), List<Adt6>>(({
                            let c353: Fn14 = v0.clone();
                            c353.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m354 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f125(v0: List<Adt6>, v1: (Bytes, Adt6)) -> List<Adt6> {
    List::cons({
        let (_, h357) = v1;
        h357
    }, v0)
}

pub fn f126(v0: List<(Bytes, Adt6)>) -> R<List<(Bytes, Adt6)>> {
    let v1: List<List<(Bytes, Adt6)>> = f173(f174(Fn22::F175, List::<List<(Bytes, Adt6)>>::nil(), v0.clone()));
    let m362 = {
        let (h358, _) = f176(Fn23::F177, {
            let a360 = {
                let a359 = v0;
                length_list(a359)
            };
            let a361 = 1u64;
            nat_add(a360, a361)?
        }, v1)?;
        h358
    };
    match m362.uncons() {
        None => {
            Ok(List::<(Bytes, Adt6)>::nil())
        }
        Some((v2, _)) => {
            Ok(v2)
        }
    }
}

pub fn f127(v0: Bytes, v1: Adt12) -> R<Option<Adt12>> {
    let v2: u64 = match v1.clone() {
        Adt12::C0(h363, _) => {
            h363
        }
    };
    let m364 = f178(v0, v2);
    match m364 {
        None => {
            Ok(None::<Adt12>)
        }
        Some(v3) => {
            Ok(Some(Adt12::C0({
                let a365 = v2;
                let a366 = 1u64;
                nat_add(a365, a366)?
            }, {
                let a413 = {
                    let v4: u8 = v3;
                    let a411 = {
                        let a387 = {
                            let a375 = {
                                let a369 = {
                                    let a367 = v4;
                                    let a368 = 128u8;
                                    fixed_u8::bit_and(a367, a368)
                                };
                                let a370 = 128u8;
                                if equal(a369, a370) {
                                    128u64
                                } else {
                                    0u64
                                }
                            };
                            let a376 = {
                                let a373 = {
                                    let a371 = v4;
                                    let a372 = 64u8;
                                    fixed_u8::bit_and(a371, a372)
                                };
                                let a374 = 64u8;
                                if equal(a373, a374) {
                                    64u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a375, a376)?
                        };
                        let a388 = {
                            let a385 = {
                                let a379 = {
                                    let a377 = v4;
                                    let a378 = 32u8;
                                    fixed_u8::bit_and(a377, a378)
                                };
                                let a380 = 32u8;
                                if equal(a379, a380) {
                                    32u64
                                } else {
                                    0u64
                                }
                            };
                            let a386 = {
                                let a383 = {
                                    let a381 = v4;
                                    let a382 = 16u8;
                                    fixed_u8::bit_and(a381, a382)
                                };
                                let a384 = 16u8;
                                if equal(a383, a384) {
                                    16u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a385, a386)?
                        };
                        nat_add(a387, a388)?
                    };
                    let a412 = {
                        let a409 = {
                            let a397 = {
                                let a391 = {
                                    let a389 = v4;
                                    let a390 = 8u8;
                                    fixed_u8::bit_and(a389, a390)
                                };
                                let a392 = 8u8;
                                if equal(a391, a392) {
                                    8u64
                                } else {
                                    0u64
                                }
                            };
                            let a398 = {
                                let a395 = {
                                    let a393 = v4;
                                    let a394 = 4u8;
                                    fixed_u8::bit_and(a393, a394)
                                };
                                let a396 = 4u8;
                                if equal(a395, a396) {
                                    4u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a397, a398)?
                        };
                        let a410 = {
                            let a407 = {
                                let a401 = {
                                    let a399 = v4;
                                    let a400 = 2u8;
                                    fixed_u8::bit_and(a399, a400)
                                };
                                let a402 = 2u8;
                                if equal(a401, a402) {
                                    2u64
                                } else {
                                    0u64
                                }
                            };
                            let a408 = {
                                let a405 = {
                                    let a403 = v4;
                                    let a404 = 1u8;
                                    fixed_u8::bit_and(a403, a404)
                                };
                                let a406 = 1u8;
                                if equal(a405, a406) {
                                    1u64
                                } else {
                                    0u64
                                }
                            };
                            nat_add(a407, a408)?
                        };
                        nat_add(a409, a410)?
                    };
                    nat_add(a411, a412)?
                };
                let a414 = 47u64;
                if nat_eq(a413, a414) {
                    let a415 = v2;
                    let a416 = 1u64;
                    nat_add(a415, a416)?
                } else {
                    match v1 {
                        Adt12::C0(_, h417) => {
                            h417
                        }
                    }
                }
            })))
        }
    }
}

pub fn f128(v0: u64, v1: u64, v2: Adt7, v3: Adt8, v4: List<Adt8>) -> R<Adt7> {
    let v5: u64 = match v3.clone() {
        Adt8::C0(h418, _, _) => {
            h418
        }
    };
    let v6: bool = match v3.clone() {
        Adt8::C0(_, h419, _) => {
            h419
        }
    };
    let m421 = match v3 {
        Adt8::C0(_, _, h420) => {
            (*h420).clone()
        }
    };
    match m421 {
        Adt6::C0 => {
            Ok(Adt7::C0(match v2.clone() {
                Adt7::C0(h422, _, _) => {
                    h422
                }
            }, match v2 {
                Adt7::C0(_, h423, _) => {
                    h423
                }
            }, v4))
        }
        Adt6::C1(v7) => {
            Ok(Adt7::C0(List::cons(v7.clone(), match v2.clone() {
                Adt7::C0(h424, _, _) => {
                    h424
                }
            }), {
                let a426 = match v2 {
                    Adt7::C0(_, h425, _) => {
                        h425
                    }
                };
                let a427 = f179(v7)?;
                nat_add(a426, a427)?
            }, v4))
        }
        Adt6::C2(r444, r445) => {
            let v8 = (*r444).clone();
            let v9 = (*r445).clone();
            Ok(Adt7::C0(match v2.clone() {
                Adt7::C0(h428, _, _) => {
                    h428
                }
            }, match v2 {
                Adt7::C0(_, h429, _) => {
                    h429
                }
            }, List::cons(Adt8::C0(v5, v6, std::rc::Rc::new(v8)), List::cons(Adt8::C0(v5, v6, std::rc::Rc::new(v9)), v4))))
        }
        Adt6::C3(v10, r446) => {
            let v11 = (*r446).clone();
            Ok(Adt7::C0(match v2.clone() {
                Adt7::C0(h430, _, _) => {
                    h430
                }
            }, match v2 {
                Adt7::C0(_, h431, _) => {
                    h431
                }
            }, List::cons(Adt8::C0({
                let a432 = v5;
                let a433 = v10;
                nat_add(a432, a433)?
            }, v6, std::rc::Rc::new(v11)), v4)))
        }
        Adt6::C4 => {
            if v6 {
                Ok(Adt7::C0(List::cons({
                    let a434 = Str::lit(" ");
                    utf8_encode(a434)
                }, match v2.clone() {
                    Adt7::C0(h435, _, _) => {
                        h435
                    }
                }), {
                    let a437 = match v2 {
                        Adt7::C0(_, h436, _) => {
                            h436
                        }
                    };
                    let a438 = 1u64;
                    nat_add(a437, a438)?
                }, v4))
            } else {
                f180(v2, v5, v4)
            }
        }
        Adt6::C5 => {
            if v6 {
                Ok(Adt7::C0(match v2.clone() {
                    Adt7::C0(h439, _, _) => {
                        h439
                    }
                }, match v2 {
                    Adt7::C0(_, h440, _) => {
                        h440
                    }
                }, v4))
            } else {
                f180(v2, v5, v4)
            }
        }
        Adt6::C6(r447) => {
            let v12 = (*r447).clone();
            let v13: bool = f181(v1, v0, match v2.clone() {
                Adt7::C0(_, h441, _) => {
                    h441
                }
            }, v4.clone(), Adt8::C0(v5, true, std::rc::Rc::new(v12.clone())))?;
            Ok(Adt7::C0(match v2.clone() {
                Adt7::C0(h442, _, _) => {
                    h442
                }
            }, match v2 {
                Adt7::C0(_, h443, _) => {
                    h443
                }
            }, List::cons(Adt8::C0(v5, v13, std::rc::Rc::new(v12)), v4)))
        }
    }
}

pub fn f129(v0: Fn15, p452: u64, p453: List<Bytes>) -> (List<Bytes>, bool) {
    let m451 = (p452, p453);
    {
        let mut m451 = m451;
        loop {
            let step = {
                let (v1, v2) = m451;
                let m448 = v1;
                if m448 == 0 {
                    Err::<(u64, List<Bytes>), (List<Bytes>, bool)>((v2, false))
                } else {
                    let v3 = m448 - 1;
                    let m450 = {
                        let c449: Fn15 = v0.clone();
                        c449.apply(v2.clone())
                    };
                    match m450 {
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
                Ok(next) => { m451 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f130(v0: List<Bytes>) -> Option<List<Bytes>> {
    f182(v0)
}

pub fn f131(v0: Fn16, p457: List<Bytes>, p458: List<Bytes>) -> List<Bytes> {
    let m456 = (p457, p458);
    {
        let mut m456 = m456;
        loop {
            let step = {
                let (v1, v2) = m456;
                let m454 = v2;
                match m454.uncons() {
                    None => {
                        Err::<(List<Bytes>, List<Bytes>), List<Bytes>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Bytes>, List<Bytes>), List<Bytes>>(({
                            let c455: Fn16 = v0.clone();
                            c455.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m456 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f132(v0: List<Bytes>, v1: Bytes) -> List<Bytes> {
    List::cons(v1, v0)
}

pub fn f133(v0: Adt0, v1: List<Bytes>) -> R<bool> {
    Ok(f5({
        let a460 = f6(v0.clone())?;
        let a461 = {
            let a459 = v1.clone();
            length_list(a459)
        };
        nat_eq(a460, a461)
    }, f183(v0, v1)))
}

pub fn f134(v0: Str) -> List<Bytes> {
    List::cons(f4(Str::lit("kind")), List::cons(f4(v0), List::<Bytes>::nil()))
}

pub fn f135(v0: Bytes) -> R<bool> {
    Ok(f5(f103(v0.clone())?, f5(!f184(v0.clone(), f185()), !f45(v0, f4(Str::lit("false"))))))
}

pub fn f136(v0: Bytes) -> R<bool> {
    let v1: u64 = {
        let a462 = v0.clone();
        length_bytes(a462)
    };
    Ok(f5({
        let a463 = 0u64;
        let a464 = v1;
        nat_lt(a463, a464)
    }, f5(f186(v0.clone(), 0u64, false)?, {
        let a465 = v1;
        let a466 = 1u64;
        if nat_eq(a465, a466) {
            true
        } else {
            !f187(v0, f4(Str::lit("0")))
        }
    })))
}

pub fn f137(v0: Bytes) -> R<bool> {
    Ok(f5({
        let a471 = {
            let a468 = {
                let a467 = v0.clone();
                length_bytes(a467)
            };
            let a469 = 2u64;
            let a470 = 0u64;
            nat_rem(a468, a469, a470)
        };
        let a472 = 0u64;
        nat_eq(a471, a472)
    }, f186(v0, 0u64, true)?))
}

pub fn f138(v0: Str, v1: Str) -> List<Bytes> {
    List::cons(f4(Str::lit("kind")), List::cons(f4(v0), List::cons(f4(v1), List::<Bytes>::nil())))
}

pub fn f139(v0: Bytes) -> R<bool> {
    if f187(v0.clone(), f4(Str::lit("-"))) {
        let v1: Bytes = f85(v0.clone(), 1u64, {
            let a474 = {
                let a473 = v0;
                length_bytes(a473)
            };
            let a475 = 1u64;
            nat_sub(a474, a475)
        });
        Ok(f5(f136(v1.clone())?, !f45(v1, f4(Str::lit("0")))))
    } else {
        f136(v0)
    }
}

pub fn f140(v0: Str, v1: Str, v2: Str) -> List<Bytes> {
    List::cons(f4(Str::lit("kind")), List::cons(f4(v0), List::cons(f4(v1), List::cons(f4(v2), List::<Bytes>::nil()))))
}

pub fn f141(v0: Option<Adt0>) -> R<bool> {
    let m476 = v0;
    match m476 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f61(v1)
        }
    }
}

pub fn f142(v0: Adt0, v1: Bytes, v2: Fn17) -> R<bool> {
    let m477 = f2(f3(v0, v1));
    match m477 {
        None => {
            Ok(false)
        }
        Some(v3) => {
            f166(Fn21::F188(v2), true, f11(v3))
        }
    }
}

pub fn f143(v0: Adt0) -> R<bool> {
    f61(v0)
}

pub fn f144(v0: Adt0) -> R<bool> {
    f189(v0)
}

pub fn f145(v0: Adt0, v1: Bytes) -> bool {
    f102(f2(f3(v0, v1)))
}

pub fn f146(v0: Adt0, v1: List<Bytes>) -> R<bool> {
    Ok(f5({
        let a481 = f6(v0.clone())?;
        let a482 = {
            let a479 = {
                let a478 = v1.clone();
                length_list(a478)
            };
            let a480 = if f102(f3(v0.clone(), f4(Str::lit("type_arguments")))) {
                1u64
            } else {
                0u64
            };
            nat_add(a479, a480)?
        };
        nat_eq(a481, a482)
    }, f183(v0, v1)))
}

pub fn f147(v0: Adt0) -> R<bool> {
    let m483 = f3(v0, f4(Str::lit("type_arguments")));
    match m483 {
        None => {
            Ok(true)
        }
        Some(v1) => {
            let m484 = f13(v1);
            match m484 {
                None => {
                    Ok(false)
                }
                Some(v2) => {
                    let a485 = 0u64;
                    let a486 = f6(v2)?;
                    Ok(nat_lt(a485, a486))
                }
            }
        }
    }
}

pub fn f148(v0: Option<Adt0>) -> R<bool> {
    let m487 = v0;
    match m487 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            let m488 = f59(v1)?;
            match m488 {
                None => {
                    Ok(false)
                }
                Some(_) => {
                    Ok(true)
                }
            }
        }
    }
}

pub fn f149(v0: Adt0) -> R<bool> {
    f190(v0)
}

pub fn f150(v0: Adt0) -> R<bool> {
    f189(v0)
}

pub fn f151(v0: Adt0) -> R<bool> {
    f191(v0)
}

pub fn f152(v0: Fn18, p493: u64, p494: Adt13) -> R<(Adt13, bool)> {
    let m492 = (p493, p494);
    {
        let mut m492 = m492;
        loop {
            let step = {
                let (v1, v2) = m492;
                let m489 = v1;
                if m489 == 0 {
                    Err::<(u64, Adt13), R<(Adt13, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m489 - 1;
                    let m491 = {
                        let c490: Fn18 = v0.clone();
                        c490.apply(v2.clone())?
                    };
                    match m491 {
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
                Ok(next) => { m492 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f153(v0: u64, v1: Bytes, v2: Adt13) -> R<Option<Adt13>> {
    f192(v1, v0, v2)
}

pub fn f154(v0: Bytes, v1: Bytes) -> Bytes {
    let a495 = v0;
    let a496 = v1;
    append_bytes(a495, a496)
}

pub fn f155(v0: Str) -> Bytes {
    let a497 = v0;
    utf8_encode(a497)
}

pub fn f156(v0: List<Bytes>) -> Bytes {
    f87(f88(v0))
}

pub fn f157(v0: Fn19, p501: List<Adt6>, p502: List<Adt0>) -> List<Adt6> {
    let m500 = (p501, p502);
    {
        let mut m500 = m500;
        loop {
            let step = {
                let (v1, v2) = m500;
                let m498 = v2;
                match m498.uncons() {
                    None => {
                        Err::<(List<Adt6>, List<Adt0>), List<Adt6>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<Adt6>, List<Adt0>), List<Adt6>>(({
                            let c499: Fn19 = v0.clone();
                            c499.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m500 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f158(v0: List<Adt6>, v1: Adt0) -> List<Adt6> {
    let a504 = v0;
    let a505 = List::cons(f60({
        let m503 = f18(v1);
        match m503 {
            None => {
                f4(Str::lit(""))
            }
            Some(v2) => {
                v2
            }
        }
    }), List::<Adt6>::nil());
    append_list(a504, a505)
}

pub fn f159(v0: Bytes) -> bool {
    f184(v0, List::cons(f4(Str::lit("Bool")), List::cons(f4(Str::lit("Bytes")), List::cons(f4(Str::lit("Int")), List::cons(f4(Str::lit("Int8")), List::cons(f4(Str::lit("Int16")), List::cons(f4(Str::lit("Int32")), List::cons(f4(Str::lit("Int64")), List::cons(f4(Str::lit("Nat")), List::cons(f4(Str::lit("Ordering")), List::cons(f4(Str::lit("Prop")), List::cons(f4(Str::lit("String")), List::cons(f4(Str::lit("Type")), List::cons(f4(Str::lit("UInt8")), List::cons(f4(Str::lit("UInt16")), List::cons(f4(Str::lit("UInt32")), List::cons(f4(Str::lit("UInt64")), List::cons(f4(Str::lit("Unit")), List::cons(f4(Str::lit("ContractViolation")), List::cons(f4(Str::lit("ReasoningFailure")), List::cons(f4(Str::lit("List")), List::cons(f4(Str::lit("Option")), List::cons(f4(Str::lit("Result")), List::cons(f4(Str::lit("Set")), List::cons(f4(Str::lit("Map")), List::cons(f4(Str::lit("Fn")), List::<Bytes>::nil()))))))))))))))))))))))))))
}

pub fn f160(v0: u64) -> bool {
    let a506 = 64u64;
    let a507 = v0;
    if if nat_lt(a506, a507) {
        let a508 = v0;
        let a509 = 91u64;
        nat_lt(a508, a509)
    } else {
        false
    } {
        true
    } else {
        let a510 = 96u64;
        let a511 = v0;
        if if nat_lt(a510, a511) {
            let a512 = v0;
            let a513 = 123u64;
            nat_lt(a512, a513)
        } else {
            false
        } {
            true
        } else {
            let a514 = v0;
            let a515 = 95u64;
            nat_eq(a514, a515)
        }
    }
}

pub fn f161(v0: Bytes, v1: u64) -> R<u64> {
    let m516 = f178(v0, v1);
    match m516 {
        None => {
            Ok(256u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a561 = {
                let a537 = {
                    let a525 = {
                        let a519 = {
                            let a517 = v3;
                            let a518 = 128u8;
                            fixed_u8::bit_and(a517, a518)
                        };
                        let a520 = 128u8;
                        if equal(a519, a520) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a526 = {
                        let a523 = {
                            let a521 = v3;
                            let a522 = 64u8;
                            fixed_u8::bit_and(a521, a522)
                        };
                        let a524 = 64u8;
                        if equal(a523, a524) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a525, a526)?
                };
                let a538 = {
                    let a535 = {
                        let a529 = {
                            let a527 = v3;
                            let a528 = 32u8;
                            fixed_u8::bit_and(a527, a528)
                        };
                        let a530 = 32u8;
                        if equal(a529, a530) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a536 = {
                        let a533 = {
                            let a531 = v3;
                            let a532 = 16u8;
                            fixed_u8::bit_and(a531, a532)
                        };
                        let a534 = 16u8;
                        if equal(a533, a534) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a535, a536)?
                };
                nat_add(a537, a538)?
            };
            let a562 = {
                let a559 = {
                    let a547 = {
                        let a541 = {
                            let a539 = v3;
                            let a540 = 8u8;
                            fixed_u8::bit_and(a539, a540)
                        };
                        let a542 = 8u8;
                        if equal(a541, a542) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a548 = {
                        let a545 = {
                            let a543 = v3;
                            let a544 = 4u8;
                            fixed_u8::bit_and(a543, a544)
                        };
                        let a546 = 4u8;
                        if equal(a545, a546) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a547, a548)?
                };
                let a560 = {
                    let a557 = {
                        let a551 = {
                            let a549 = v3;
                            let a550 = 2u8;
                            fixed_u8::bit_and(a549, a550)
                        };
                        let a552 = 2u8;
                        if equal(a551, a552) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a558 = {
                        let a555 = {
                            let a553 = v3;
                            let a554 = 1u8;
                            fixed_u8::bit_and(a553, a554)
                        };
                        let a556 = 1u8;
                        if equal(a555, a556) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a557, a558)?
                };
                nat_add(a559, a560)?
            };
            nat_add(a561, a562)
        }
    }
}

pub fn f162(v0: Bytes, v1: u64) -> R<u64> {
    let (h563, _) = f193(Fn24::F194(v0.clone()), {
        let a565 = {
            let a564 = v0;
            length_bytes(a564)
        };
        let a566 = 1u64;
        nat_add(a565, a566)?
    }, v1)?;
    Ok(h563)
}

pub fn f163(v0: Bytes) -> bool {
    let a567 = v0.clone();
    let a568 = Bytes::lit(&[0x74, 0x72, 0x75, 0x65]);
    if equal(a567, a568) {
        true
    } else {
        let a569 = v0;
        let a570 = Bytes::lit(&[0x66, 0x61, 0x6c, 0x73, 0x65]);
        equal(a569, a570)
    }
}

pub fn f164(v0: Fn20, p574: Option<Adt0>, p575: List<Adt0>) -> R<Option<Adt0>> {
    let m573 = (p574, p575);
    {
        let mut m573 = m573;
        loop {
            let step = {
                let (v1, v2) = m573;
                let m571 = v2;
                match m571.uncons() {
                    None => {
                        Err::<(Option<Adt0>, List<Adt0>), R<Option<Adt0>>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(Option<Adt0>, List<Adt0>), R<Option<Adt0>>>(({
                            let c572: Fn20 = v0.clone();
                            c572.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m573 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f165(v0: Bytes, v1: Adt0, v2: Option<Adt0>, v3: Adt0) -> R<Option<Adt0>> {
    let m576 = v2.clone();
    match m576 {
        None => {
            let v5: Adt0 = f30(v1, v3)?;
            if f195(v5.clone(), v0)? {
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

pub fn f166(v0: Fn21, p580: bool, p581: List<Adt0>) -> R<bool> {
    let m579 = (p580, p581);
    {
        let mut m579 = m579;
        loop {
            let step = {
                let (v1, v2) = m579;
                let m577 = v2;
                match m577.uncons() {
                    None => {
                        Err::<(bool, List<Adt0>), R<bool>>(Ok(v1))
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Adt0>), R<bool>>(({
                            let c578: Fn21 = v0.clone();
                            c578.apply(v1, v3)?
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m579 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f167(v0: Adt0, v1: bool, v2: Adt0) -> R<bool> {
    if v1 {
        let m582 = f19(f30(v0, v2)?, f4(Str::lit("properties")));
        match m582 {
            None => {
                Ok(false)
            }
            Some(v3) => {
                Ok(f102(f19(v3, f4(Str::lit("kind")))))
            }
        }
    } else {
        Ok(false)
    }
}

pub fn f168(v0: (bool, Adt6), v1: Adt6) -> (bool, Adt6) {
    let (h583, _) = v0;
    if h583 {
        (false, Adt6::C2(std::rc::Rc::new(v1), std::rc::Rc::new(Adt6::C0)))
    } else {
        (false, Adt6::C2(std::rc::Rc::new(v1), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C1(f77(Str::lit(",")))), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(Adt6::C4), std::rc::Rc::new({
            let (_, h584) = v0;
            h584
        })))))))
    }
}

pub fn f169(v0: Bytes, v1: u64, v2: u64) -> Bytes {
    let a585 = v2;
    let a586 = 0u64;
    if nat_eq(a585, a586) {
        f196(v0, 0u64)
    } else {
        let (_, h587) = {
            let (h588, _) = f197(Fn25::F198(v1, v0), v2, (v2, Bytes::lit(&[])));
            h588
        };
        h587
    }
}

pub fn f170() -> Bytes {
    Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39])
}

pub fn f171(v0: Bytes) -> Bytes {
    f117(f199(f200(v0.clone())), v0)
}

pub fn f172(v0: Bytes, v1: Adt6) -> R<Adt6> {
    Ok(Adt6::C2(std::rc::Rc::new(Adt6::C1(f117(f76(v0)?, f77(Str::lit(": "))))), std::rc::Rc::new(Adt6::C2(std::rc::Rc::new(v1), std::rc::Rc::new(Adt6::C0)))))
}

pub fn f173(v0: List<List<(Bytes, Adt6)>>) -> List<List<(Bytes, Adt6)>> {
    f201(Fn26::F202, List::<List<(Bytes, Adt6)>>::nil(), v0)
}

pub fn f174(v0: Fn22, p592: List<List<(Bytes, Adt6)>>, p593: List<(Bytes, Adt6)>) -> List<List<(Bytes, Adt6)>> {
    let m591 = (p592, p593);
    {
        let mut m591 = m591;
        loop {
            let step = {
                let (v1, v2) = m591;
                let m589 = v2;
                match m589.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt6)>>, List<(Bytes, Adt6)>), List<List<(Bytes, Adt6)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt6)>>, List<(Bytes, Adt6)>), List<List<(Bytes, Adt6)>>>(({
                            let c590: Fn22 = v0.clone();
                            c590.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m591 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f175(v0: List<List<(Bytes, Adt6)>>, v1: (Bytes, Adt6)) -> List<List<(Bytes, Adt6)>> {
    List::cons(List::cons(v1, List::<(Bytes, Adt6)>::nil()), v0)
}

pub fn f176(v0: Fn23, p598: u64, p599: List<List<(Bytes, Adt6)>>) -> R<(List<List<(Bytes, Adt6)>>, bool)> {
    let m597 = (p598, p599);
    {
        let mut m597 = m597;
        loop {
            let step = {
                let (v1, v2) = m597;
                let m594 = v1;
                if m594 == 0 {
                    Err::<(u64, List<List<(Bytes, Adt6)>>), R<(List<List<(Bytes, Adt6)>>, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m594 - 1;
                    let m596 = {
                        let c595: Fn23 = v0.clone();
                        c595.apply(v2.clone())?
                    };
                    match m596 {
                        None => {
                            Err::<(u64, List<List<(Bytes, Adt6)>>), R<(List<List<(Bytes, Adt6)>>, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, List<List<(Bytes, Adt6)>>), R<(List<List<(Bytes, Adt6)>>, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m597 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f177(v0: List<List<(Bytes, Adt6)>>) -> R<Option<List<List<(Bytes, Adt6)>>>> {
    f203(v0)
}

pub fn f178(v0: Bytes, v1: u64) -> Option<u8> {
    let a600 = v0;
    let a601 = v1;
    index_bytes(a600, a601)
}

pub fn f179(v0: Bytes) -> R<u64> {
    let (_, h602) = {
        let (h603, _) = f204(Fn27::F205(v0.clone()), {
            let a604 = v0;
            length_bytes(a604)
        }, (0u64, 0u64))?;
        h603
    };
    Ok(h602)
}

pub fn f180(v0: Adt7, v1: u64, v2: List<Adt8>) -> R<Adt7> {
    Ok(Adt7::C0(f206(match v0 {
        Adt7::C0(h605, _, _) => {
            h605
        }
    }, v1)?, v1, v2))
}

pub fn f181(v0: u64, v1: u64, v2: u64, v3: List<Adt8>, v4: Adt8) -> R<bool> {
    let v5: Adt14 = {
        let (h606, _) = f207(Fn28::F208, {
            let a607 = v0;
            let a608 = 1u64;
            nat_add(a607, a608)?
        }, Adt14::C0(0u64, {
            let a609 = v1;
            let a610 = v2;
            nat_sub(a609, a610)
        }, {
            let a611 = v1;
            let a612 = v2;
            nat_lt(a611, a612)
        }, List::cons(v4, List::<Adt8>::nil()), v3, None::<bool>))?;
        h606
    };
    let m614 = match v5 {
        Adt14::C0(_, _, _, _, _, h613) => {
            h613
        }
    };
    match m614 {
        None => {
            Ok(false)
        }
        Some(v6) => {
            Ok(v6)
        }
    }
}

pub fn f182(v0: List<Bytes>) -> Option<List<Bytes>> {
    let m615 = v0.clone();
    match m615.uncons() {
        None => {
            None::<List<Bytes>>
        }
        Some((_, v2)) => {
            let m616 = v2;
            match m616.uncons() {
                None => {
                    None::<List<Bytes>>
                }
                Some((_, _)) => {
                    let v5: (Option<Bytes>, List<Bytes>) = f209(Fn29::F210, (None::<Bytes>, List::<Bytes>::nil()), v0);
                    let m618 = {
                        let (h617, _) = v5;
                        h617
                    };
                    match m618 {
                        None => {
                            Some(f88({
                                let (_, h620) = v5;
                                h620
                            }))
                        }
                        Some(v6) => {
                            Some(f88(List::cons(v6, {
                                let (_, h619) = v5;
                                h619
                            })))
                        }
                    }
                }
            }
        }
    }
}

pub fn f183(v0: Adt0, v1: List<Bytes>) -> bool {
    f211(Fn30::F212(std::rc::Rc::new(v0)), true, v1)
}

pub fn f184(v0: Bytes, v1: List<Bytes>) -> bool {
    f211(Fn30::F213(v0), false, v1)
}

pub fn f185() -> List<Bytes> {
    List::cons(f4(Str::lit("let")), List::cons(f4(Str::lit("if")), List::cons(f4(Str::lit("match")), List::cons(f4(Str::lit("fun")), List::cons(f4(Str::lit("forall")), List::cons(f4(Str::lit("nil")), List::cons(f4(Str::lit("cons")), List::cons(f4(Str::lit("first")), List::cons(f4(Str::lit("second")), List::cons(f4(Str::lit("not")), List::cons(f4(Str::lit("apply")), List::cons(f4(Str::lit("ctor")), List::cons(f4(Str::lit("record")), List::cons(f4(Str::lit("project")), List::cons(f4(Str::lit("prim")), List::cons(f4(Str::lit("ref")), List::cons(f4(Str::lit("checked")), List::cons(f4(Str::lit("then")), List::cons(f4(Str::lit("else")), List::cons(f4(Str::lit("with")), List::cons(f4(Str::lit("true")), List::<Bytes>::nil())))))))))))))))))))))
}

pub fn f186(v0: Bytes, v1: u64, v2: bool) -> R<bool> {
    let v3: u64 = {
        let (h621, _) = f193(Fn24::F214(v2, v0.clone()), {
            let a623 = {
                let a622 = v0.clone();
                length_bytes(a622)
            };
            let a624 = 1u64;
            nat_add(a623, a624)?
        }, v1)?;
        h621
    };
    let a626 = v3;
    let a627 = {
        let a625 = v0;
        length_bytes(a625)
    };
    Ok(nat_eq(a626, a627))
}

pub fn f187(v0: Bytes, v1: Bytes) -> bool {
    let m632 = {
        let a629 = v0;
        let a630 = 0u64;
        let a631 = {
            let a628 = v1.clone();
            length_bytes(a628)
        };
        slice_bytes(a629, a630, a631)
    };
    match m632 {
        None => {
            false
        }
        Some(v2) => {
            let a633 = v2;
            let a634 = v1;
            equal(a633, a634)
        }
    }
}

pub fn f188(v0: Fn17, v1: bool, v2: Adt0) -> R<bool> {
    if v1 {
        let c635: Fn17 = v0;
        c635.apply(v2)
    } else {
        Ok(false)
    }
}

pub fn f189(v0: Adt0) -> R<bool> {
    let m636 = f18(v0);
    match m636 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f103(v1)
        }
    }
}

pub fn f190(v0: Adt0) -> R<bool> {
    let m637 = f1(v0);
    match m637 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            Ok(f5(f133(v1.clone(), List::cons(f4(Str::lit("field")), List::cons(f4(Str::lit("value")), List::<Bytes>::nil())))?, {
                let m638 = f7(f3(v1, f4(Str::lit("field"))));
                match m638 {
                    None => {
                        false
                    }
                    Some(v2) => {
                        f103(v2)?
                    }
                }
            }))
        }
    }
}

pub fn f191(v0: Adt0) -> R<bool> {
    let m639 = f1(v0);
    match m639 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            Ok(f5(f133(v1.clone(), List::cons(f4(Str::lit("constructor")), List::cons(f4(Str::lit("binders")), List::cons(f4(Str::lit("body")), List::<Bytes>::nil()))))?, f5(f148(f3(v1.clone(), f4(Str::lit("constructor"))))?, f142(v1, f4(Str::lit("binders")), Fn17::F215)?)))
        }
    }
}

pub fn f192(v0: Bytes, v1: u64, v2: Adt13) -> R<Option<Adt13>> {
    let v3: u64 = match v2.clone() {
        Adt13::C0(h640, _) => {
            h640
        }
    };
    let a641 = v3;
    let a642 = v1;
    if nat_lt(a641, a642) {
        let v4: u64 = f216(v0.clone(), v3)?;
        let a643 = v4;
        let a644 = 32u64;
        if if nat_lt(a643, a644) {
            true
        } else {
            let a645 = v4;
            let a646 = 34u64;
            if nat_eq(a645, a646) {
                true
            } else {
                let a647 = v4;
                let a648 = 92u64;
                if nat_eq(a647, a648) {
                    true
                } else {
                    let a649 = v4;
                    let a650 = 37u64;
                    if nat_eq(a649, a650) {
                        true
                    } else {
                        let a651 = v4;
                        let a652 = 127u64;
                        nat_eq(a651, a652)
                    }
                }
            }
        } {
            Ok(Some(Adt13::C0({
                let a653 = v3;
                let a654 = 1u64;
                nat_add(a653, a654)?
            }, List::cons(f217(v4), match v2 {
                Adt13::C0(_, h655) => {
                    h655
                }
            }))))
        } else {
            let a656 = v4;
            let a657 = 128u64;
            if nat_lt(a656, a657) {
                let v5: u64 = f218(v0.clone(), v1, v3)?;
                Ok(Some(Adt13::C0(v5, List::cons(f85(v0, v3, {
                    let a658 = v5;
                    let a659 = v3;
                    nat_sub(a658, a659)
                }), match v2 {
                    Adt13::C0(_, h660) => {
                        h660
                    }
                }))))
            } else {
                let v6: u64 = f219(v0.clone(), v3)?;
                let v7: u64 = f220(v0.clone(), v3)?;
                Ok(Some(Adt13::C0({
                    let a661 = v3;
                    let a662 = v6;
                    nat_add(a661, a662)?
                }, List::cons(if f221(v7)? {
                    f222(v7)
                } else {
                    f85(v0, v3, v6)
                }, match v2 {
                    Adt13::C0(_, h663) => {
                        h663
                    }
                }))))
            }
        }
    } else {
        Ok(None::<Adt13>)
    }
}

pub fn f193(v0: Fn24, p668: u64, p669: u64) -> R<(u64, bool)> {
    let m667 = (p668, p669);
    {
        let mut m667 = m667;
        loop {
            let step = {
                let (v1, v2) = m667;
                let m664 = v1;
                if m664 == 0 {
                    Err::<(u64, u64), R<(u64, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m664 - 1;
                    let m666 = {
                        let c665: Fn24 = v0.clone();
                        c665.apply(v2)?
                    };
                    match m666 {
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
                Ok(next) => { m667 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f194(v0: Bytes, v1: u64) -> R<Option<u64>> {
    f223(v0, v1)
}

pub fn f195(v0: Adt0, v1: Bytes) -> R<bool> {
    let m670 = f19(v0, f4(Str::lit("properties")));
    match m670 {
        None => {
            Ok(false)
        }
        Some(v2) => {
            let m671 = f19(v2, f4(Str::lit("kind")));
            match m671 {
                None => {
                    Ok(false)
                }
                Some(v3) => {
                    let m672 = f7(f19(v3.clone(), f4(Str::lit("const"))));
                    if match m672 {
                        None => {
                            false
                        }
                        Some(v4) => {
                            f45(v4, v1.clone())
                        }
                    } {
                        Ok(true)
                    } else {
                        let m673 = f2(f19(v3, f4(Str::lit("enum"))));
                        match m673 {
                            None => {
                                Ok(false)
                            }
                            Some(v5) => {
                                f166(Fn21::F224(v1), false, f11(v5))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f196(v0: Bytes, v1: u64) -> Bytes {
    let m677 = {
        let a674 = v0;
        let a675 = v1;
        let a676 = 1u64;
        slice_bytes(a674, a675, a676)
    };
    match m677 {
        None => {
            Bytes::lit(&[])
        }
        Some(v2) => {
            v2
        }
    }
}

pub fn f197(v0: Fn25, p682: u64, p683: (u64, Bytes)) -> ((u64, Bytes), bool) {
    let m681 = (p682, p683);
    {
        let mut m681 = m681;
        loop {
            let step = {
                let (v1, v2) = m681;
                let m678 = v1;
                if m678 == 0 {
                    Err::<(u64, (u64, Bytes)), ((u64, Bytes), bool)>((v2, false))
                } else {
                    let v3 = m678 - 1;
                    let m680 = {
                        let c679: Fn25 = v0.clone();
                        c679.apply(v2.clone())
                    };
                    match m680 {
                        None => {
                            Err::<(u64, (u64, Bytes)), ((u64, Bytes), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (u64, Bytes)), ((u64, Bytes), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m681 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f198(v0: u64, v1: Bytes, v2: (u64, Bytes)) -> Option<(u64, Bytes)> {
    f225(v1, v0, v2)
}

pub fn f199(v0: u64) -> Bytes {
    f85(Bytes::lit(&[0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd, 0xfe, 0xff]), v0, 1u64)
}

pub fn f200(v0: Bytes) -> u64 {
    let a684 = v0.clone();
    let a685 = Bytes::lit(&[0x6e, 0x61, 0x6d, 0x65]);
    if equal(a684, a685) {
        0u64
    } else {
        let a686 = v0.clone();
        let a687 = Bytes::lit(&[0x74, 0x79, 0x70, 0x65, 0x5f, 0x70, 0x61, 0x72, 0x61, 0x6d, 0x65, 0x74, 0x65, 0x72, 0x73]);
        if equal(a686, a687) {
            1u64
        } else {
            let a688 = v0.clone();
            let a689 = Bytes::lit(&[0x70, 0x61, 0x72, 0x61, 0x6d, 0x65, 0x74, 0x65, 0x72, 0x73]);
            if equal(a688, a689) {
                2u64
            } else {
                let a690 = v0.clone();
                let a691 = Bytes::lit(&[0x74, 0x79, 0x70, 0x65]);
                if equal(a690, a691) {
                    3u64
                } else {
                    let a692 = v0.clone();
                    let a693 = Bytes::lit(&[0x72, 0x65, 0x73, 0x75, 0x6c, 0x74]);
                    if equal(a692, a693) {
                        4u64
                    } else {
                        let a694 = v0.clone();
                        let a695 = Bytes::lit(&[0x73, 0x74, 0x61, 0x74, 0x65, 0x6d, 0x65, 0x6e, 0x74]);
                        if equal(a694, a695) {
                            5u64
                        } else {
                            let a696 = v0.clone();
                            let a697 = Bytes::lit(&[0x66, 0x69, 0x65, 0x6c, 0x64, 0x73]);
                            if equal(a696, a697) {
                                6u64
                            } else {
                                let a698 = v0.clone();
                                let a699 = Bytes::lit(&[0x63, 0x6f, 0x6e, 0x73, 0x74, 0x72, 0x75, 0x63, 0x74, 0x6f, 0x72, 0x73]);
                                if equal(a698, a699) {
                                    7u64
                                } else {
                                    let a700 = v0.clone();
                                    let a701 = Bytes::lit(&[0x61, 0x72, 0x67, 0x75, 0x6d, 0x65, 0x6e, 0x74, 0x73]);
                                    if equal(a700, a701) {
                                        8u64
                                    } else {
                                        let a702 = v0.clone();
                                        let a703 = Bytes::lit(&[0x62, 0x6f, 0x64, 0x79]);
                                        if equal(a702, a703) {
                                            9u64
                                        } else {
                                            let a704 = v0.clone();
                                            let a705 = Bytes::lit(&[0x70, 0x72, 0x6f, 0x6f, 0x66]);
                                            if equal(a704, a705) {
                                                10u64
                                            } else {
                                                let a706 = v0;
                                                let a707 = Bytes::lit(&[0x61, 0x78, 0x69, 0x6f, 0x6d, 0x73]);
                                                if equal(a706, a707) {
                                                    11u64
                                                } else {
                                                    12u64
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

pub fn f201(v0: Fn26, p711: List<List<(Bytes, Adt6)>>, p712: List<List<(Bytes, Adt6)>>) -> List<List<(Bytes, Adt6)>> {
    let m710 = (p711, p712);
    {
        let mut m710 = m710;
        loop {
            let step = {
                let (v1, v2) = m710;
                let m708 = v2;
                match m708.uncons() {
                    None => {
                        Err::<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), List<List<(Bytes, Adt6)>>>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), List<List<(Bytes, Adt6)>>>(({
                            let c709: Fn26 = v0.clone();
                            c709.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m710 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f202(v0: List<List<(Bytes, Adt6)>>, v1: List<(Bytes, Adt6)>) -> List<List<(Bytes, Adt6)>> {
    List::cons(v1, v0)
}

pub fn f203(v0: List<List<(Bytes, Adt6)>>) -> R<Option<List<List<(Bytes, Adt6)>>>> {
    let a714 = {
        let a713 = v0.clone();
        length_list(a713)
    };
    let a715 = 1u64;
    if nat_le(a714, a715) {
        Ok(None::<List<List<(Bytes, Adt6)>>>)
    } else {
        Ok(Some(f226(v0)?))
    }
}

pub fn f204(v0: Fn27, p720: u64, p721: (u64, u64)) -> R<((u64, u64), bool)> {
    let m719 = (p720, p721);
    {
        let mut m719 = m719;
        loop {
            let step = {
                let (v1, v2) = m719;
                let m716 = v1;
                if m716 == 0 {
                    Err::<(u64, (u64, u64)), R<((u64, u64), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m716 - 1;
                    let m718 = {
                        let c717: Fn27 = v0.clone();
                        c717.apply(v2)?
                    };
                    match m718 {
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
                Ok(next) => { m719 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f205(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    f227(v0, v1)
}

pub fn f206(v0: List<Bytes>, v1: u64) -> R<List<Bytes>> {
    let v2: u64 = {
        let a722 = v1;
        let a723 = 256u64;
        let a724 = 0u64;
        nat_quot(a722, a723, a724)
    };
    let v3: List<Bytes> = {
        let (_, h725) = {
            let (h726, _) = f228(Fn31::F229(v2), {
                let a727 = v2;
                let a728 = 1u64;
                nat_add(a727, a728)?
            }, (0u64, List::cons({
                let a729 = Str::lit("\u{a}");
                utf8_encode(a729)
            }, v0)))?;
            h726
        };
        h725
    };
    Ok(List::cons(f85(Bytes::lit(&[0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20]), 0u64, {
        let a730 = v1;
        let a731 = 256u64;
        let a732 = 0u64;
        nat_rem(a730, a731, a732)
    }), v3))
}

pub fn f207(v0: Fn28, p737: u64, p738: Adt14) -> R<(Adt14, bool)> {
    let m736 = (p737, p738);
    {
        let mut m736 = m736;
        loop {
            let step = {
                let (v1, v2) = m736;
                let m733 = v1;
                if m733 == 0 {
                    Err::<(u64, Adt14), R<(Adt14, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m733 - 1;
                    let m735 = {
                        let c734: Fn28 = v0.clone();
                        c734.apply(v2.clone())?
                    };
                    match m735 {
                        None => {
                            Err::<(u64, Adt14), R<(Adt14, bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, Adt14), R<(Adt14, bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m736 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f208(v0: Adt14) -> R<Option<Adt14>> {
    f230(v0)
}

pub fn f209(v0: Fn29, p742: (Option<Bytes>, List<Bytes>), p743: List<Bytes>) -> (Option<Bytes>, List<Bytes>) {
    let m741 = (p742, p743);
    {
        let mut m741 = m741;
        loop {
            let step = {
                let (v1, v2) = m741;
                let m739 = v2;
                match m739.uncons() {
                    None => {
                        Err::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<((Option<Bytes>, List<Bytes>), List<Bytes>), (Option<Bytes>, List<Bytes>)>(({
                            let c740: Fn29 = v0.clone();
                            c740.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m741 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f210(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    f231(v0, v1)
}

pub fn f211(v0: Fn30, p747: bool, p748: List<Bytes>) -> bool {
    let m746 = (p747, p748);
    {
        let mut m746 = m746;
        loop {
            let step = {
                let (v1, v2) = m746;
                let m744 = v2;
                match m744.uncons() {
                    None => {
                        Err::<(bool, List<Bytes>), bool>(v1)
                    }
                    Some((v3, v4)) => {
                        Ok::<(bool, List<Bytes>), bool>(({
                            let c745: Fn30 = v0.clone();
                            c745.apply(v1, v3)
                        }, v4))
                    }
                }
            };
            match step {
                Ok(next) => { m746 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f212(v0: Adt0, v1: bool, v2: Bytes) -> bool {
    if v1 {
        f102(f3(v0, v2))
    } else {
        false
    }
}

pub fn f213(v0: Bytes, v1: bool, v2: Bytes) -> bool {
    if v1 {
        true
    } else {
        let a749 = v2;
        let a750 = v0;
        equal(a749, a750)
    }
}

pub fn f214(v0: bool, v1: Bytes, v2: u64) -> R<Option<u64>> {
    let m751 = f178(v1, v2);
    match m751 {
        None => {
            Ok(None::<u64>)
        }
        Some(v3) => {
            let v5: u64 = {
                let v4: u8 = v3;
                let a796 = {
                    let a772 = {
                        let a760 = {
                            let a754 = {
                                let a752 = v4;
                                let a753 = 128u8;
                                fixed_u8::bit_and(a752, a753)
                            };
                            let a755 = 128u8;
                            if equal(a754, a755) {
                                128u64
                            } else {
                                0u64
                            }
                        };
                        let a761 = {
                            let a758 = {
                                let a756 = v4;
                                let a757 = 64u8;
                                fixed_u8::bit_and(a756, a757)
                            };
                            let a759 = 64u8;
                            if equal(a758, a759) {
                                64u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a760, a761)?
                    };
                    let a773 = {
                        let a770 = {
                            let a764 = {
                                let a762 = v4;
                                let a763 = 32u8;
                                fixed_u8::bit_and(a762, a763)
                            };
                            let a765 = 32u8;
                            if equal(a764, a765) {
                                32u64
                            } else {
                                0u64
                            }
                        };
                        let a771 = {
                            let a768 = {
                                let a766 = v4;
                                let a767 = 16u8;
                                fixed_u8::bit_and(a766, a767)
                            };
                            let a769 = 16u8;
                            if equal(a768, a769) {
                                16u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a770, a771)?
                    };
                    nat_add(a772, a773)?
                };
                let a797 = {
                    let a794 = {
                        let a782 = {
                            let a776 = {
                                let a774 = v4;
                                let a775 = 8u8;
                                fixed_u8::bit_and(a774, a775)
                            };
                            let a777 = 8u8;
                            if equal(a776, a777) {
                                8u64
                            } else {
                                0u64
                            }
                        };
                        let a783 = {
                            let a780 = {
                                let a778 = v4;
                                let a779 = 4u8;
                                fixed_u8::bit_and(a778, a779)
                            };
                            let a781 = 4u8;
                            if equal(a780, a781) {
                                4u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a782, a783)?
                    };
                    let a795 = {
                        let a792 = {
                            let a786 = {
                                let a784 = v4;
                                let a785 = 2u8;
                                fixed_u8::bit_and(a784, a785)
                            };
                            let a787 = 2u8;
                            if equal(a786, a787) {
                                2u64
                            } else {
                                0u64
                            }
                        };
                        let a793 = {
                            let a790 = {
                                let a788 = v4;
                                let a789 = 1u8;
                                fixed_u8::bit_and(a788, a789)
                            };
                            let a791 = 1u8;
                            if equal(a790, a791) {
                                1u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a792, a793)?
                    };
                    nat_add(a794, a795)?
                };
                nat_add(a796, a797)?
            };
            if if f5({
                let a798 = 48u64;
                let a799 = v5;
                nat_le(a798, a799)
            }, {
                let a800 = v5;
                let a801 = 57u64;
                nat_le(a800, a801)
            }) {
                true
            } else {
                f5(v0, f5({
                    let a802 = 97u64;
                    let a803 = v5;
                    nat_le(a802, a803)
                }, {
                    let a804 = v5;
                    let a805 = 102u64;
                    nat_le(a804, a805)
                }))
            } {
                Ok(Some({
                    let a806 = v2;
                    let a807 = 1u64;
                    nat_add(a806, a807)?
                }))
            } else {
                Ok(None::<u64>)
            }
        }
    }
}

pub fn f215(v0: Adt0) -> R<bool> {
    let m808 = f18(v0);
    match m808 {
        None => {
            Ok(false)
        }
        Some(v1) => {
            f135(v1)
        }
    }
}

pub fn f216(v0: Bytes, v1: u64) -> R<u64> {
    let m809 = f178(v0, v1);
    match m809 {
        None => {
            Ok(0u64)
        }
        Some(v2) => {
            let v3: u8 = v2;
            let a854 = {
                let a830 = {
                    let a818 = {
                        let a812 = {
                            let a810 = v3;
                            let a811 = 128u8;
                            fixed_u8::bit_and(a810, a811)
                        };
                        let a813 = 128u8;
                        if equal(a812, a813) {
                            128u64
                        } else {
                            0u64
                        }
                    };
                    let a819 = {
                        let a816 = {
                            let a814 = v3;
                            let a815 = 64u8;
                            fixed_u8::bit_and(a814, a815)
                        };
                        let a817 = 64u8;
                        if equal(a816, a817) {
                            64u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a818, a819)?
                };
                let a831 = {
                    let a828 = {
                        let a822 = {
                            let a820 = v3;
                            let a821 = 32u8;
                            fixed_u8::bit_and(a820, a821)
                        };
                        let a823 = 32u8;
                        if equal(a822, a823) {
                            32u64
                        } else {
                            0u64
                        }
                    };
                    let a829 = {
                        let a826 = {
                            let a824 = v3;
                            let a825 = 16u8;
                            fixed_u8::bit_and(a824, a825)
                        };
                        let a827 = 16u8;
                        if equal(a826, a827) {
                            16u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a828, a829)?
                };
                nat_add(a830, a831)?
            };
            let a855 = {
                let a852 = {
                    let a840 = {
                        let a834 = {
                            let a832 = v3;
                            let a833 = 8u8;
                            fixed_u8::bit_and(a832, a833)
                        };
                        let a835 = 8u8;
                        if equal(a834, a835) {
                            8u64
                        } else {
                            0u64
                        }
                    };
                    let a841 = {
                        let a838 = {
                            let a836 = v3;
                            let a837 = 4u8;
                            fixed_u8::bit_and(a836, a837)
                        };
                        let a839 = 4u8;
                        if equal(a838, a839) {
                            4u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a840, a841)?
                };
                let a853 = {
                    let a850 = {
                        let a844 = {
                            let a842 = v3;
                            let a843 = 2u8;
                            fixed_u8::bit_and(a842, a843)
                        };
                        let a845 = 2u8;
                        if equal(a844, a845) {
                            2u64
                        } else {
                            0u64
                        }
                    };
                    let a851 = {
                        let a848 = {
                            let a846 = v3;
                            let a847 = 1u8;
                            fixed_u8::bit_and(a846, a847)
                        };
                        let a849 = 1u8;
                        if equal(a848, a849) {
                            1u64
                        } else {
                            0u64
                        }
                    };
                    nat_add(a850, a851)?
                };
                nat_add(a852, a853)?
            };
            nat_add(a854, a855)
        }
    }
}

pub fn f217(v0: u64) -> Bytes {
    let a856 = v0;
    let a857 = 34u64;
    if nat_eq(a856, a857) {
        f155(Str::lit("\\\""))
    } else {
        let a858 = v0;
        let a859 = 92u64;
        if nat_eq(a858, a859) {
            f155(Str::lit("\\\\"))
        } else {
            let a860 = v0;
            let a861 = 8u64;
            if nat_eq(a860, a861) {
                f155(Str::lit("\\b"))
            } else {
                let a862 = v0;
                let a863 = 12u64;
                if nat_eq(a862, a863) {
                    f155(Str::lit("\\f"))
                } else {
                    let a864 = v0;
                    let a865 = 10u64;
                    if nat_eq(a864, a865) {
                        f155(Str::lit("\\n"))
                    } else {
                        let a866 = v0;
                        let a867 = 13u64;
                        if nat_eq(a866, a867) {
                            f155(Str::lit("\\r"))
                        } else {
                            let a868 = v0;
                            let a869 = 9u64;
                            if nat_eq(a868, a869) {
                                f155(Str::lit("\\t"))
                            } else {
                                f154(f155(Str::lit("\\u00")), f232(v0))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn f218(v0: Bytes, v1: u64, v2: u64) -> R<u64> {
    let (h870, _) = f193(Fn24::F233(v1, v0), {
        let a871 = v1;
        let a872 = v2;
        nat_sub(a871, a872)
    }, v2)?;
    Ok(h870)
}

pub fn f219(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f216(v0, v1)?;
    let a873 = v2;
    let a874 = 128u64;
    if nat_lt(a873, a874) {
        Ok(1u64)
    } else {
        let a875 = v2;
        let a876 = 224u64;
        if nat_lt(a875, a876) {
            Ok(2u64)
        } else {
            let a877 = v2;
            let a878 = 240u64;
            if nat_lt(a877, a878) {
                Ok(3u64)
            } else {
                Ok(4u64)
            }
        }
    }
}

pub fn f220(v0: Bytes, v1: u64) -> R<u64> {
    let v2: u64 = f216(v0.clone(), v1)?;
    let v3: u64 = {
        let a881 = f216(v0.clone(), {
            let a879 = v1;
            let a880 = 1u64;
            nat_add(a879, a880)?
        })?;
        let a882 = 128u64;
        nat_sub(a881, a882)
    };
    let v4: u64 = {
        let a885 = f216(v0.clone(), {
            let a883 = v1;
            let a884 = 2u64;
            nat_add(a883, a884)?
        })?;
        let a886 = 128u64;
        nat_sub(a885, a886)
    };
    let a887 = v2;
    let a888 = 128u64;
    if nat_lt(a887, a888) {
        Ok(v2)
    } else {
        let a889 = v2;
        let a890 = 224u64;
        if nat_lt(a889, a890) {
            let a895 = {
                let a893 = {
                    let a891 = v2;
                    let a892 = 192u64;
                    nat_sub(a891, a892)
                };
                let a894 = 64u64;
                nat_mul(a893, a894)?
            };
            let a896 = v3;
            nat_add(a895, a896)
        } else {
            let a897 = v2;
            let a898 = 240u64;
            if nat_lt(a897, a898) {
                let a907 = {
                    let a901 = {
                        let a899 = v2;
                        let a900 = 224u64;
                        nat_sub(a899, a900)
                    };
                    let a902 = 4096u64;
                    nat_mul(a901, a902)?
                };
                let a908 = {
                    let a905 = {
                        let a903 = v3;
                        let a904 = 64u64;
                        nat_mul(a903, a904)?
                    };
                    let a906 = v4;
                    nat_add(a905, a906)?
                };
                nat_add(a907, a908)
            } else {
                let a925 = {
                    let a911 = {
                        let a909 = v2;
                        let a910 = 240u64;
                        nat_sub(a909, a910)
                    };
                    let a912 = 262144u64;
                    nat_mul(a911, a912)?
                };
                let a926 = {
                    let a923 = {
                        let a913 = v3;
                        let a914 = 4096u64;
                        nat_mul(a913, a914)?
                    };
                    let a924 = {
                        let a921 = {
                            let a915 = v4;
                            let a916 = 64u64;
                            nat_mul(a915, a916)?
                        };
                        let a922 = {
                            let a919 = f216(v0, {
                                let a917 = v1;
                                let a918 = 3u64;
                                nat_add(a917, a918)?
                            })?;
                            let a920 = 128u64;
                            nat_sub(a919, a920)
                        };
                        nat_add(a921, a922)?
                    };
                    nat_add(a923, a924)?
                };
                nat_add(a925, a926)
            }
        }
    }
}

pub fn f221(v0: u64) -> R<bool> {
    let v1: u64 = {
        let a928 = {
            let a927 = f234();
            length_bytes(a927)
        };
        let a929 = 6u64;
        let a930 = 0u64;
        nat_quot(a928, a929, a930)
    };
    let v2: u64 = {
        let m933 = {
            let (h932, _) = f235(Fn32::F236(v0), 32u64, Adt15::C0(0u64, v1))?;
            h932
        };
        match m933 {
            Adt15::C0(h931, _) => {
                h931
            }
        }
    };
    let a934 = v2;
    let a935 = v1;
    if nat_lt(a934, a935) {
        let a936 = f237(v2, 0u64)?;
        let a937 = v0;
        Ok(nat_le(a936, a937))
    } else {
        Ok(false)
    }
}

pub fn f222(v0: u64) -> Bytes {
    let a938 = v0;
    let a939 = 65536u64;
    if nat_lt(a938, a939) {
        f154(f155(Str::lit("\\u")), f238(v0))
    } else {
        f154(f155(Str::lit("\\U")), f154(f238({
            let a940 = v0;
            let a941 = 65536u64;
            let a942 = 0u64;
            nat_quot(a940, a941, a942)
        }), f238(v0)))
    }
}

pub fn f223(v0: Bytes, v1: u64) -> R<Option<u64>> {
    if f239(f161(v0, v1)?) {
        Ok(Some({
            let a943 = v1;
            let a944 = 1u64;
            nat_add(a943, a944)?
        }))
    } else {
        Ok(None::<u64>)
    }
}

pub fn f224(v0: Bytes, v1: bool, v2: Adt0) -> bool {
    if v1 {
        true
    } else {
        let m945 = f18(v2);
        match m945 {
            None => {
                false
            }
            Some(v3) => {
                f45(v3, v0)
            }
        }
    }
}

pub fn f225(v0: Bytes, v1: u64, v2: (u64, Bytes)) -> Option<(u64, Bytes)> {
    let v3: u64 = {
        let (h946, _) = v2;
        h946
    };
    let a947 = v3;
    let a948 = 0u64;
    if nat_eq(a947, a948) {
        None::<(u64, Bytes)>
    } else {
        Some(({
            let a949 = v3;
            let a950 = v1;
            let a951 = 0u64;
            nat_quot(a949, a950, a951)
        }, {
            let a956 = f196(v0, {
                let a952 = v3;
                let a953 = v1;
                let a954 = 0u64;
                nat_rem(a952, a953, a954)
            });
            let a957 = {
                let (_, h955) = v2;
                h955
            };
            append_bytes(a956, a957)
        }))
    }
}

pub fn f226(v0: List<List<(Bytes, Adt6)>>) -> R<List<List<(Bytes, Adt6)>>> {
    Ok(f173({
        let (_, h958) = {
            let (h959, _) = f240(Fn33::F241, {
                let a961 = {
                    let a960 = v0.clone();
                    length_list(a960)
                };
                let a962 = 1u64;
                nat_add(a961, a962)?
            }, (v0, List::<List<(Bytes, Adt6)>>::nil()))?;
            h959
        };
        h958
    }))
}

pub fn f227(v0: Bytes, v1: (u64, u64)) -> R<Option<(u64, u64)>> {
    let m964 = f178(v0, {
        let (h963, _) = v1;
        h963
    });
    match m964 {
        None => {
            Ok(None::<(u64, u64)>)
        }
        Some(v2) => {
            let v4: u64 = {
                let v3: u8 = v2;
                let a1009 = {
                    let a985 = {
                        let a973 = {
                            let a967 = {
                                let a965 = v3;
                                let a966 = 128u8;
                                fixed_u8::bit_and(a965, a966)
                            };
                            let a968 = 128u8;
                            if equal(a967, a968) {
                                128u64
                            } else {
                                0u64
                            }
                        };
                        let a974 = {
                            let a971 = {
                                let a969 = v3;
                                let a970 = 64u8;
                                fixed_u8::bit_and(a969, a970)
                            };
                            let a972 = 64u8;
                            if equal(a971, a972) {
                                64u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a973, a974)?
                    };
                    let a986 = {
                        let a983 = {
                            let a977 = {
                                let a975 = v3;
                                let a976 = 32u8;
                                fixed_u8::bit_and(a975, a976)
                            };
                            let a978 = 32u8;
                            if equal(a977, a978) {
                                32u64
                            } else {
                                0u64
                            }
                        };
                        let a984 = {
                            let a981 = {
                                let a979 = v3;
                                let a980 = 16u8;
                                fixed_u8::bit_and(a979, a980)
                            };
                            let a982 = 16u8;
                            if equal(a981, a982) {
                                16u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a983, a984)?
                    };
                    nat_add(a985, a986)?
                };
                let a1010 = {
                    let a1007 = {
                        let a995 = {
                            let a989 = {
                                let a987 = v3;
                                let a988 = 8u8;
                                fixed_u8::bit_and(a987, a988)
                            };
                            let a990 = 8u8;
                            if equal(a989, a990) {
                                8u64
                            } else {
                                0u64
                            }
                        };
                        let a996 = {
                            let a993 = {
                                let a991 = v3;
                                let a992 = 4u8;
                                fixed_u8::bit_and(a991, a992)
                            };
                            let a994 = 4u8;
                            if equal(a993, a994) {
                                4u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a995, a996)?
                    };
                    let a1008 = {
                        let a1005 = {
                            let a999 = {
                                let a997 = v3;
                                let a998 = 2u8;
                                fixed_u8::bit_and(a997, a998)
                            };
                            let a1000 = 2u8;
                            if equal(a999, a1000) {
                                2u64
                            } else {
                                0u64
                            }
                        };
                        let a1006 = {
                            let a1003 = {
                                let a1001 = v3;
                                let a1002 = 1u8;
                                fixed_u8::bit_and(a1001, a1002)
                            };
                            let a1004 = 1u8;
                            if equal(a1003, a1004) {
                                1u64
                            } else {
                                0u64
                            }
                        };
                        nat_add(a1005, a1006)?
                    };
                    nat_add(a1007, a1008)?
                };
                nat_add(a1009, a1010)?
            };
            let a1011 = v4;
            let a1012 = 128u64;
            if nat_lt(a1011, a1012) {
                Ok(Some(({
                    let a1014 = {
                        let (h1013, _) = v1;
                        h1013
                    };
                    let a1015 = 1u64;
                    nat_add(a1014, a1015)?
                }, {
                    let a1017 = {
                        let (_, h1016) = v1;
                        h1016
                    };
                    let a1018 = 1u64;
                    nat_add(a1017, a1018)?
                })))
            } else {
                let a1019 = v4;
                let a1020 = 192u64;
                if nat_lt(a1019, a1020) {
                    Ok(Some(({
                        let a1022 = {
                            let (h1021, _) = v1;
                            h1021
                        };
                        let a1023 = 1u64;
                        nat_add(a1022, a1023)?
                    }, {
                        let (_, h1024) = v1;
                        h1024
                    })))
                } else {
                    Ok(Some(({
                        let a1026 = {
                            let (h1025, _) = v1;
                            h1025
                        };
                        let a1027 = 1u64;
                        nat_add(a1026, a1027)?
                    }, {
                        let a1029 = {
                            let (_, h1028) = v1;
                            h1028
                        };
                        let a1030 = 1u64;
                        nat_add(a1029, a1030)?
                    })))
                }
            }
        }
    }
}

pub fn f228(v0: Fn31, p1035: u64, p1036: (u64, List<Bytes>)) -> R<((u64, List<Bytes>), bool)> {
    let m1034 = (p1035, p1036);
    {
        let mut m1034 = m1034;
        loop {
            let step = {
                let (v1, v2) = m1034;
                let m1031 = v1;
                if m1031 == 0 {
                    Err::<(u64, (u64, List<Bytes>)), R<((u64, List<Bytes>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1031 - 1;
                    let m1033 = {
                        let c1032: Fn31 = v0.clone();
                        c1032.apply(v2.clone())?
                    };
                    match m1033 {
                        None => {
                            Err::<(u64, (u64, List<Bytes>)), R<((u64, List<Bytes>), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (u64, List<Bytes>)), R<((u64, List<Bytes>), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1034 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f229(v0: u64, v1: (u64, List<Bytes>)) -> R<Option<(u64, List<Bytes>)>> {
    f242(v0, v1)
}

pub fn f230(v0: Adt14) -> R<Option<Adt14>> {
    let m1038 = match v0.clone() {
        Adt14::C0(_, _, _, _, _, h1037) => {
            h1037
        }
    };
    match m1038 {
        None => {
            if if match v0.clone() {
                Adt14::C0(_, _, h1039, _, _, _) => {
                    h1039
                }
            } {
                true
            } else {
                let a1042 = match v0.clone() {
                    Adt14::C0(_, h1040, _, _, _, _) => {
                        h1040
                    }
                };
                let a1043 = match v0.clone() {
                    Adt14::C0(h1041, _, _, _, _, _) => {
                        h1041
                    }
                };
                nat_lt(a1042, a1043)
            } {
                Ok(Some(f243(v0.clone(), match v0.clone() {
                    Adt14::C0(h1044, _, _, _, _, _) => {
                        h1044
                    }
                }, match v0.clone() {
                    Adt14::C0(_, _, _, h1045, _, _) => {
                        h1045
                    }
                }, match v0 {
                    Adt14::C0(_, _, _, _, h1046, _) => {
                        h1046
                    }
                }, Some(false))))
            } else {
                let m1048 = match v0.clone() {
                    Adt14::C0(_, _, _, h1047, _, _) => {
                        h1047
                    }
                };
                match m1048.uncons() {
                    None => {
                        let m1051 = match v0.clone() {
                            Adt14::C0(_, _, _, _, h1050, _) => {
                                h1050
                            }
                        };
                        match m1051.uncons() {
                            None => {
                                Ok(Some(f243(v0.clone(), match v0 {
                                    Adt14::C0(h1052, _, _, _, _, _) => {
                                        h1052
                                    }
                                }, List::<Adt8>::nil(), List::<Adt8>::nil(), Some(true))))
                            }
                            Some((v4, v5)) => {
                                Ok(Some(f244(v0, v4, List::<Adt8>::nil(), v5)?))
                            }
                        }
                    }
                    Some((v2, v3)) => {
                        Ok(Some(f244(v0.clone(), v2, v3, match v0 {
                            Adt14::C0(_, _, _, _, h1049, _) => {
                                h1049
                            }
                        })?))
                    }
                }
            }
        }
        Some(_) => {
            Ok(None::<Adt14>)
        }
    }
}

pub fn f231(v0: (Option<Bytes>, List<Bytes>), v1: Bytes) -> (Option<Bytes>, List<Bytes>) {
    let m1054 = {
        let (h1053, _) = v0;
        h1053
    };
    match m1054 {
        None => {
            (Some(v1), {
                let (_, h1055) = v0;
                h1055
            })
        }
        Some(v2) => {
            (None::<Bytes>, List::cons({
                let a1056 = v2;
                let a1057 = v1;
                append_bytes(a1056, a1057)
            }, {
                let (_, h1058) = v0;
                h1058
            }))
        }
    }
}

pub fn f232(v0: u64) -> Bytes {
    f154(f245(v0, 16u64), f246(v0))
}

pub fn f233(v0: u64, v1: Bytes, v2: u64) -> R<Option<u64>> {
    f247(v1, v0, v2)
}

pub fn f234() -> Bytes {
    Bytes::lit(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x25, 0x00, 0x00, 0x25, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x7f, 0x00, 0x00, 0x85, 0x00, 0x00, 0x85, 0x00, 0x00, 0xa0, 0x00, 0x00, 0xa0, 0x00, 0x03, 0x00, 0x00, 0x03, 0x4e, 0x00, 0x03, 0x50, 0x00, 0x03, 0x6f, 0x00, 0x03, 0x74, 0x00, 0x03, 0x74, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x7e, 0x00, 0x03, 0x87, 0x00, 0x03, 0x87, 0x00, 0x04, 0x83, 0x00, 0x04, 0x87, 0x00, 0x05, 0x91, 0x00, 0x05, 0xbd, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xbf, 0x00, 0x05, 0xc1, 0x00, 0x05, 0xc2, 0x00, 0x05, 0xc4, 0x00, 0x05, 0xc5, 0x00, 0x05, 0xc7, 0x00, 0x05, 0xc7, 0x00, 0x06, 0x10, 0x00, 0x06, 0x1a, 0x00, 0x06, 0x4b, 0x00, 0x06, 0x5f, 0x00, 0x06, 0x70, 0x00, 0x06, 0x70, 0x00, 0x06, 0xd6, 0x00, 0x06, 0xdc, 0x00, 0x06, 0xdf, 0x00, 0x06, 0xe4, 0x00, 0x06, 0xe7, 0x00, 0x06, 0xe8, 0x00, 0x06, 0xea, 0x00, 0x06, 0xed, 0x00, 0x07, 0x11, 0x00, 0x07, 0x11, 0x00, 0x07, 0x30, 0x00, 0x07, 0x4a, 0x00, 0x07, 0xeb, 0x00, 0x07, 0xf3, 0x00, 0x07, 0xfd, 0x00, 0x07, 0xfd, 0x00, 0x08, 0x16, 0x00, 0x08, 0x19, 0x00, 0x08, 0x1b, 0x00, 0x08, 0x23, 0x00, 0x08, 0x25, 0x00, 0x08, 0x27, 0x00, 0x08, 0x29, 0x00, 0x08, 0x2d, 0x00, 0x08, 0x59, 0x00, 0x08, 0x5b, 0x00, 0x08, 0x97, 0x00, 0x08, 0x9f, 0x00, 0x08, 0xca, 0x00, 0x08, 0xe1, 0x00, 0x08, 0xe3, 0x00, 0x08, 0xff, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x3c, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x4d, 0x00, 0x09, 0x51, 0x00, 0x09, 0x54, 0x00, 0x09, 0x58, 0x00, 0x09, 0x5f, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbc, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xbe, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xcd, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xd7, 0x00, 0x09, 0xdc, 0x00, 0x09, 0xdd, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xdf, 0x00, 0x09, 0xfe, 0x00, 0x09, 0xfe, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x33, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x36, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x3c, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x4d, 0x00, 0x0a, 0x59, 0x00, 0x0a, 0x5b, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0x5e, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xbc, 0x00, 0x0a, 0xcd, 0x00, 0x0a, 0xcd, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3c, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x3e, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x4d, 0x00, 0x0b, 0x56, 0x00, 0x0b, 0x57, 0x00, 0x0b, 0x5c, 0x00, 0x0b, 0x5d, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xbe, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xcd, 0x00, 0x0b, 0xd7, 0x00, 0x0b, 0xd7, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x3c, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x4d, 0x00, 0x0c, 0x55, 0x00, 0x0c, 0x56, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xbc, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xc2, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xcd, 0x00, 0x0c, 0xd5, 0x00, 0x0c, 0xd6, 0x00, 0x0d, 0x3b, 0x00, 0x0d, 0x3c, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x3e, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x4d, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0x57, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xca, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xcf, 0x00, 0x0d, 0xdf, 0x00, 0x0d, 0xdf, 0x00, 0x0e, 0x38, 0x00, 0x0e, 0x3a, 0x00, 0x0e, 0x48, 0x00, 0x0e, 0x4b, 0x00, 0x0e, 0xb8, 0x00, 0x0e, 0xba, 0x00, 0x0e, 0xc8, 0x00, 0x0e, 0xcb, 0x00, 0x0f, 0x18, 0x00, 0x0f, 0x19, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x35, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x37, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x39, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x43, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x4d, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x52, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x57, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x5c, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x69, 0x00, 0x0f, 0x71, 0x00, 0x0f, 0x76, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x78, 0x00, 0x0f, 0x7a, 0x00, 0x0f, 0x7d, 0x00, 0x0f, 0x80, 0x00, 0x0f, 0x84, 0x00, 0x0f, 0x86, 0x00, 0x0f, 0x87, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x93, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0x9d, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa2, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xa7, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xac, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xb9, 0x00, 0x0f, 0xc6, 0x00, 0x0f, 0xc6, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x2e, 0x00, 0x10, 0x37, 0x00, 0x10, 0x37, 0x00, 0x10, 0x39, 0x00, 0x10, 0x3a, 0x00, 0x10, 0x8d, 0x00, 0x10, 0x8d, 0x00, 0x11, 0x61, 0x00, 0x11, 0x75, 0x00, 0x11, 0xa8, 0x00, 0x11, 0xc2, 0x00, 0x13, 0x5d, 0x00, 0x13, 0x5f, 0x00, 0x16, 0x80, 0x00, 0x16, 0x80, 0x00, 0x17, 0x14, 0x00, 0x17, 0x15, 0x00, 0x17, 0x34, 0x00, 0x17, 0x34, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xd2, 0x00, 0x17, 0xdd, 0x00, 0x17, 0xdd, 0x00, 0x18, 0xa9, 0x00, 0x18, 0xa9, 0x00, 0x19, 0x39, 0x00, 0x19, 0x3b, 0x00, 0x1a, 0x17, 0x00, 0x1a, 0x18, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x60, 0x00, 0x1a, 0x75, 0x00, 0x1a, 0x7c, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0x7f, 0x00, 0x1a, 0xb0, 0x00, 0x1a, 0xbd, 0x00, 0x1a, 0xbf, 0x00, 0x1a, 0xdd, 0x00, 0x1a, 0xe0, 0x00, 0x1a, 0xeb, 0x00, 0x1b, 0x34, 0x00, 0x1b, 0x35, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x44, 0x00, 0x1b, 0x6b, 0x00, 0x1b, 0x73, 0x00, 0x1b, 0xaa, 0x00, 0x1b, 0xab, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xe6, 0x00, 0x1b, 0xf2, 0x00, 0x1b, 0xf3, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0x37, 0x00, 0x1c, 0xd0, 0x00, 0x1c, 0xd2, 0x00, 0x1c, 0xd4, 0x00, 0x1c, 0xe0, 0x00, 0x1c, 0xe2, 0x00, 0x1c, 0xe8, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xed, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf4, 0x00, 0x1c, 0xf8, 0x00, 0x1c, 0xf9, 0x00, 0x1d, 0xc0, 0x00, 0x1d, 0xff, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x71, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x73, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x75, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x77, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x79, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7b, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0x7d, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbb, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xbe, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xc9, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xcb, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xd3, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xdb, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xe3, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xeb, 0x00, 0x1f, 0xee, 0x00, 0x1f, 0xef, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xf9, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfb, 0x00, 0x1f, 0xfd, 0x00, 0x1f, 0xfd, 0x00, 0x20, 0x00, 0x00, 0x20, 0x0a, 0x00, 0x20, 0x28, 0x00, 0x20, 0x29, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x2f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0x5f, 0x00, 0x20, 0xd0, 0x00, 0x20, 0xdc, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe1, 0x00, 0x20, 0xe5, 0x00, 0x20, 0xf0, 0x00, 0x21, 0x26, 0x00, 0x21, 0x26, 0x00, 0x21, 0x2a, 0x00, 0x21, 0x2b, 0x00, 0x23, 0x29, 0x00, 0x23, 0x2a, 0x00, 0x2a, 0xdc, 0x00, 0x2a, 0xdc, 0x00, 0x2c, 0xef, 0x00, 0x2c, 0xf1, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0x7f, 0x00, 0x2d, 0xe0, 0x00, 0x2d, 0xff, 0x00, 0x30, 0x00, 0x00, 0x30, 0x00, 0x00, 0x30, 0x2a, 0x00, 0x30, 0x2f, 0x00, 0x30, 0x99, 0x00, 0x30, 0x9a, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x6f, 0x00, 0xa6, 0x74, 0x00, 0xa6, 0x7d, 0x00, 0xa6, 0x9e, 0x00, 0xa6, 0x9f, 0x00, 0xa6, 0xf0, 0x00, 0xa6, 0xf1, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x06, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0x2c, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xc4, 0x00, 0xa8, 0xe0, 0x00, 0xa8, 0xf1, 0x00, 0xa9, 0x2b, 0x00, 0xa9, 0x2d, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0x53, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xb3, 0x00, 0xa9, 0xc0, 0x00, 0xa9, 0xc0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb0, 0x00, 0xaa, 0xb2, 0x00, 0xaa, 0xb4, 0x00, 0xaa, 0xb7, 0x00, 0xaa, 0xb8, 0x00, 0xaa, 0xbe, 0x00, 0xaa, 0xbf, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xc1, 0x00, 0xaa, 0xf6, 0x00, 0xaa, 0xf6, 0x00, 0xab, 0xed, 0x00, 0xab, 0xed, 0x00, 0xf9, 0x00, 0x00, 0xfa, 0x0d, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x10, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x12, 0x00, 0xfa, 0x15, 0x00, 0xfa, 0x1e, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x20, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x22, 0x00, 0xfa, 0x25, 0x00, 0xfa, 0x26, 0x00, 0xfa, 0x2a, 0x00, 0xfa, 0x6d, 0x00, 0xfa, 0x70, 0x00, 0xfa, 0xd9, 0x00, 0xfb, 0x1d, 0x00, 0xfb, 0x1f, 0x00, 0xfb, 0x2a, 0x00, 0xfb, 0x36, 0x00, 0xfb, 0x38, 0x00, 0xfb, 0x3c, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x3e, 0x00, 0xfb, 0x40, 0x00, 0xfb, 0x41, 0x00, 0xfb, 0x43, 0x00, 0xfb, 0x44, 0x00, 0xfb, 0x46, 0x00, 0xfb, 0x4e, 0x00, 0xfe, 0x20, 0x00, 0xfe, 0x2f, 0x00, 0xfe, 0xff, 0x00, 0xfe, 0xff, 0x01, 0x01, 0xfd, 0x01, 0x01, 0xfd, 0x01, 0x02, 0xe0, 0x01, 0x02, 0xe0, 0x01, 0x03, 0x76, 0x01, 0x03, 0x7a, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0d, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x0f, 0x01, 0x0a, 0x38, 0x01, 0x0a, 0x3a, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0x3f, 0x01, 0x0a, 0xe5, 0x01, 0x0a, 0xe6, 0x01, 0x0d, 0x24, 0x01, 0x0d, 0x27, 0x01, 0x0d, 0x69, 0x01, 0x0d, 0x6d, 0x01, 0x0e, 0xab, 0x01, 0x0e, 0xac, 0x01, 0x0e, 0xfa, 0x01, 0x0e, 0xfb, 0x01, 0x0e, 0xfd, 0x01, 0x0e, 0xff, 0x01, 0x0f, 0x46, 0x01, 0x0f, 0x50, 0x01, 0x0f, 0x82, 0x01, 0x0f, 0x85, 0x01, 0x10, 0x46, 0x01, 0x10, 0x46, 0x01, 0x10, 0x70, 0x01, 0x10, 0x70, 0x01, 0x10, 0x7f, 0x01, 0x10, 0x7f, 0x01, 0x10, 0xb9, 0x01, 0x10, 0xba, 0x01, 0x11, 0x00, 0x01, 0x11, 0x02, 0x01, 0x11, 0x27, 0x01, 0x11, 0x27, 0x01, 0x11, 0x33, 0x01, 0x11, 0x34, 0x01, 0x11, 0x73, 0x01, 0x11, 0x73, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xc0, 0x01, 0x11, 0xca, 0x01, 0x11, 0xca, 0x01, 0x12, 0x35, 0x01, 0x12, 0x36, 0x01, 0x12, 0xe9, 0x01, 0x12, 0xea, 0x01, 0x13, 0x3b, 0x01, 0x13, 0x3c, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x3e, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x4d, 0x01, 0x13, 0x57, 0x01, 0x13, 0x57, 0x01, 0x13, 0x66, 0x01, 0x13, 0x6c, 0x01, 0x13, 0x70, 0x01, 0x13, 0x74, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xb8, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xbb, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc2, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc5, 0x01, 0x13, 0xc7, 0x01, 0x13, 0xc9, 0x01, 0x13, 0xce, 0x01, 0x13, 0xd0, 0x01, 0x14, 0x42, 0x01, 0x14, 0x42, 0x01, 0x14, 0x46, 0x01, 0x14, 0x46, 0x01, 0x14, 0x5e, 0x01, 0x14, 0x5e, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xb0, 0x01, 0x14, 0xba, 0x01, 0x14, 0xba, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xbd, 0x01, 0x14, 0xc2, 0x01, 0x14, 0xc3, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xaf, 0x01, 0x15, 0xbf, 0x01, 0x15, 0xc0, 0x01, 0x16, 0x3f, 0x01, 0x16, 0x3f, 0x01, 0x16, 0xb6, 0x01, 0x16, 0xb7, 0x01, 0x17, 0x2b, 0x01, 0x17, 0x2b, 0x01, 0x18, 0x39, 0x01, 0x18, 0x3a, 0x01, 0x19, 0x30, 0x01, 0x19, 0x30, 0x01, 0x19, 0x3d, 0x01, 0x19, 0x3e, 0x01, 0x19, 0x43, 0x01, 0x19, 0x43, 0x01, 0x19, 0xe0, 0x01, 0x19, 0xe0, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x34, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x47, 0x01, 0x1a, 0x99, 0x01, 0x1a, 0x99, 0x01, 0x1c, 0x3f, 0x01, 0x1c, 0x3f, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x42, 0x01, 0x1d, 0x44, 0x01, 0x1d, 0x45, 0x01, 0x1d, 0x97, 0x01, 0x1d, 0x97, 0x01, 0x1f, 0x41, 0x01, 0x1f, 0x42, 0x01, 0x61, 0x1e, 0x01, 0x61, 0x29, 0x01, 0x61, 0x2f, 0x01, 0x61, 0x2f, 0x01, 0x6a, 0xf0, 0x01, 0x6a, 0xf4, 0x01, 0x6b, 0x30, 0x01, 0x6b, 0x36, 0x01, 0x6d, 0x67, 0x01, 0x6d, 0x68, 0x01, 0x6f, 0xf0, 0x01, 0x6f, 0xf1, 0x01, 0xbc, 0x9e, 0x01, 0xbc, 0x9e, 0x01, 0xd1, 0x5e, 0x01, 0xd1, 0x69, 0x01, 0xd1, 0x6d, 0x01, 0xd1, 0x72, 0x01, 0xd1, 0x7b, 0x01, 0xd1, 0x82, 0x01, 0xd1, 0x85, 0x01, 0xd1, 0x8b, 0x01, 0xd1, 0xaa, 0x01, 0xd1, 0xad, 0x01, 0xd1, 0xbb, 0x01, 0xd1, 0xc0, 0x01, 0xd2, 0x42, 0x01, 0xd2, 0x44, 0x01, 0xe0, 0x00, 0x01, 0xe0, 0x06, 0x01, 0xe0, 0x08, 0x01, 0xe0, 0x18, 0x01, 0xe0, 0x1b, 0x01, 0xe0, 0x21, 0x01, 0xe0, 0x23, 0x01, 0xe0, 0x24, 0x01, 0xe0, 0x26, 0x01, 0xe0, 0x2a, 0x01, 0xe0, 0x8f, 0x01, 0xe0, 0x8f, 0x01, 0xe1, 0x30, 0x01, 0xe1, 0x36, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xae, 0x01, 0xe2, 0xec, 0x01, 0xe2, 0xef, 0x01, 0xe4, 0xec, 0x01, 0xe4, 0xef, 0x01, 0xe5, 0xee, 0x01, 0xe5, 0xef, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe3, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xe6, 0x01, 0xe6, 0xee, 0x01, 0xe6, 0xef, 0x01, 0xe6, 0xf5, 0x01, 0xe6, 0xf5, 0x01, 0xe8, 0xd0, 0x01, 0xe8, 0xd6, 0x01, 0xe9, 0x44, 0x01, 0xe9, 0x4a, 0x02, 0xf8, 0x00, 0x02, 0xfa, 0x1d])
}

pub fn f235(v0: Fn32, p1063: u64, p1064: Adt15) -> R<(Adt15, bool)> {
    let m1062 = (p1063, p1064);
    {
        let mut m1062 = m1062;
        loop {
            let step = {
                let (v1, v2) = m1062;
                let m1059 = v1;
                if m1059 == 0 {
                    Err::<(u64, Adt15), R<(Adt15, bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1059 - 1;
                    let m1061 = {
                        let c1060: Fn32 = v0.clone();
                        c1060.apply(v2.clone())?
                    };
                    match m1061 {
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
                Ok(next) => { m1062 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f236(v0: u64, v1: Adt15) -> R<Option<Adt15>> {
    f248(v0, v1)
}

pub fn f237(v0: u64, v1: u64) -> R<u64> {
    let v2: u64 = {
        let a1067 = {
            let a1065 = v0;
            let a1066 = 6u64;
            nat_mul(a1065, a1066)?
        };
        let a1068 = v1;
        nat_add(a1067, a1068)?
    };
    let a1079 = {
        let a1069 = f216(f234(), v2)?;
        let a1070 = 65536u64;
        nat_mul(a1069, a1070)?
    };
    let a1080 = {
        let a1077 = {
            let a1073 = f216(f234(), {
                let a1071 = v2;
                let a1072 = 1u64;
                nat_add(a1071, a1072)?
            })?;
            let a1074 = 256u64;
            nat_mul(a1073, a1074)?
        };
        let a1078 = f216(f234(), {
            let a1075 = v2;
            let a1076 = 2u64;
            nat_add(a1075, a1076)?
        })?;
        nat_add(a1077, a1078)?
    };
    nat_add(a1079, a1080)
}

pub fn f238(v0: u64) -> Bytes {
    f154(f154(f245(v0, 4096u64), f245(v0, 256u64)), f154(f245(v0, 16u64), f246(v0)))
}

pub fn f239(v0: u64) -> bool {
    if f160(v0) {
        true
    } else {
        let a1081 = 47u64;
        let a1082 = v0;
        if if nat_lt(a1081, a1082) {
            let a1083 = v0;
            let a1084 = 58u64;
            nat_lt(a1083, a1084)
        } else {
            false
        } {
            true
        } else {
            let a1085 = v0;
            let a1086 = 46u64;
            if nat_eq(a1085, a1086) {
                true
            } else {
                let a1087 = v0;
                let a1088 = 39u64;
                if nat_eq(a1087, a1088) {
                    true
                } else {
                    let a1089 = v0;
                    let a1090 = 47u64;
                    if nat_eq(a1089, a1090) {
                        true
                    } else {
                        let a1091 = v0;
                        let a1092 = 45u64;
                        nat_eq(a1091, a1092)
                    }
                }
            }
        }
    }
}

pub fn f240(v0: Fn33, p1097: u64, p1098: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)> {
    let m1096 = (p1097, p1098);
    {
        let mut m1096 = m1096;
        loop {
            let step = {
                let (v1, v2) = m1096;
                let m1093 = v1;
                if m1093 == 0 {
                    Err::<(u64, (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)), R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)>>(Ok((v2, false)))
                } else {
                    let v3 = m1093 - 1;
                    let m1095 = {
                        let c1094: Fn33 = v0.clone();
                        c1094.apply(v2.clone())?
                    };
                    match m1095 {
                        None => {
                            Err::<(u64, (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)), R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)>>(Ok((v2, true)))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)), R<((List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>), bool)>>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1096 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f241(v0: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<Option<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>> {
    f249(v0)
}

pub fn f242(v0: u64, v1: (u64, List<Bytes>)) -> R<Option<(u64, List<Bytes>)>> {
    let a1100 = {
        let (h1099, _) = v1.clone();
        h1099
    };
    let a1101 = v0;
    if nat_lt(a1100, a1101) {
        Ok(Some(({
            let a1103 = {
                let (h1102, _) = v1;
                h1102
            };
            let a1104 = 1u64;
            nat_add(a1103, a1104)?
        }, List::cons(Bytes::lit(&[0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20]), {
            let (_, h1105) = v1;
            h1105
        }))))
    } else {
        Ok(None::<(u64, List<Bytes>)>)
    }
}

pub fn f243(v0: Adt14, v1: u64, v2: List<Adt8>, v3: List<Adt8>, v4: Option<bool>) -> Adt14 {
    Adt14::C0(v1, match v0.clone() {
        Adt14::C0(_, h1106, _, _, _, _) => {
            h1106
        }
    }, match v0 {
        Adt14::C0(_, _, h1107, _, _, _) => {
            h1107
        }
    }, v2, v3, v4)
}

pub fn f244(v0: Adt14, v1: Adt8, v2: List<Adt8>, v3: List<Adt8>) -> R<Adt14> {
    let v4: u64 = match v1.clone() {
        Adt8::C0(h1108, _, _) => {
            h1108
        }
    };
    let v5: bool = match v1.clone() {
        Adt8::C0(_, h1109, _) => {
            h1109
        }
    };
    let v6: u64 = match v0.clone() {
        Adt14::C0(h1110, _, _, _, _, _) => {
            h1110
        }
    };
    let m1112 = match v1 {
        Adt8::C0(_, _, h1111) => {
            (*h1111).clone()
        }
    };
    match m1112 {
        Adt6::C0 => {
            Ok(f243(v0, v6, v2, v3, None::<bool>))
        }
        Adt6::C1(v7) => {
            Ok(f243(v0, {
                let a1113 = v6;
                let a1114 = f179(v7)?;
                nat_add(a1113, a1114)?
            }, v2, v3, None::<bool>))
        }
        Adt6::C2(r1119, r1120) => {
            let v8 = (*r1119).clone();
            let v9 = (*r1120).clone();
            Ok(f243(v0, v6, List::cons(Adt8::C0(v4, v5, std::rc::Rc::new(v8)), List::cons(Adt8::C0(v4, v5, std::rc::Rc::new(v9)), v2)), v3, None::<bool>))
        }
        Adt6::C3(v10, r1121) => {
            let v11 = (*r1121).clone();
            Ok(f243(v0, v6, List::cons(Adt8::C0({
                let a1115 = v4;
                let a1116 = v10;
                nat_add(a1115, a1116)?
            }, v5, std::rc::Rc::new(v11)), v2), v3, None::<bool>))
        }
        Adt6::C4 => {
            if v5 {
                Ok(f243(v0, {
                    let a1117 = v6;
                    let a1118 = 1u64;
                    nat_add(a1117, a1118)?
                }, v2, v3, None::<bool>))
            } else {
                Ok(f243(v0, v6, v2, v3, Some(true)))
            }
        }
        Adt6::C5 => {
            if v5 {
                Ok(f243(v0, v6, v2, v3, None::<bool>))
            } else {
                Ok(f243(v0, v6, v2, v3, Some(true)))
            }
        }
        Adt6::C6(r1122) => {
            let v12 = (*r1122).clone();
            Ok(f243(v0, v6, List::cons(Adt8::C0(v4, true, std::rc::Rc::new(v12)), v2), v3, None::<bool>))
        }
    }
}

pub fn f245(v0: u64, v1: u64) -> Bytes {
    f246({
        let a1123 = v0;
        let a1124 = v1;
        let a1125 = 0u64;
        nat_quot(a1123, a1124, a1125)
    })
}

pub fn f246(v0: u64) -> Bytes {
    f85(Bytes::lit(&[0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x61, 0x62, 0x63, 0x64, 0x65, 0x66]), {
        let a1126 = v0;
        let a1127 = 16u64;
        let a1128 = 0u64;
        nat_rem(a1126, a1127, a1128)
    }, 1u64)
}

pub fn f247(v0: Bytes, v1: u64, v2: u64) -> R<Option<u64>> {
    let a1129 = v2;
    let a1130 = v1;
    if nat_lt(a1129, a1130) {
        if f250(f216(v0, v2)?) {
            Ok(Some({
                let a1131 = v2;
                let a1132 = 1u64;
                nat_add(a1131, a1132)?
            }))
        } else {
            Ok(None::<u64>)
        }
    } else {
        Ok(None::<u64>)
    }
}

pub fn f248(v0: u64, v1: Adt15) -> R<Option<Adt15>> {
    let v2: u64 = match v1.clone() {
        Adt15::C0(h1133, _) => {
            h1133
        }
    };
    let v3: u64 = match v1 {
        Adt15::C0(_, h1134) => {
            h1134
        }
    };
    let a1135 = v2;
    let a1136 = v3;
    if nat_lt(a1135, a1136) {
        let v4: u64 = {
            let a1139 = {
                let a1137 = v2;
                let a1138 = v3;
                nat_add(a1137, a1138)?
            };
            let a1140 = 2u64;
            let a1141 = 0u64;
            nat_quot(a1139, a1140, a1141)
        };
        let a1142 = f237(v4, 3u64)?;
        let a1143 = v0;
        if nat_lt(a1142, a1143) {
            Ok(Some(Adt15::C0({
                let a1144 = v4;
                let a1145 = 1u64;
                nat_add(a1144, a1145)?
            }, v3)))
        } else {
            Ok(Some(Adt15::C0(v2, v4)))
        }
    } else {
        Ok(None::<Adt15>)
    }
}

pub fn f249(v0: (List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)) -> R<Option<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>> {
    let v1: List<List<(Bytes, Adt6)>> = {
        let (h1146, _) = v0;
        h1146
    };
    let v2: List<List<(Bytes, Adt6)>> = {
        let (_, h1147) = v0;
        h1147
    };
    let m1148 = v1;
    match m1148.uncons() {
        None => {
            Ok(None::<(List<List<(Bytes, Adt6)>>, List<List<(Bytes, Adt6)>>)>)
        }
        Some((v3, v4)) => {
            let m1149 = v4;
            match m1149.uncons() {
                None => {
                    Ok(Some((List::<List<(Bytes, Adt6)>>::nil(), List::cons(v3, v2))))
                }
                Some((v5, v6)) => {
                    Ok(Some((v6, List::cons(f251(v3, v5)?, v2))))
                }
            }
        }
    }
}

pub fn f250(v0: u64) -> bool {
    let a1150 = v0;
    let a1151 = 32u64;
    if nat_lt(a1150, a1151) {
        false
    } else {
        let a1152 = v0;
        let a1153 = 127u64;
        if nat_lt(a1152, a1153) {
            let a1154 = v0;
            let a1155 = 34u64;
            if nat_eq(a1154, a1155) {
                false
            } else {
                let a1156 = v0;
                let a1157 = 92u64;
                if nat_eq(a1156, a1157) {
                    false
                } else {
                    let a1160 = {
                        let a1158 = v0;
                        let a1159 = 37u64;
                        nat_eq(a1158, a1159)
                    };
                    bool_not(a1160)
                }
            }
        } else {
            false
        }
    }
}

pub fn f251(v0: List<(Bytes, Adt6)>, v1: List<(Bytes, Adt6)>) -> R<List<(Bytes, Adt6)>> {
    let v2: u64 = {
        let a1165 = {
            let a1163 = {
                let a1161 = v0.clone();
                length_list(a1161)
            };
            let a1164 = {
                let a1162 = v1.clone();
                length_list(a1162)
            };
            nat_add(a1163, a1164)?
        };
        let a1166 = 1u64;
        nat_add(a1165, a1166)?
    };
    f252({
        let (_, h1167) = {
            let (_, h1168) = {
                let (h1169, _) = f253(Fn34::F254, v2, (v0, (v1, List::<(Bytes, Adt6)>::nil())));
                h1169
            };
            h1168
        };
        h1167
    })
}

pub fn f252(v0: List<(Bytes, Adt6)>) -> R<List<(Bytes, Adt6)>> {
    f122(Fn13::F255, List::<(Bytes, Adt6)>::nil(), v0)
}

pub fn f253(v0: Fn34, p1174: u64, p1175: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool) {
    let m1173 = (p1174, p1175);
    {
        let mut m1173 = m1173;
        loop {
            let step = {
                let (v1, v2) = m1173;
                let m1170 = v1;
                if m1170 == 0 {
                    Err::<(u64, (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))), ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool)>((v2, false))
                } else {
                    let v3 = m1170 - 1;
                    let m1172 = {
                        let c1171: Fn34 = v0.clone();
                        c1171.apply(v2.clone())
                    };
                    match m1172 {
                        None => {
                            Err::<(u64, (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))), ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool)>((v2, true))
                        }
                        Some(v4) => {
                            Ok::<(u64, (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))), ((List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>)), bool)>((v3, v4))
                        }
                    }
                }
            };
            match step {
                Ok(next) => { m1173 = next; }
                Err(done) => break done,
            }
        }
    }
}

pub fn f254(v0: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> Option<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))> {
    f256(v0)
}

pub fn f255(v0: List<(Bytes, Adt6)>, v1: (Bytes, Adt6)) -> List<(Bytes, Adt6)> {
    List::cons(v1, v0)
}

pub fn f256(v0: (List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))) -> Option<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))> {
    let v1: List<(Bytes, Adt6)> = {
        let (h1176, _) = v0.clone();
        h1176
    };
    let v2: List<(Bytes, Adt6)> = {
        let (h1177, _) = {
            let (_, h1178) = v0.clone();
            h1178
        };
        h1177
    };
    let v3: List<(Bytes, Adt6)> = {
        let (_, h1179) = {
            let (_, h1180) = v0;
            h1180
        };
        h1179
    };
    let m1181 = v1.clone();
    match m1181.uncons() {
        None => {
            let m1182 = v2;
            match m1182.uncons() {
                None => {
                    None::<(List<(Bytes, Adt6)>, (List<(Bytes, Adt6)>, List<(Bytes, Adt6)>))>
                }
                Some((v4, v5)) => {
                    Some((List::<(Bytes, Adt6)>::nil(), (v5, List::cons(v4, v3))))
                }
            }
        }
        Some((v6, v7)) => {
            let m1183 = v2.clone();
            match m1183.uncons() {
                None => {
                    Some((v7, (List::<(Bytes, Adt6)>::nil(), List::cons(v6, v3))))
                }
                Some((v8, v9)) => {
                    if f257({
                        let (h1184, _) = v8.clone();
                        h1184
                    }, {
                        let (h1185, _) = v6.clone();
                        h1185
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

pub fn f257(v0: Bytes, v1: Bytes) -> bool {
    let a1190 = {
        let a1186 = v0;
        let a1187 = v1;
        compare_bytes(a1186, a1187)
    };
    let a1191 = {
        let a1188 = Bytes::lit(&[]);
        let a1189 = Bytes::lit(&[0x01]);
        compare_bytes(a1188, a1189)
    };
    equal(a1190, a1191)
}

pub fn run(p0: Adt0, p1: Adt0) -> R<Result<Bytes, Adt1>> {
    f0(p0, p1)
}
